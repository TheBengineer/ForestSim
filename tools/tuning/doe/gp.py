"""Gaussian-process emulator with an anisotropic squared-exponential kernel.

Model (on outputs standardised to zero mean and unit variance):
    y(x) = f(x) + e,   f ~ GP(0, s2 * k_SE(x, x'; l_1..l_d)),   e ~ N(0, tau2)
    k_SE = exp(-1/2 sum_j ((x_j - x'_j) / l_j)^2)

tau2 is the nugget: it absorbs seed-to-seed noise and numerical noise, so
replicated runs at one parameter vector are not interpolated exactly.

Hyperparameters (log l_1..l_d, log s2, log tau2) are fitted by maximising the
marginal likelihood with a multi-start Nelder-Mead search. It is gradient-free,
so no derivatives of the simulator or of the likelihood are needed. Only numpy
is used.

Inputs are expected in the unit cube. Outputs are standardised internally and
predictions are returned on the original scale.
"""
from __future__ import annotations

import numpy as np

_LOG_2PI = np.log(2.0 * np.pi)


def _nelder_mead(f, x0, step, max_iter, tol=1e-7):
    """Minimal Nelder-Mead simplex minimiser (gradient-free)."""
    m = x0.size
    simplex = [x0.copy()]
    for i in range(m):
        v = x0.copy()
        v[i] += step[i]
        simplex.append(v)
    simplex = np.array(simplex)
    vals = np.array([f(v) for v in simplex])
    alpha, gamma, rho, sigma = 1.0, 2.0, 0.5, 0.5
    for _ in range(max_iter):
        order = np.argsort(vals)
        simplex, vals = simplex[order], vals[order]
        if (vals[-1] - vals[0] < tol
                and np.max(np.abs(simplex[1:] - simplex[0])) < tol):
            break
        c = simplex[:-1].mean(axis=0)
        xr = c + alpha * (c - simplex[-1])
        fr = f(xr)
        if fr < vals[0]:
            xe = c + gamma * (xr - c)
            fe = f(xe)
            if fe < fr:
                simplex[-1], vals[-1] = xe, fe
            else:
                simplex[-1], vals[-1] = xr, fr
        elif fr < vals[-2]:
            simplex[-1], vals[-1] = xr, fr
        else:
            if fr < vals[-1]:
                xc = c + rho * (xr - c)          # outside contraction
                fc = f(xc)
                ok = fc <= fr
            else:
                xc = c - rho * (c - simplex[-1])  # inside contraction
                fc = f(xc)
                ok = fc < vals[-1]
            if ok:
                simplex[-1], vals[-1] = xc, fc
            else:
                best = simplex[0]
                for i in range(1, m + 1):
                    simplex[i] = best + sigma * (simplex[i] - best)
                    vals[i] = f(simplex[i])
    i = int(np.argmin(vals))
    return simplex[i], vals[i]


