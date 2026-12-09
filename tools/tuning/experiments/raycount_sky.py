"""Sky (diffuse) convergence, fixed: each n gets its own Fibonacci set of n directions, compared with the 512 reference."""
import numpy as np
import importlib.util
spec = importlib.util.spec_from_file_location('rc', 'experiments/raycount.py')
rc = importlib.util.module_from_spec(spec); spec.loader.exec_module(rc)
D = np.load("out/raycount/matrices.npz")
TS, ws, TV, wv = D["TS"], D["ws"], D["TV"], D["wv"]
FD = 0.3
sun_ref = (ws[:, None] * TS).sum(0) / ws.sum()
sky_ref = (wv[:, None] * TV).sum(0) / wv.sum()
F_ref = (1 - FD) * sun_ref + FD * sky_ref
mean_ref = F_ref.mean()
sparse = (F_ref > 0.05) & (F_ref < 0.5)
print(f"{'n':>5s} {'fib rel RMSE':>13s} {'fib sparse':>11s}")
for n in [8, 16, 32, 46, 64, 128, 256, 512]:
    v, w = rc.sky_dirs(n)
    T = np.stack([rc.trans(x) for x in v])
    sky = (w[:, None] * T).sum(0) / w.sum()
    F = (1 - FD) * sun_ref + FD * sky
    rel = np.sqrt(np.mean((F - F_ref) ** 2)) / mean_ref
    sp = np.sqrt(np.mean((F[sparse] - F_ref[sparse]) ** 2)) / F_ref[sparse].mean()
    print(f"{n:5d} {rel:13.4f} {sp:11.4f}")
