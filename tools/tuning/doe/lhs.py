"""Latin hypercube designs, maximin-optimised, and maximin subset selection.

Designs live in the unit cube [0, 1]^d; callers map them to physical bounds.
The space-filling criterion is Morris-Mitchell phi_p (p = 15 by default), which
approximates the maximin distance but is smooth enough for pairwise-swap
hill-climbing. Lower phi_p is better.
"""
from __future__ import annotations

import numpy as np


def latin_hypercube(n: int, d: int, rng: np.random.Generator) -> np.ndarray:
    """Random Latin hypercube: each column has one point in each of n strata."""
    strata = np.argsort(rng.random((n, d)), axis=0)
    return (strata + rng.random((n, d))) / n


def _pair_index(n: int):
    return np.triu_indices(n, k=1)


def phi_p(X: np.ndarray, p: float = 15.0) -> float:
    """Morris-Mitchell criterion: (sum_{i<j} d_ij^-p)^(1/p). Lower is better."""
    n = X.shape[0]
    i, j = _pair_index(n)
    diff = X[i] - X[j]
    dist = np.sqrt(np.einsum("ij,ij->i", diff, diff))
    dist = np.maximum(dist, 1e-300)
    # log-sum-exp style scaling to avoid overflow for very close pairs
    logs = -p * np.log(dist)
    m = logs.max()
    return float(np.exp((m + np.log(np.exp(logs - m).sum())) / p))


def min_distance(X: np.ndarray) -> float:
    """Smallest pairwise Euclidean distance in X."""
    n = X.shape[0]
    i, j = _pair_index(n)
    diff = X[i] - X[j]
    return float(np.sqrt(np.einsum("ij,ij->i", diff, diff)).min())


def maximin_lhs(n: int, d: int, seed=None, n_starts: int = 10,
                n_iter: int = 2000, p: float = 15.0) -> np.ndarray:
    """Maximin Latin hypercube in [0, 1]^d.

    Starts from the best of n_starts random Latin hypercubes, then runs
    n_iter column-wise swap moves, accepting any move that does not increase
    phi_p. Column structure (one point per stratum) is preserved by swaps.
    """
    rng = np.random.default_rng(seed)
    best, best_score = None, np.inf
    for _ in range(max(1, n_starts)):
        X = latin_hypercube(n, d, rng)
        s = phi_p(X, p)
        if s < best_score:
            best, best_score = X, s
    X, score = best, best_score
    if n >= 3:
        for _ in range(n_iter):
            j = rng.integers(d)
            a, b = rng.choice(n, size=2, replace=False)
            Y = X.copy()
            Y[[a, b], j] = Y[[b, a], j]
            s = phi_p(Y, p)
            if s <= score:
                X, score = Y, s
    return X


def maximin_subset(pool: np.ndarray, m: int, rng: np.random.Generator) -> np.ndarray:
    """Greedy farthest-point selection of m rows from pool (indices returned).

    Starts from a random row and repeatedly adds the pool point farthest from
    the chosen set. Used to place design points inside a retained region.
    """
    pool = np.asarray(pool, dtype=float)
    N = pool.shape[0]
    m = min(m, N)
    chosen = np.empty(m, dtype=int)
    chosen[0] = rng.integers(N)
    dmin = np.sqrt(((pool - pool[chosen[0]]) ** 2).sum(axis=1))
    for k in range(1, m):
        nxt = int(np.argmax(dmin))
        chosen[k] = nxt
        dmin = np.minimum(dmin, np.sqrt(((pool - pool[nxt]) ** 2).sum(axis=1)))
    return chosen