class GP:
    """Anisotropic squared-exponential GP emulator with nugget."""

    # log-scale bounds for hyperparameters (inputs in the unit cube)
    LEN_BOUNDS = (1e-2, 1e2)
    S2_BOUNDS = (1e-3, 1e3)
    TAU2_BOUNDS = (1e-8, 1.0)

    def __init__(self, n_starts: int = 4, max_iter: int = 400, seed=None,
                 nugget_floor: float = 0.0):
        """nugget_floor: known noise variance of a single run, in output units
        (e.g. from replicate seeds). It is a lower bound on the fitted nugget,
        so the emulator cannot interpolate noise that is known to be present.
        Without it the marginal likelihood can attribute the noise to short
        lengthscales and understate predictive variance."""
        self.n_starts = n_starts
        self.max_iter = max_iter
        self.seed = seed
        self.nugget_floor = float(nugget_floor)

    # ------------------------------------------------------------------ fit
    def fit(self, X, y):
        X = np.atleast_2d(np.asarray(X, dtype=float))
        y = np.asarray(y, dtype=float).ravel()
        if X.shape[0] != y.size:
            raise ValueError("X and y lengths differ")
        n, d = X.shape
        self.X = X
        self.d = d
        self.y_mean = float(y.mean())
        sd = float(y.std())
        self.y_sd = sd if sd > 0 else 1.0
        ys = (y - self.y_mean) / self.y_sd
        self._ys = ys
        self._D2 = (X[:, None, :] - X[None, :, :]) ** 2      # (n, n, d)

        tau_lo = max(self.TAU2_BOUNDS[0], self.nugget_floor / self.y_sd ** 2)
        lo = np.r_[np.full(d, np.log(self.LEN_BOUNDS[0])),
                   np.log(self.S2_BOUNDS[0]), np.log(tau_lo)]
        hi = np.r_[np.full(d, np.log(self.LEN_BOUNDS[1])),
                   np.log(self.S2_BOUNDS[1]), np.log(self.TAU2_BOUNDS[1])]
        self._lo, self._hi = lo, hi

        rng = np.random.default_rng(self.seed)
        starts = [np.r_[np.full(d, np.log(0.5)), 0.0, np.log(1e-4)]]
        for _ in range(max(0, self.n_starts - 1)):
            starts.append(rng.uniform(lo, hi))
        step = 0.5 * (hi - lo) / 4.0 + 0.1

        best_theta, best_val = None, np.inf
        for s in starts:
            theta, val = _nelder_mead(lambda t: self._nll(t), s, step,
                                      self.max_iter)
            if val < best_val:
                best_theta, best_val = theta, val
        self._set_theta(np.clip(best_theta, lo, hi))
        return self

    def _clip(self, theta):
        return np.clip(theta, self._lo, self._hi)

    def _kernel_latent(self, D2, ell, s2):
        """Latent covariance s2 * k_SE for squared-distance tensor D2 (..., d)."""
        scaled = np.tensordot(D2, 1.0 / ell ** 2, axes=([-1], [0]))
        return s2 * np.exp(-0.5 * scaled)

    def _nll(self, theta):
        theta = self._clip(theta)
        d = self.d
        ell = np.exp(theta[:d])
        s2 = np.exp(theta[d])
        tau2 = np.exp(theta[d + 1])
        n = self.X.shape[0]
        K = self._kernel_latent(self._D2, ell, s2) + (tau2 + 1e-10) * np.eye(n)
        try:
            L = np.linalg.cholesky(K)
        except np.linalg.LinAlgError:
            return 1e10
        alpha = np.linalg.solve(K, self._ys)
        logdet = 2.0 * np.log(np.diag(L)).sum()
        return float(0.5 * self._ys @ alpha + 0.5 * logdet + 0.5 * n * _LOG_2PI)

    def _set_theta(self, theta):
        d = self.d
        self.theta = theta
        self.lengthscales = np.exp(theta[:d])
        self.sigma2_std = float(np.exp(theta[d]))       # on standardised scale
        self.nugget_std = float(np.exp(theta[d + 1]))
        n = self.X.shape[0]
        K = (self._kernel_latent(self._D2, self.lengthscales, self.sigma2_std)
             + (self.nugget_std + 1e-10) * np.eye(n))
        self._L = np.linalg.cholesky(K)
        self._alpha = np.linalg.solve(self._L.T, np.linalg.solve(self._L, self._ys))

    # --------------------------------------------------------------- predict
    def predict(self, Xs, include_noise: bool = False):
        """Posterior mean and variance at Xs (unit cube), original output scale.

        include_noise=False gives the variance of the latent function f(x)
        (emulator uncertainty). include_noise=True adds the nugget, giving the
        predictive variance of a new noisy run.
        """
        Xs = np.atleast_2d(np.asarray(Xs, dtype=float))
        A = Xs / self.lengthscales
        B = self.X / self.lengthscales
        sq = ((A * A).sum(axis=1)[:, None] + (B * B).sum(axis=1)[None, :]
              - 2.0 * A @ B.T)
        Ks = self.sigma2_std * np.exp(-0.5 * np.maximum(sq, 0.0))
        mean_s = Ks @ self._alpha
        V = np.linalg.solve(self._L, Ks.T)              # (n, m)
        var_s = self.sigma2_std - np.einsum("ij,ij->j", V, V)
        var_s = np.maximum(var_s, 0.0)
        if include_noise:
            var_s = var_s + self.nugget_std
        mean = mean_s * self.y_sd + self.y_mean
        var = var_s * self.y_sd ** 2
        return mean, var

    @property
    def params(self) -> dict:
        """Fitted hyperparameters on the original output scale."""
        return {
            "lengthscales": self.lengthscales.copy(),
            "sigma2": self.sigma2_std * self.y_sd ** 2,
            "nugget": self.nugget_std * self.y_sd ** 2,
        }
