"""Floor-flux approximations for a hemlock stand: full-day sweep versus 1-2 sun passes.

Synthetic stand: ellipsoid crowns on a flat 30 m x 30 m plot, 1 m floor grid.
Truth: equinox day, 5-minute sun steps from sunrise to sunset at 44 N, weight sin(alt).
Approximations: one or two sun directions that carry the whole day's weight.
Metrics per approximation: pattern correlation with truth, and mean ratio to truth.
"""
import numpy as np

LAT = np.radians(44.0)
K = 0.5                      # extinction per metre of crown chord (illustrative, hemlock-like)
N_TREES, PLOT, RNG_SEED = 40, 30.0, 7

rng = np.random.default_rng(RNG_SEED)
# crowns: centre x,y uniform; ellipsoid centre z=13 m, semi-axes 4 m horizontal, 7 m vertical
centres = np.column_stack([rng.uniform(0, PLOT, N_TREES), rng.uniform(0, PLOT, N_TREES)])
A_H, A_V, Z_C = 4.0, 7.0, 13.0
gx, gy = np.meshgrid(np.arange(0.5, PLOT, 1.0), np.arange(0.5, PLOT, 1.0))
floor = np.column_stack([gx.ravel(), gy.ravel(), np.zeros(gx.size)])


def chord_total(dirs):
    """Summed optical depth from each floor point along unit direction dirs (n,3).
    Returns array (cells,) of transmission exp(-K * sum chord)."""
    tau = np.zeros(floor.shape[0])
    for cx, cy in centres:
        # ray p + t d; ellipsoid (x-cx)^2/a^2 + (y-cy)^2/a^2 + (z-zc)^2/b^2 = 1
        ox = floor[:, 0] - cx
        oy = floor[:, 1] - cy
        oz = floor[:, 2] - Z_C
        dx, dy, dz = dirs
        a2, b2 = A_H * A_H, A_V * A_V
        qa = (dx * dx + dy * dy) / a2 + dz * dz / b2
        qb = 2 * ((ox * dx + oy * dy) / a2 + oz * dz / b2)
        qc = (ox * ox + oy * oy) / a2 + oz * oz / b2 - 1.0
        disc = qb * qb - 4 * qa * qc
        hit = disc > 0
        s = np.sqrt(np.where(hit, disc, 0.0))
        t1 = (-qb - s) / (2 * qa)
        t2 = (-qb + s) / (2 * qa)
        # chord only where the ray is ahead of the floor point
        t1 = np.maximum(t1, 0.0)
        t2 = np.maximum(t2, 0.0)
        chord = np.where(hit, t2 - t1, 0.0)
        tau += chord
    return np.exp(-K * tau)


def sun_vec(alt_deg, az_from_south_deg):
    """Unit vector to the sun. Azimuth measured from south; positive = toward east."""
    h = np.radians(alt_deg)
    th = np.radians(az_from_south_deg)
    return np.array([np.cos(h) * np.sin(th), -np.cos(h) * np.cos(th), np.sin(h)])


def sun_path_equinox(step_min=5.0):
    """Equinox sun positions from sunrise to sunset: returns list of (alt, unit vec, weight sin(alt)*dt)."""
    out = []
    dt_h = step_min / 60.0
    for t in np.arange(0.0, 24.0, dt_h):
        H = np.radians(15.0 * (t - 12.0))
        sin_alt = np.sin(LAT) * 0 + np.cos(LAT) * np.cos(H)   # equinox: declination 0
        alt = np.degrees(np.arcsin(np.clip(sin_alt, -1, 1)))
        if alt <= 0:
            continue
        E = -np.cos(0) * np.sin(H)
        N = -np.sin(LAT) * np.cos(H) * -1 * -1  # placeholder replaced below
        # standard equinox form: E = -sinH, N = -sin(lat)*cosH, U = cos(lat)*cosH
        E = -np.sin(H)
        N = -np.sin(LAT) * np.cos(H)
        U = np.cos(LAT) * np.cos(H)
        v = np.array([E, N, U])
        v = v / np.linalg.norm(v)
        out.append((alt, v, np.sin(np.radians(alt)) * dt_h))
    return out


path = sun_path_equinox()
W_DAY = sum(w for _, _, w in path)          # daily horizontal beam weight, hours * sin units

print(f"equinox day, {len(path)} sun steps, W_day = {W_DAY:.3f} (sum of sin(alt) x hours)")
print("building truth ...")
truth = np.zeros(floor.shape[0])
for alt, v, w in path:
    # direction from floor to sun is v (sun is above)
    truth += w * chord_total(v)
truth_mean = truth.mean()


def score(name, maps):
    approx = np.zeros(floor.shape[0])
    for m in maps:
        approx += m
    corr = np.corrcoef(truth, approx)[0, 1]
    ratio = approx.mean() / truth_mean
    rmse = np.sqrt(np.mean((approx / approx.mean() - truth / truth_mean) ** 2))
    print(f"{name:<42s} corr={corr:6.3f}  mean_ratio={ratio:6.3f}  rel_RMSE(pattern)={rmse:6.3f}")


def approx_map(alt, az):
    """One approximation pass carrying the whole day's weight W_DAY, split across passes by the caller."""
    return chord_total(sun_vec(alt, az))


print("\n--- one pass (carries all of W_day) ---")
score("truth (5-min sweep)", [truth])
score("overhead (alt 90)", [W_DAY * approx_map(90.0, 0.0)])
for alt in [46.0, 55.0, 60.0, 70.0, 80.0]:
    tag = " (solar noon, equinox)" if alt == 46.0 else ""
    score(f"south, alt {alt:.0f}{tag}", [W_DAY * approx_map(alt, 0.0)])

print("\n--- two passes, each carries half of W_day (SE and SW) ---")
for alt in [46.0, 55.0, 60.0, 70.0]:
    score(f"SE+SW at alt {alt:.0f}", [0.5 * W_DAY * approx_map(alt, 45.0),
                                       0.5 * W_DAY * approx_map(alt, -45.0)])
