"""Five-tree hemlock clump in an open field, with conical crowns.

Crown: cone, apex up. Base at Z_BASE = 6 m, apex at Z_APEX = 20 m, base radius 3.5 m.
Light: ray march from each floor cell toward the sun, step 0.2 m, optical depth = K * path length inside crowns.
Reference: full-day sweep (5-minute steps, weight sin(alt)). Approximations carry the day's weight W in one or two passes.
Metric: shadow-footprint IoU and shadow RMSE (cells with sweep transmission < 0.9), plus total/sweep.
"""
import numpy as np

LAT = np.radians(44.0)
PLOT, CELL = 40.0, 1.0
Z_BASE, Z_APEX, R_BASE = 6.0, 20.0, 3.5
K = 0.5
STEP = 0.2

rng = np.random.default_rng(7)
ang = rng.uniform(0, 2 * np.pi, 5)
rad = 2.5 * np.sqrt(rng.uniform(0, 1, 5))
CENTRES = np.column_stack([PLOT / 2 + rad * np.cos(ang), PLOT / 2 + rad * np.sin(ang)])

gx, gy = np.meshgrid(np.arange(CELL / 2, PLOT, CELL), np.arange(CELL / 2, PLOT, CELL))
FLOOR = np.column_stack([gx.ravel(), gy.ravel()])
T_STEPS = np.arange(0.0, 40.0, STEP)


def transmission(v):
    """exp(-K * path length in cones) from each floor cell toward unit sun vector v (E, N, U)."""
    dx, dy, dz = v
    tau = np.zeros(FLOOR.shape[0])
    # sample points along each ray: (cells, steps)
    px = FLOOR[:, 0:1] + T_STEPS[None, :] * dx
    py = FLOOR[:, 1:2] + T_STEPS[None, :] * dy
    pz = T_STEPS[None, :] * dz
    inside = np.zeros_like(px, dtype=bool)
    for cx, cy in CENTRES:
        frac = (Z_APEX - pz) / (Z_APEX - Z_BASE)
        r2 = (px - cx) ** 2 + (py - cy) ** 2
        ok = (pz >= Z_BASE) & (pz <= Z_APEX) & (r2 <= (R_BASE * frac) ** 2)
        inside |= ok
    tau = K * STEP * inside.sum(axis=1)
    return np.exp(-tau)


def sun_vec(decl_deg, H):
    d = np.radians(decl_deg)
    E = -np.cos(d) * np.sin(H)
    N = np.cos(LAT) * np.sin(d) - np.sin(LAT) * np.cos(d) * np.cos(H)
    U = np.sin(LAT) * np.sin(d) + np.cos(LAT) * np.cos(d) * np.cos(H)
    v = np.array([E, N, U])
    return v / np.linalg.norm(v), U


def day_path(decl_deg, step_min=5.0):
    out = []
    for t in np.arange(0.0, 24.0, step_min / 60.0):
        v, U = sun_vec(decl_deg, np.radians(15.0 * (t - 12.0)))
        if U <= 0:
            continue
        out.append((v, np.degrees(np.arcsin(U)), U * step_min / 60.0))
    return out


def approx_vec(alt_deg, az_from_south_deg):
    h, th = np.radians(alt_deg), np.radians(az_from_south_deg)
    return np.array([np.cos(h) * np.sin(th), -np.cos(h) * np.cos(th), np.sin(h)])


def report(name, decl):
    path = day_path(decl)
    W = sum(w for _, _, w in path)
    truth = sum(w * transmission(v) for v, _, w in path)
    noon = 90 - 44 + decl
    shade = truth / W < 0.9
    print(f"\n== {name}: noon altitude {noon:.1f} deg, {len(path)} sweep steps, shadow cells {shade.sum()} of {shade.size}")
    print(f"   {'approximation':<30s} {'shadow IoU':>11s} {'shadow RMSE':>12s} {'total/sweep':>12s}")

    def row(label, m):
        frac = m / W
        ms = frac < 0.9
        iou = np.logical_and(shade, ms).sum() / max(np.logical_or(shade, ms).sum(), 1)
        err = np.sqrt(np.mean((frac[shade] - truth[shade] / W) ** 2))
        print(f"   {label:<30s} {iou:11.3f} {err:12.3f} {m.sum() / truth.sum():12.3f}")

    up = min(noon + 15, 85)
    row("overhead (alt 90)", W * transmission(approx_vec(90, 0)))
    row(f"south, alt {noon:.0f} (noon)", W * transmission(approx_vec(noon, 0)))
    row(f"south, alt {up:.0f} (pushed up)", W * transmission(approx_vec(up, 0)))
    row(f"SE+SW at alt {noon:.0f}", 0.5 * W * (transmission(approx_vec(noon, 45)) + transmission(approx_vec(noon, -45))))
    row(f"SE+SW at alt {up:.0f}", 0.5 * W * (transmission(approx_vec(up, 45)) + transmission(approx_vec(up, -45))))


if __name__ == "__main__":
    report("equinox", 0.0)
    report("summer solstice", 23.44)
