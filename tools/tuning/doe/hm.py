"""History matching in waves with Gaussian-process emulators.

For output k with observed target z_k and observation variance v_k (seed noise,
data error and discrepancy, all folded into v_k), the implausibility of a
parameter vector x is

    I_k(x) = |z_k - E[f_k(x)]| / sqrt(Var_emulator_k(x) + v_k)

The emulator variance is in the denominator, so a region is only ruled out
where the emulator is accurate enough to show it. A point is retained in a wave
if its second-largest implausibility (over outputs) is at most the cutoff, the
usual 3-sigma rule with one output allowed to fail (Vernon et al. 2010). That
needs at least three outputs; with two outputs the second-largest is just the
minimum, which would keep almost everything, so the largest implausibility is
used for K < 3.

Waves: wave 1 runs a maximin Latin hypercube over the full box. Each later wave
places new simulator runs, by greedy farthest-point selection, on the points
still plausible after the previous waves, refits the emulators on those runs,
and rules out more of the candidate pool. A point stays ruled out once any wave
has ruled it out (HMResult.plausible checks every wave's emulators).

Inputs to the simulator are physical; the emulator works in the unit cube.
"""
from __future__ import annotations

import warnings
from dataclasses import dataclass, field

import numpy as np

try:
    from .gp import GP
    from .lhs import latin_hypercube, maximin_lhs, maximin_subset
except ImportError:  # imported as a plain module from the doe directory
    from gp import GP
    from lhs import latin_hypercube, maximin_lhs, maximin_subset


def implausibility(mean, var_emulator, z, var_obs):
    """Implausibility I_k for means (n, K), emulator variances (n, K), targets (K,)."""
    mean = np.asarray(mean, dtype=float)
    var_emulator = np.asarray(var_emulator, dtype=float)
    z = np.asarray(z, dtype=float)
    var_obs = np.asarray(var_obs, dtype=float)
    return np.abs(z - mean) / np.sqrt(var_emulator + var_obs)


def retained_mask(I, cutoff: float = 3.0, n_violate: int | None = None):
    """Boolean mask of points not ruled out.

    I is (n, K). n_violate outputs may exceed the cutoff: the default is 1 when
    K >= 3 (second-largest rule) and 0 otherwise (largest rule).
    """
    I = np.atleast_2d(I)
    K = I.shape[1]
    if n_violate is None:
        n_violate = 1 if K >= 3 else 0
    if not 0 <= n_violate < K:
        raise ValueError("n_violate must be in [0, K)")
    srt = -np.sort(-I, axis=1)            # descending
    return srt[:, n_violate] <= cutoff


@dataclass
class Wave:
    index: int
    design_unit: np.ndarray
    design_outputs: np.ndarray
    emulators: list
    n_alive_before: int
    n_alive_after: int


@dataclass
class HMResult:
    bounds: np.ndarray
    z: np.ndarray
    var_obs: np.ndarray
    cutoff: float
    n_violate: int
    pool_unit: np.ndarray
    alive: np.ndarray
    waves: list = field(default_factory=list)

    @property
    def retained_fraction(self) -> float:
        return float(self.alive.mean())

    def retained_box(self):
        """Physical bounding box (d, 2) of the points still plausible."""
        if not self.alive.any():
            return None
        pts = self.pool_unit[self.alive]
        lo, hi = self.bounds[:, 0], self.bounds[:, 1]
        return np.column_stack([lo + pts.min(axis=0) * (hi - lo),
                                lo + pts.max(axis=0) * (hi - lo)])

    def plausible(self, U_unit) -> np.ndarray:
        """Whether unit-cube points survive every wave's emulators."""
        U = np.atleast_2d(np.asarray(U_unit, dtype=float))
        keep = np.ones(U.shape[0], dtype=bool)
        for w in self.waves:
            mean, var = _predict_all(w.emulators, U)
            I = implausibility(mean, var, self.z, self.var_obs)
            keep &= retained_mask(I, self.cutoff, self.n_violate)
        return keep


def _predict_all(emulators, U):
    means, vars_ = [], []
    for g in emulators:
        m, v = g.predict(U, include_noise=False)
        means.append(m)
        vars_.append(v)
    return np.column_stack(means), np.column_stack(vars_)


def history_match(simulator, bounds, z, var_obs, n_waves: int = 3,
                  n_design=(60, 60, 60), pool_size: int = 20000,
                  cutoff: float = 3.0, n_violate: int | None = None,
                  seed=None, gp_kwargs=None) -> HMResult:
    """Run history matching in waves.

    simulator  callable (n, d) physical inputs -> (n, K) outputs. Replicate
               averaging, if any, is the caller's job; the seed variance goes
               into var_obs.
    bounds     (d, 2) physical [low, high] per input.
    z          (K,) observed targets.
    var_obs    (K,) observation variances (noise + discrepancy + seed variance).
    n_design   simulator runs per wave (a sequence; the last value is reused
               if there are more waves than entries).
    """
    bounds = np.asarray(bounds, dtype=float)
    z = np.asarray(z, dtype=float).ravel()
    var_obs = np.asarray(var_obs, dtype=float).ravel()
    if var_obs.size == 1 and z.size > 1:
        var_obs = np.full(z.size, var_obs[0])
    d = bounds.shape[0]
    K = z.size
    if n_violate is None:
        n_violate = 1 if K >= 3 else 0
    rng = np.random.default_rng(seed)
    gp_kwargs = dict(gp_kwargs or {})
    lo, hi = bounds[:, 0], bounds[:, 1]

    pool = latin_hypercube(pool_size, d, rng)
    res = HMResult(bounds=bounds, z=z, var_obs=var_obs, cutoff=cutoff,
                   n_violate=n_violate, pool_unit=pool,
                   alive=np.ones(pool_size, dtype=bool))

    for w in range(n_waves):
        n_w = n_design[min(w, len(n_design) - 1)]
        if w == 0:
            U = maximin_lhs(n_w, d, seed=int(rng.integers(2**31)))
        else:
            alive_idx = np.flatnonzero(res.alive)
            if alive_idx.size == 0:
                warnings.warn("no plausible points left; stopping early")
                break
            pick = maximin_subset(pool[alive_idx], n_w, rng)
            U = pool[alive_idx[pick]]
        Y = np.asarray(simulator(lo + U * (hi - lo)), dtype=float).reshape(U.shape[0], K)
        emus = [GP(seed=int(rng.integers(2**31)), **gp_kwargs).fit(U, Y[:, k])
                for k in range(K)]
        before = int(res.alive.sum())
        alive_idx = np.flatnonzero(res.alive)
        mean, var = _predict_all(emus, pool[alive_idx])
        I = implausibility(mean, var, z, var_obs)
        res.alive[alive_idx] = retained_mask(I, cutoff, n_violate)
        res.waves.append(Wave(index=w, design_unit=U, design_outputs=Y,
                              emulators=emus, n_alive_before=before,
                              n_alive_after=int(res.alive.sum())))
    return res
