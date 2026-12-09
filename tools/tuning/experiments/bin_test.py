"""Sky-position binning versus stratified sampling at equal direction counts, on the existing reference matrices."""
import numpy as np, importlib.util
D = np.load("out/raycount/matrices.npz"); TS, ws = D["TS"], D["ws"]
spec = importlib.util.spec_from_file_location('rc', 'experiments/raycount.py')
rc = importlib.util.module_from_spec(spec); spec.loader.exec_module(rc)
S, _ = rc.sun_dirs()
ref = (ws[:, None] * TS).sum(0) / ws.sum()
mask = (ref > 0.05) & (ref < 0.5); mean = ref.mean()
def err(F):
    return (np.sqrt(np.mean((F - ref) ** 2)) / mean, np.sqrt(np.mean((F[mask] - ref[mask]) ** 2)) / ref[mask].mean())
rng = np.random.default_rng(1)
alt = np.arcsin(np.clip(S[:, 2], -1, 1)); az = np.arctan2(S[:, 0], S[:, 1])
for K in [60, 120, 250]:
    # binning: grid of sky cells; one representative per occupied cell, weight = summed sun weight in the cell
    na = int(np.sqrt(K)); edges_a = np.linspace(0, np.pi/2, na + 1); edges_z = np.linspace(-np.pi, np.pi, na + 1)
    ia = np.clip(np.digitize(alt, edges_a) - 1, 0, na - 1); iz = np.clip(np.digitize(az, edges_z) - 1, 0, na - 1)
    cell = ia * na + iz
    F = np.zeros(ref.size); tw = 0.0
    for c in np.unique(cell):
        members = np.where(cell == c)[0]; w = ws[members].sum()
        rep = rng.choice(members, p=ws[members] / w)
        F += w * TS[rep]; tw += w
    F /= tw
    # stratified baseline with the same count: one random direction per time-ordered bin
    edges = np.linspace(0, TS.shape[0], K + 1).astype(int)
    idx = np.array([rng.integers(a, max(b, a + 1)) for a, b in zip(edges[:-1], edges[1:])])
    Fs = (ws[idx, None] * TS[idx]).sum(0) / ws[idx].sum()
    b = err(F); s = err(Fs)
    print(f"K~{K:4d}  bins used {len(np.unique(cell)):4d}  binned: all {b[0]:.4f} sparse {b[1]:.4f} | stratified: all {s[0]:.4f} sparse {s[1]:.4f}")
