"""Error of floor light versus number of directions, using the matrices from raycount.py.

Combined floor light F = (1 - f_d) * sun_mean + f_d * sky_mean, f_d = 0.3 diffuse share (assumption).
Strategies for choosing n of the 1246 sun directions:
  random   : n uniform draws without replacement, equal weight n^-1 * sum(w)
  stratified: divide the time-ordered path into n bins, one random direction per bin
  importance: n draws with probability proportional to w, equal weights (unbiased)
  grid     : every (1246/n)-th direction in time order (what a fixed grid would do)
Sky: first n directions of the Fibonacci set (well spread), and a random subset for comparison.
Each random strategy is repeated 30 times; the table reports the mean.
"""
import numpy as np
D = np.load("out/raycount/matrices.npz")
TS, ws, TV, wv = D["TS"], D["ws"], D["TV"], D["wv"]
FD = 0.3
ns = np.arange(1, TS.shape[0] + 1)
sun_ref = (ws[:, None] * TS).sum(0) / ws.sum()
sky_ref = (wv[:, None] * TV).sum(0) / wv.sum()
F_ref = (1 - FD) * sun_ref + FD * sky_ref
mean_ref = F_ref.mean()
sparse = (F_ref > 0.05) & (F_ref < 0.5)
print(f"cells {F_ref.size}, sparse-light cells {sparse.sum()}, mean reference transmission {mean_ref:.3f}")

def errs(F):
    rel = np.sqrt(np.mean((F - F_ref) ** 2)) / mean_ref
    sp = np.sqrt(np.mean((F[sparse] - F_ref[sparse]) ** 2)) / F_ref[sparse].mean()
    return rel, sp

rng = np.random.default_rng(0)
N = TS.shape[0]
print("\nSUN directions (diffuse fixed at reference):")
print(f"{'n':>6s} {'random':>9s} {'strat':>9s} {'import':>9s} {'grid':>9s} | sparse: {'random':>7s} {'strat':>7s} {'import':>7s}")
for n in [8, 16, 32, 64, 128, 256, 512, 1246]:
    res = {'random': [], 'strat': [], 'import': []}
    for _ in range(30 if n < N else 1):
        idx = rng.choice(N, n, replace=False)
        sun = (ws[idx, None] * TS[idx]).sum(0) / ws[idx].sum()
        res['random'].append(errs((1 - FD) * sun + FD * sky_ref))
        edges = np.linspace(0, N, n + 1).astype(int)
        idx = np.array([rng.integers(a, max(b, a + 1)) for a, b in zip(edges[:-1], edges[1:])])
        sun = (ws[idx, None] * TS[idx]).sum(0) / ws[idx].sum()
        res['strat'].append(errs((1 - FD) * sun + FD * sky_ref))
        p = ws / ws.sum()
        idx = rng.choice(N, n, replace=True, p=p)
        sun = TS[idx].mean(0)
        res['import'].append(errs((1 - FD) * sun + FD * sky_ref))
    step = max(1, N // n)
    gidx = np.arange(0, N, step)[:n]
    sun = (ws[gidx, None] * TS[gidx]).sum(0) / ws[gidx].sum()
    g = errs((1 - FD) * sun + FD * sky_ref)
    m = {k: np.mean(v, axis=0) for k, v in res.items()}
    print(f"{n:6d} {m['random'][0]:9.4f} {m['strat'][0]:9.4f} {m['import'][0]:9.4f} {g[0]:9.4f} | sparse: {m['random'][1]:7.4f} {m['strat'][1]:7.4f} {m['import'][1]:7.4f}")

print("\nSKY directions (sun fixed at full reference):")
print(f"{'n':>6s} {'fibonacci':>10s} {'random':>9s} | sparse: {'fib':>7s} {'random':>7s}")
for n in [8, 16, 32, 46, 64, 128, 256, 512]:
    F_fib = (1 - FD) * sun_ref + FD * ((wv[:n, None] * TV[:n]).sum(0) / wv[:n].sum())
    rr = []
    for _ in range(30):
        idx = rng.choice(512, n, replace=False)
        rr.append(errs((1 - FD) * sun_ref + FD * ((wv[idx, None] * TV[idx]).sum(0) / wv[idx].sum())))
    rr = np.mean(rr, axis=0)
    fe = errs(F_fib)
    print(f"{n:6d} {fe[0]:10.4f} {rr[0]:9.4f} | sparse: {fe[1]:7.4f} {rr[1]:7.4f}")
