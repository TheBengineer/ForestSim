"""Test 2: Spearman correlation between targets across the 261 runs of out/20261208-202116.

The x_<id> columns of runs.csv are each target's simulated value for each run. The Spearman matrix
is the Pearson correlation of average ranks. The effective number of independent targets uses the
eigenvalues of that matrix (constant columns are dropped, since they have no rank):
  - Li and Ji (2005):  M_eff = sum_i [ I(lambda_i >= 1) + (lambda_i - floor(lambda_i)) ]
  - Nyholt (2004):     M_eff = 1 + (M - 1) * (1 - Var(lambda) / M)
  - participation ratio: (sum lambda)^2 / sum lambda^2 (a simple cross-check)
"""
import csv
import math
import os

import numpy as np

from common import T, md_table, ensure_dir

STRONG = 0.9


def load(runs_dir):
    with open(os.path.join(runs_dir, "runs.csv"), newline="") as f:
        rows = list(csv.DictReader(f))
    ids = [t["id"] for t in T.all_targets()]
    X = np.array([[float(r[f"x_{i}"]) for i in ids] for r in rows], dtype=float)
    return ids, X


def average_ranks(v):
    order = np.argsort(v, kind="mergesort")
    ranks = np.empty(len(v), dtype=float)
    i = 0
    while i < len(v):
        j = i
        while j + 1 < len(v) and v[order[j + 1]] == v[order[i]]:
            j += 1
        ranks[order[i:j + 1]] = 0.5 * (i + j)
        i = j + 1
    return ranks


def spearman_matrix(X):
    R = np.column_stack([average_ranks(X[:, j]) for j in range(X.shape[1])])
    return np.corrcoef(R, rowvar=False)


def effective_counts(C):
    lam = np.sort(np.linalg.eigvalsh(C))[::-1]
    lam = np.clip(lam, 0.0, None)
    M = len(lam)
    li_ji = float(sum((1.0 if l >= 1.0 else 0.0) + (l - math.floor(l)) for l in lam))
    nyholt = 1.0 + (M - 1) * (1.0 - float(np.var(lam, ddof=1)) / M)
    pr = float(lam.sum() ** 2 / (lam ** 2).sum())
    return dict(M=M, li_ji=li_ji, nyholt=nyholt, pr=pr, top=lam[:5])


def run(raw_dir, runs_dir):
    ids, X = load(runs_dir)
    n_runs = X.shape[0]
    const = [ids[j] for j in range(X.shape[1]) if np.ptp(X[:, j]) == 0]
    keep = [j for j in range(X.shape[1]) if ids[j] not in const]
    C = spearman_matrix(X[:, keep])
    kept_ids = [ids[j] for j in keep]
    np.savetxt(os.path.join(ensure_dir(raw_dir), "spearman_matrix.csv"), C, delimiter=",", fmt="%.4f",
               header=",".join(kept_ids), comments="")
    eff = effective_counts(C)
    pairs = []
    for a in range(len(kept_ids)):
        for b in range(a + 1, len(kept_ids)):
            if abs(C[a, b]) >= STRONG:
                pairs.append((kept_ids[a], kept_ids[b], C[a, b]))
    pairs.sort(key=lambda p: -abs(p[2]))
    return dict(n_runs=n_runs, n_targets=len(ids), const=const, eff=eff, pairs=pairs, C=C, ids=kept_ids)


def table(res):
    eff = res["eff"]
    summary = [
        ["runs", res["n_runs"]],
        ["targets in matrix", f"{res['n_targets']} (dropped, constant across runs: {', '.join(res['const']) or 'none'})"],
        ["targets used", eff["M"]],
        ["effective independent targets, Li and Ji", f"{eff['li_ji']:.1f}"],
        ["effective independent targets, Nyholt", f"{eff['nyholt']:.1f}"],
        ["participation ratio (sum lambda)^2 / sum lambda^2", f"{eff['pr']:.1f}"],
        ["largest eigenvalues", ", ".join(f"{v:.2f}" for v in eff["top"])],
        [f"pairs with |Spearman| >= {STRONG}", len(res["pairs"])],
    ]
    out = [md_table(["quantity", "value"], summary), ""]
    if res["pairs"]:
        rows = [[a, b, f"{r:+.3f}"] for a, b, r in res["pairs"][:25]]
        out.append(md_table(["target A", "target B", "Spearman"], rows))
        if len(res["pairs"]) > 25:
            out.append(f"\n({len(res['pairs']) - 25} more pairs in spearman_matrix.csv in the raw folder.)")
    return "\n".join(out)


if __name__ == "__main__":
    import sys
    raw = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "out", "phase0")
    runs = sys.argv[2] if len(sys.argv) > 2 else "/home/ben/projects/ForestSim/tools/tuning/out/20261208-202116"
    print(table(run(raw, runs)))
