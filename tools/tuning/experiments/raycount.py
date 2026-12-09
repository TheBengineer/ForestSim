"""Convergence of floor light with the number of ray directions.

Scene: 160 ellipsoid crowns (lognormal size) on a 60 x 60 m plot, 1 m floor grid, 44 N.
Sun: leaf-on season (every 7 days, May to September), 15-minute steps while the sun is up.
     Weight sin(alt) * dt, altitude measured from the horizontal.
Sky: overcast distribution, 512 directions over the hemisphere, weight sin(alt) * (1 + 2 sin(alt)) / 3.
Reference: all sun and sky directions. Candidate: subsets of n directions (random, stratified, importance).
Metrics: relative RMSE over all floor cells, and over 'sparse-light' cells (reference transmission 0.05-0.5),
which are the cells where seedling survival is decided.
"""
import numpy as np, time, json

LAT = np.radians(44.0)
PLOT, CELL = 60.0, 1.0
rng = np.random.default_rng(3)
N_TREES = 160
cx = rng.uniform(0, PLOT, N_TREES); cy = rng.uniform(0, PLOT, N_TREES)
r = np.exp(rng.normal(np.log(2.5), 0.35, N_TREES))        # horizontal semi-axis (m)
av = 1.5 * r                                              # vertical semi-axis (m)
base = rng.uniform(2.0, 6.0, N_TREES)
zc = base + av                                            # crown centre height (m)
K = 0.5                                                   # extinction per metre of chord (illustrative)

gx, gy = np.meshgrid(np.arange(CELL / 2, PLOT, CELL), np.arange(CELL / 2, PLOT, CELL))
FX = gx.ravel().astype(np.float32); FY = gy.ravel().astype(np.float32)
NC = FX.size

def trans(v):
    """Transmission from every floor cell toward unit vector v (E, N, U). Analytic ellipsoid chords."""
    dx, dy, dz = (np.float32(c) for c in v)
    ox = FX[None, :] - cx[:, None].astype(np.float32)
    oy = FY[None, :] - cy[:, None].astype(np.float32)
    oz = (0.0 - zc[:, None]).astype(np.float32) * np.ones((1, NC), np.float32)
    ah2 = (r * r)[:, None].astype(np.float32); av2 = (av * av)[:, None].astype(np.float32)
    qa = (dx * dx + dy * dy) / ah2 + dz * dz / av2
    qb = 2 * ((ox * dx + oy * dy) / ah2 + oz * dz / av2)
    qc = (ox * ox + oy * oy) / ah2 + oz * oz / av2 - 1.0
    disc = qb * qb - 4 * qa * qc
    hit = disc > 0
    s = np.sqrt(np.where(hit, disc, 0.0))
    t1 = np.maximum((-qb - s) / (2 * qa), 0.0)
    t2 = np.maximum((-qb + s) / (2 * qa), 0.0)
    chord = np.where(hit, t2 - t1, 0.0)
    return np.exp(-K * chord.sum(axis=0)).astype(np.float32)

def sun_dirs():
    out, w = [], []
    for doy in range(121, 274, 7):                         # May to September, weekly
        d = np.radians(23.44) * np.sin(np.radians(360.0 * (284 + doy) / 365.0))
        for t in np.arange(0.0, 24.0, 0.25):
            H = np.radians(15.0 * (t - 12.0))
            E = -np.cos(d) * np.sin(H)
            N = np.cos(LAT) * np.sin(d) - np.sin(LAT) * np.cos(d) * np.cos(H)
            U = np.sin(LAT) * np.sin(d) + np.cos(LAT) * np.cos(d) * np.cos(H)
            if U <= 0: continue
            v = np.array([E, N, U]); v /= np.linalg.norm(v)
            out.append(v); w.append(U * 0.25 / 1.0)        # sin(alt) * dt (hours)
    return np.array(out), np.array(w)

def sky_dirs(n=512):
    i = np.arange(n) + 0.5
    z = i / n                                              # uniform in U over the hemisphere
    phi = np.pi * (1 + 5 ** 0.5) * i
    rr = np.sqrt(1 - z * z)
    v = np.column_stack([rr * np.cos(phi), rr * np.sin(phi), z])
    w = z * (1 + 2 * z) / 3.0
    return v, w

if __name__ == "__main__":
    t0 = time.time()
    S, ws = sun_dirs()
    V, wv = sky_dirs(512)
    print(f"sun directions {len(S)}, sky directions {len(V)}")
    TS = np.stack([trans(v) for v in S])                  # (n_sun, cells)
    print(f"sun matrix built in {time.time() - t0:.1f} s")
    TV = np.stack([trans(v) for v in V])
    print(f"sky matrix built in {time.time() - t0:.1f} s")
    np.savez_compressed("out/raycount/matrices.npz", TS=TS, ws=ws, TV=TV, wv=wv)
    print("saved out/raycount/matrices.npz")
