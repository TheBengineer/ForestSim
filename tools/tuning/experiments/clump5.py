"""Five-tree clump in an open field: full-day sweep vs one- and two-pass sun approximations.

Geometry: 5 ellipsoid crowns clustered within ~2.5 m of the plot centre, plot 40 m x 40 m, 1 m floor grid.
Crowns: centre height 13 m, semi-axes 4 m horizontal, 7 m vertical (hemlock-like). Extinction K per metre of chord.
Sun: 44 N, declination for the chosen day, 5-minute steps, weight sin(alt) * dt.
Reference: full-day sweep. Approximations carry the whole day's weight W in one pass, or half each in two.
Reported: pattern correlation with the sweep, and total absorbed flux relative to the sweep.
"""
import numpy as np

LAT = np.radians(44.0)
PLOT, CELL = 40.0, 1.0
A_H, A_V, Z_C = 4.0, 7.0, 13.0
K = 0.5
RNG_SEED = 7

rng = np.random.default_rng(RNG_SEED)
# five trees in a cluster: random offsets within a 2.5 m disc around the centre
ang = rng.uniform(0, 2 * np.pi, 5)
rad = 2.5 * np.sqrt(rng.uniform(0, 1, 5))
CENTRES = np.column_stack([PLOT / 2 + rad * np.cos(ang), PLOT / 2 + rad * np.sin(ang)])

gx, gy = np.meshgrid(np.arange(CELL / 2, PLOT, CELL), np.arange(CELL / 2, PLOT, CELL))
FLOOR = np.column_stack([gx.ravel(), gy.ravel(), np.zeros(gx.size)])


def transmission(v):
    """exp(-K * optical depth) from each floor cell toward unit sun vector v (E, N, U)."""
    tau = np.zeros(FLOOR.shape[0])
    dx, dy, dz = v
    a2, b2 = A_H * A_H, A_V * A_V
    for cx, cy in CENTRES:
        ox = FLOOR[:, 0] - cx
        oy = FLOOR[:, 1] - cy
        oz = FLOOR[:, 2] - Z_C
        qa = (dx * dx + dy * dy) / a2 + dz * dz / b2
        qb = 2 * ((ox * dx + oy * dy) / a2 + oz * dz / b2)
        qc = (ox * ox + oy * oy) / a2 + oz * oz / b2 - 1.0
        disc = qb * qb - 4 * qa * qc
        hit = disc > 0
        s = np.sqrt(np.where(hit, disc, 0.0))
        t1 = np.maximum((-qb - s) / (2 * qa), 0.0)
        t2 = np.maximum((-qb + s) / (2 * qa), 0.0)
        tau += np.where(hit, t2 - t1, 0.0)
    return np.exp(-K * tau)


def sun_vec(decl_deg, H_rad):
    """Unit sun vector (E, N, U) at declination decl and hour angle H (north positive, east positive)."""
    d = np.radians(decl_deg)
    E = -np.cos(d) * np.sin(H_rad)
    N = np.cos(LAT) * np.sin(d) - np.sin(LAT) * np.cos(d) * np.cos(H_rad)
    U = np.sin(LAT) * np.sin(d) + np.cos(LAT) * np.cos(d) * np.cos(H_rad)
    v = np.array([E, N, U])
    return v / np.linalg.norm(v), U


def day_path(decl_deg, step_min=5.0):
    """Sun-up steps for a day: list of (unit vector, altitude deg, weight sin(alt) * dt_h)."""
    out = []
    for t in np.arange(0.0, 24.0, step_min / 60.0):
        H = np.radians(15.0 * (t - 12.0))
        v, U = sun_vec(decl_deg, H)
        if U <= 0:
            continue
        out.append((v, np.degrees(np.arcsin(U)), U * step_min / 60.0))
    return out


def approx_vec(decl_deg, alt_deg, az_from_south_deg):
    """A single sun direction at a chosen altitude and azimuth from south (east positive)."""
    h = np.radians(alt_deg)
    th = np.radians(az_from_south_deg)
    return np.array([np.cos(h) * np.sin(th), -np.cos(h) * np.cos(th), np.sin(h)])


def report(day_name, decl):
    path = day_path(decl)
    W = sum(w for _, _, w in path)
    truth = sum(w * transmission(v) for v, _, w in path)
    noon_alt = 90 - 44 + decl
    print(f"\n== {day_name}: declination {decl:+.1f}, noon altitude {noon_alt:.1f} deg, W_day = {W:.3f}")
    print(f"   sweep: {len(path)} steps; mean floor transmission across the plot = {truth.mean() / W:.3f}")
    rows = []
    shade = truth / W < 0.9                      # sweep's shadow footprint (transmission under 0.9)
    def add(name, m):
        frac = m / W                               # transmission-like, per cell
        t_frac = truth / W
        tot = m.sum() / truth.sum()
        m_shade = frac < 0.9
        inter = np.logical_and(shade, m_shade).sum()
        union = np.logical_or(shade, m_shade).sum()
        iou = inter / union if union else 1.0
        err = np.sqrt(np.mean((frac[shade] - t_frac[shade]) ** 2)) if shade.any() else 0.0
        rows.append((name, iou, err, tot))
    add("overhead (alt 90)", W * transmission(approx_vec(decl, 90, 0)))
    add(f"south, alt {noon_alt:.0f} (solar noon)", W * transmission(approx_vec(decl, noon_alt, 0)))
    add(f"south, alt {min(noon_alt + 15, 85):.0f} (pushed up)", W * transmission(approx_vec(decl, min(noon_alt + 15, 85), 0)))
    add(f"south, alt {max(noon_alt - 15, 10):.0f} (pushed down)", W * transmission(approx_vec(decl, max(noon_alt - 15, 10), 0)))
    add(f"SE+SW at alt {noon_alt:.0f}", 0.5 * W * transmission(approx_vec(decl, noon_alt, 45)) + 0.5 * W * transmission(approx_vec(decl, noon_alt, -45)))
    add(f"SE+SW at alt {min(noon_alt + 15, 85):.0f}", 0.5 * W * transmission(approx_vec(decl, min(noon_alt + 15, 85), 45)) + 0.5 * W * transmission(approx_vec(decl, min(noon_alt + 15, 85), -45)))
    print(f"   shadow cells (sweep T<0.9): {shade.sum()} of {shade.size}")
    print(f"   {'approximation':<34s} {'shadow IoU':>11s} {'shadow RMSE':>12s} {'total/sweep':>12s}")
    for name, iou, err, t in rows:
        print(f"   {name:<34s} {iou:11.3f} {err:12.3f} {t:12.3f}")


if __name__ == "__main__":
    print("tree centres (m):", np.round(CENTRES, 2).tolist())
    report("equinox", 0.0)
    report("summer solstice", 23.44)
