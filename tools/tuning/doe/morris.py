"""Morris elementary-effects screening.

Each trajectory moves one factor at a time by a step of size delta on a
p-level grid in the unit cube (Morris 1991). The Campolongo et al. (2007)
construction B* = (J x0 + delta/2 ((2B - J) D + J)) P is used, so every point
stays inside [0, 1]^d and each step changes exactly one factor.

Reported per factor:
  mu      mean elementary effect (signed)
  mu_star mean absolute elementary effect (use this to rank; it does not cancel
          when effects change sign, so interaction-dominated factors are kept)
  sigma   standard deviation of elementary effects (large = nonlinearity or
          interactions)

Effects are per unit of the unit-cube input, i.e. the change in output over the
factor's full range. They are therefore comparable across factors with
different physical units.
"""
from __future__ import annotations

import numpy as np


def _trajectory(d: int, p: int, rng: np.random.Generator):
    """Return the (d+1, d) trajectory in unit-cube coordinates, the step size,
    the sign vector D (pre-permutation) and the factor permutation."""
    delta = p / (2.0 * (p - 1))
    levels = np.arange(p) / (p - 1)
    base = levels[levels <= 1.0 - delta + 1e-12]
    x0 = rng.choice(base, size=d)
    B = np.tril(np.ones((d + 1, d)), k=-1)          # row i has ones in cols < i
    D = rng.choice([-1.0, 1.0], size=d)
    perm = rng.permutation(d)
    M = x0[None, :] + 0.5 * delta * ((2.0 * B - 1.0) * D[None, :] + 1.0)
    X = np.empty_like(M)
    X[:, perm] = M                                   # column k -> factor perm[k]
    return X, delta, D, perm


def morris_screening(f, bounds, r: int = 20, p: int = 4, seed=None, names=None):
    """Run Morris screening.

    f       callable taking an (n, d) array of physical inputs and returning
            an (n,) array. Called once with all r*(d+1) points stacked.
    bounds  (d, 2) array-like of [low, high] per factor.
    r       number of trajectories (r >= 2 for sigma).
    p       number of grid levels (even p is conventional).

    Returns a dict with arrays mu, mu_star, sigma, ee (r, d), and the ranking
    (factor indices, most influential first by mu_star).
    """
    bounds = np.asarray(bounds, dtype=float)
    lo, hi = bounds[:, 0], bounds[:, 1]
    d = lo.size
    if r < 2:
        raise ValueError("need at least 2 trajectories for sigma")
    rng = np.random.default_rng(seed)

    Xs, deltas, signs, perms = [], [], [], []
    for _ in range(r):
        X, delta, D, perm = _trajectory(d, p, rng)
        Xs.append(X)
        deltas.append(delta)
        signs.append(D)
        perms.append(perm)
    U = np.vstack(Xs)
    Y = np.asarray(f(lo + U * (hi - lo)), dtype=float).reshape(r, d + 1)

    ee = np.empty((r, d))
    for t in range(r):
        steps = np.diff(Y[t]) / (deltas[t] * signs[t])   # step i changes factor perm[i]
        ee[t, perms[t]] = steps

    mu = ee.mean(axis=0)
    mu_star = np.abs(ee).mean(axis=0)
    sigma = ee.std(axis=0, ddof=1)
    ranking = np.argsort(-mu_star, kind="stable")
    return {
        "mu": mu,
        "mu_star": mu_star,
        "sigma": sigma,
        "ee": ee,
        "ranking": ranking,
        "names": list(names) if names is not None else None,
    }


def top_k(result: dict, k: int) -> np.ndarray:
    """Indices of the k factors with the largest mu_star."""
    return result["ranking"][:k]
