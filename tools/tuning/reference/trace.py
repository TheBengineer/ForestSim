"""Per-crown reference tracer (T13).

For every floor cell centre (a ray origin on the z = 0 plane) and one sun or sky direction v = (E, N, U):
  1. Candidate pairs (ray, crown) come from a conservative shadow-circle test.
  2. Each candidate pair gives an analytic chord: ellipsoid roots of the normalised quadric,
     cone roots of the closed-form quadratic clipped to the slab. Breakpoints are the shell
     and slice boundaries inside the chord, so every piece lies in exactly one cell.
  3. Event-sorted k-share mixing along each ray: between consecutive sorted events the active
     extinction is K = sum k_j, the interval absorbs T_in (1 - exp(-K L)), and the share to
     segment j is k_j / K. Absorption is accumulated with prefix sums, so one sort per ray block.

Output per direction:
  floor[f]   transmittance from floor cell f to the sky (per ray, 1 m cell centre)
  cells[c]   absorbed fraction of the beam over the floor footprint, mean over rays, per crown cell
Energy closure per direction: sum(cells) + mean(floor) == 1 (exact up to float64 rounding).
"""
import numpy as np

from scenes import cell_layout, floor_points

N_SHELL_MAX = 3
N_SLICE_MAX = 4
# breakpoint columns: lo, hi, 2 shell boundaries x 2 roots, 3 slice planes, 2 cone quadratic roots
N_BP = 2 + 4 + 3 + 2


def sun_directions(stride_days=3, step_min=10, doy0=121, doy1=273, lat_deg=44.0):
    """Sun above the horizon, May to September. Weight = sin(altitude) * dt (hours)."""
    lat = np.radians(lat_deg)
    dt_h = step_min / 60.0
    V, w, doy_out, hour_out = [], [], [], []
    for doy in range(doy0, doy1 + 1, stride_days):
        d = np.radians(23.44) * np.sin(np.radians(360.0 * (284 + doy) / 365.0))
        for t in np.arange(0.0, 24.0, dt_h):
            H = np.radians(15.0 * (t - 12.0))
            E = -np.cos(d) * np.sin(H)
            N = np.cos(lat) * np.sin(d) - np.sin(lat) * np.cos(d) * np.cos(H)
            U = np.sin(lat) * np.sin(d) + np.cos(lat) * np.cos(d) * np.cos(H)
            if U <= 0:
                continue
            v = np.array([E, N, U])
            v /= np.linalg.norm(v)
            V.append(v)
            w.append(U * dt_h)
            doy_out.append(doy)
            hour_out.append(t)
    return np.array(V), np.array(w), np.array(doy_out), np.array(hour_out)


def sky_directions(n=512):
    """Fibonacci hemisphere, uniform in U; overcast weight z (1 + 2z) / 3 (as in raycount.py)."""
    i = np.arange(n) + 0.5
    z = i / n
    phi = np.pi * (1 + 5 ** 0.5) * i
    rr = np.sqrt(1 - z * z)
    V = np.column_stack([rr * np.cos(phi), rr * np.sin(phi), z])
    w = z * (1 + 2 * z) / 3.0
    return V, w


class Scene:
    """Precomputed per-crown arrays and cell layout for tracing."""

    def __init__(self, sc):
        self.sc = sc
        self.off, self.n_cells = cell_layout(sc)
        self.zc = sc["z0"] + 0.5 * sc["H"]
        self.rs = np.sqrt(sc["R"] ** 2 + (0.5 * sc["H"]) ** 2)   # bounding sphere radius
        self.is_cone = sc["kind"] == 1
        self.ns = sc["n_shell"]
        self.nsl = sc["n_slice"]
        # shell boundary levels (equal volume): c_k = (k / n_shell)^(1/3), k = 1, 2
        self.shell_levels = []
        for k in (1, 2):
            lev = np.where(self.ns > k, (k / np.maximum(self.ns, 1)) ** (1.0 / 3.0), np.nan)
            lev = np.where(self.is_cone, np.nan, lev)
            self.shell_levels.append(lev)
        self.m = sc["R"] / sc["H"]                               # cone slope R / H


def _roots(A, B, C):
    """Real roots of A t^2 + B t + C = 0 (NaN where none). Linear fallback when A ~ 0."""
    lin = np.abs(A) < 1e-14
    disc = B * B - 4 * A * C
    sq = np.sqrt(np.where(disc >= 0, disc, np.nan))
    Asafe = np.where(lin, 1.0, A)
    r1 = (-B - sq) / (2 * Asafe)
    r2 = (-B + sq) / (2 * Asafe)
    r1 = np.where(lin, np.where(np.abs(B) > 1e-14, -C / np.where(B == 0, 1, B), np.nan), r1)
    r2 = np.where(lin, np.nan, r2)
    return r1, r2


def _trace_block(S, fx, fy, v):
    """Trace one block of floor rays against all crowns. Returns (T per ray, absorbed per cell sum)."""
    sc = S.sc
    E, N, U = v
    nr = fx.size
    n_crowns = sc["x"].size

    # 1. candidate pairs: floor ray hits the crown's bounding sphere (conservative shadow circle)
    hz = np.hypot(E, N)
    sx = sc["x"] - S.zc * E / U
    sy = sc["y"] - S.zc * N / U
    rad = S.rs * (1.0 + hz / U)
    d2 = (fx[:, None] - sx[None, :]) ** 2 + (fy[:, None] - sy[None, :]) ** 2
    pr, pc = np.nonzero(d2 <= rad[None, :] ** 2)
    if pr.size == 0:
        return np.ones(nr), np.zeros(S.n_cells)

    # per-pair data
    x = sc["x"][pc]; y = sc["y"][pc]; z0 = sc["z0"][pc]; H = sc["H"][pc]; R = sc["R"][pc]
    ox = fx[pr] - x
    oy = fy[pr] - y
    cone = S.is_cone[pc]

    # ---- ellipsoid chord: normalised coordinates (horizontal / R, vertical / (H/2)) ----
    hv = 0.5 * H
    u = ox / R; w_ = oy / R; s = (0.0 - S.zc[pc]) / hv
    du = E / R; dw = N / R; ds = U / hv
    Ae = du * du + dw * dw + ds * ds
    Be = 2 * (u * du + w_ * dw + s * ds)
    Ce = u * u + w_ * w_ + s * s - 1.0
    e1, e2 = _roots(Ae, Be, Ce)
    e_hit = np.isfinite(e1) & np.isfinite(e2) & (e2 > e1) & ~cone
    # ---- cone chord: slab t range plus the lower nappe of the quadric ----
    m = S.m[pc]
    zt = z0 + H
    Ac = E * E + N * N - m * m * U * U
    Bc = 2 * (ox * E + oy * N + m * m * zt * U)
    Cc = ox * ox + oy * oy - m * m * zt * zt
    c1, c2 = _roots(Ac, Bc, Cc)
    slab_lo = z0 / U
    slab_hi = zt / U

    lo = np.where(cone, slab_lo, e1)
    hi = np.where(cone, slab_hi, e2)
    lo = np.maximum(lo, 0.0)
    valid = np.where(cone, True, e_hit) & (hi > lo)
    lo = np.where(valid, lo, 0.0)
    hi = np.where(valid, hi, 0.0)

    # 2. breakpoints: shell roots (ellipsoid), slice planes, cone quadric roots
    cols = []
    for k in range(2):
        lev = S.shell_levels[k][pc]
        Cl = u * u + w_ * w_ + s * s - lev * lev
        r1, r2 = _roots(Ae, Be, Cl)
        cols += [r1, r2]
    for j in (1, 2, 3):
        zj = np.where(S.nsl[pc] > j, z0 + H * (j / S.nsl[pc]), np.nan)
        cols.append(zj / U)                                  # z = t * U, floor at z = 0
    cols += [np.where(cone, c1, np.nan), np.where(cone, c2, np.nan)]
    B = np.stack(cols, axis=1)                               # (P, 9)
    # the shell and slice columns of the ellipsoid use their own roots; clip to the chord
    B = np.concatenate([lo[:, None], hi[:, None], B], axis=1)
    B = np.where(np.isfinite(B), B, lo[:, None])
    B = np.clip(B, lo[:, None], np.maximum(hi, lo)[:, None])
    B.sort(axis=1)

    a = B[:, :-1]; b = B[:, 1:]
    seg_ok = (b > a) & valid[:, None]
    tm = 0.5 * (a + b)
    px = fx[pr][:, None] + tm * E
    py = fy[pr][:, None] + tm * N
    pz = tm * U
    # cone membership at piece midpoints (ellipsoid pieces are inside by construction)
    cone_in = ((ox[:, None] + tm * E) ** 2 + (oy[:, None] + tm * N) ** 2
               - (m * m)[:, None] * (zt[:, None] - tm * U) ** 2) <= 1e-12
    cone_in &= (pz >= z0[:, None] - 1e-12) & (pz <= zt[:, None] + 1e-12)
    inside = np.where(cone[:, None], cone_in, True)
    keep = seg_ok & inside

    # cell index of each kept piece
    ell_x = (px - x[:, None]) / R[:, None]
    ell_y = (py - y[:, None]) / R[:, None]
    ell_z = (pz - S.zc[pc][:, None]) / hv[:, None]
    rho_n = np.sqrt(ell_x ** 2 + ell_y ** 2 + ell_z ** 2)
    nsh = S.ns[pc][:, None]
    shell = np.zeros_like(rho_n, dtype=np.int64)
    for k in (1, 2):
        lev = S.shell_levels[k - 1][pc][:, None]
        shell += ((rho_n > lev) & np.isfinite(lev)).astype(np.int64)
    shell = np.minimum(shell, nsh - 1)
    nsl = S.nsl[pc][:, None]
    slice_ = np.clip(np.floor((pz - z0[:, None]) / H[:, None] * nsl), 0, nsl - 1).astype(np.int64)
    cell_local = shell * nsl + slice_
    cell_global = S.off[pc][:, None] + cell_local

    kk = np.broadcast_to(sc["k"][pc][:, None], a.shape)
    ray_seg = np.broadcast_to(pr[:, None], a.shape)[keep]
    seg_cell = cell_global[keep]
    seg_k = kk[keep]
    seg_lo = a[keep]
    seg_hi = b[keep]
    if seg_lo.size == 0:
        return np.ones(nr), np.zeros(S.n_cells)

    # The ray runs from the ground toward the sun (t increases toward the sun), so the
    # sweep must start on the sun side. _mix sweeps in increasing argument, so pass -t.
    return _mix(nr, S.n_cells, ray_seg, seg_cell, seg_k, -seg_hi, -seg_lo)


def _mix(nr, n_cells, ray, cell, k, lo, hi):
    """Event-sorted k-share mixing, swept in increasing `lo`/`hi`. Callers pass the sweep
    coordinate (minus the ray parameter t, so the sweep runs sun side first).
    Returns (T per ray, absorbed per cell summed over rays)."""
    S = ray.size
    ev_ray = np.concatenate([ray, ray])
    ev_t = np.concatenate([lo, hi])
    ev_typ = np.concatenate([np.ones(S, np.int64), np.zeros(S, np.int64)])  # ends before starts at ties
    ev_sign = np.concatenate([k, -k])
    ev_seg = np.concatenate([np.arange(S), np.arange(S)])
    order = np.lexsort((ev_typ, ev_t, ev_ray))
    pos = np.empty_like(order)
    pos[order] = np.arange(order.size)
    s_ray = ev_ray[order]
    s_t = ev_t[order]
    s_sign = ev_sign[order]
    E = order.size

    K_after = np.cumsum(s_sign)                         # active extinction after event i
    K_after = np.maximum(K_after, 0.0)
    same = s_ray[1:] == s_ray[:-1]
    L = np.zeros(E)
    L[:-1] = np.where(same, s_t[1:] - s_t[:-1], 0.0)
    KL = K_after * L
    Gex = np.concatenate([[0.0], np.cumsum(KL)])        # Gex[i] = sum_{j<i} K_j L_j

    starts = np.concatenate([[True], ~same])
    first_idx = np.maximum.accumulate(np.where(starts, np.arange(E), 0))
    Tin = np.exp(-(Gex[:E] - Gex[first_idx]))
    absorbed = Tin * (-np.expm1(-KL))
    q = np.where(K_after > 0, absorbed / np.where(K_after > 0, K_after, 1.0), 0.0)
    Qex = np.concatenate([[0.0], np.cumsum(q)])

    # segment j is active for intervals between its start and end positions
    ps = pos[:S]
    pe = pos[S:]
    contrib = k * (Qex[pe] - Qex[ps])
    cells = np.bincount(cell, weights=contrib, minlength=n_cells).astype(np.float64)

    # floor transmittance per ray: exp(-integral of K over the whole ray)
    T = np.ones(nr)
    ends = np.concatenate([~same, [True]])
    idx_end = np.nonzero(ends)[0]
    rays_end = s_ray[idx_end]
    T[rays_end] = np.exp(-(Gex[idx_end] - Gex[first_idx[idx_end]]))
    return T, cells


def trace_direction(S, fx, fy, v, block=800):
    """Trace all floor rays for one direction. Returns floor (nf,) and cells (n_cells,) float64."""
    nf = fx.size
    floor = np.empty(nf)
    cells = np.zeros(S.n_cells)
    for b0 in range(0, nf, block):
        b1 = min(nf, b0 + block)
        T, c = _trace_block(S, fx[b0:b1], fy[b0:b1], v)
        floor[b0:b1] = T
        cells += c
    cells /= nf
    return floor, cells


def closure_error(floor, cells):
    """Per-direction energy closure: sum(cells) + mean(floor) - 1 (must be ~0)."""
    return float(cells.sum() + floor.mean() - 1.0)


def march_floor(sc_dict, fx, fy, v, step=5e-4, tmax=None):
    """Brute-force reference: T = exp(-sum_i k_i * chord_i), chords by marching the ray.
    Used only by selftest; step 0.5 mm gives ~2e-4 absolute transmittance error (error scales with step)."""
    E, N, U = v
    if tmax is None:
        tmax = float(np.max(sc_dict["z0"] + sc_dict["H"])) / U + 1.0
    ts = np.arange(0.0, tmax, step) + 0.5 * step
    px = fx[:, None] + ts[None, :] * E
    py = fy[:, None] + ts[None, :] * N
    pz = ts[None, :] * U
    tot = np.zeros(fx.size)
    for i in range(sc_dict["x"].size):
        R = sc_dict["R"][i]; H = sc_dict["H"][i]; z0 = sc_dict["z0"][i]
        dxh = (px - sc_dict["x"][i]); dyh = (py - sc_dict["y"][i])
        zr = pz - z0
        if sc_dict["kind"][i] == 0:
            zc = 0.5 * H
            inside = (dxh ** 2 + dyh ** 2) / R ** 2 + ((zr - zc) / zc) ** 2 <= 1.0
        else:
            inside = (zr >= 0) & (zr <= H) & ((dxh ** 2 + dyh ** 2) <= (R * (1 - zr / H)) ** 2)
        tot += sc_dict["k"][i] * inside.sum(axis=1) * step
    return np.exp(-tot)


def selftest(verbose=True):
    """Analytic chords and mixing against a ray march on a small mixed scene (cones and ellipsoids,
    overlapping), and per-direction closure. Returns the worst absolute error in transmittance."""
    rng = np.random.default_rng(11)
    n = 6
    kind = np.array([1, 0, 1, 0, 1, 0], np.int64)
    sc = {
        "x": rng.uniform(0, 8, n), "y": rng.uniform(0, 8, n),
        "z0": rng.uniform(0.5, 3.0, n), "H": rng.uniform(3.0, 6.0, n),
        "R": rng.uniform(1.0, 2.5, n), "kind": kind,
        "n_shell": np.where(kind == 1, 1, 3), "n_slice": np.full(n, 4), "k": np.full(n, 0.5),
    }
    fx, fy = np.meshgrid(np.arange(0.25, 8, 0.5), np.arange(0.25, 8, 0.5))
    fx = fx.ravel(); fy = fy.ravel()
    S = Scene(sc)
    worst = 0.0
    V, _ = sky_directions(64)
    V = V[V[:, 2] > 0.3][:6]
    V2, _, _, _ = sun_directions(stride_days=60, step_min=120)
    for v in np.vstack([V, V2[:6]]):
        f, c = trace_direction(S, fx, fy, v)
        g = march_floor(sc, fx, fy, v)
        worst = max(worst, float(np.max(np.abs(f - g))))
        cl = abs(closure_error(f, c))
        if verbose:
            print(f"  dir closure {cl:.1e}, floor vs march max {np.max(np.abs(f - g)):.2e}")
    print(f"selftest worst floor-vs-march error {worst:.2e} (march step 0.5 mm)")
    stacked_crowns_sun_side_first(verbose)
    return worst


def stacked_crowns_sun_side_first(verbose=True, tol=1e-6):
    """Overlap order. Two identical ellipsoids (R 3 m, H 4 m, k 0.5 /m) stacked on one axis:
    lower at z 0-4 m, upper at z 2-6 m. Zenith sun, 60 m block, 0.25 m ray grid (ray origins at
    (i + 0.5) * 0.25 m, as in the Rust tracer). The sun-side sweep gives the upper crown the
    larger share. Expected shares are the C2 values (tools/tuning/approx/report.md, section 2),
    printed to 7 significant figures, so `tol` (1e-6) sits above their rounding (3e-7 relative).
    Returns (lower, upper) absorbed fractions of the beam."""
    sc = {
        "x": np.array([30.0, 30.0]), "y": np.array([30.0, 30.0]),
        "z0": np.array([0.0, 2.0]), "H": np.array([4.0, 4.0]), "R": np.array([3.0, 3.0]),
        "kind": np.zeros(2, np.int64), "n_shell": np.ones(2, np.int64), "n_slice": np.ones(2, np.int64),
        "k": np.full(2, 0.5),
    }
    g = np.arange(0.125, 60.0, 0.25)
    fx, fy = np.meshgrid(g, g)
    fx = fx.ravel(); fy = fy.ravel()
    floor, cells = trace_direction(Scene(sc), fx, fy, np.array([0.0, 0.0, 1.0]))
    lower, upper = float(cells[0]), float(cells[1])
    expected = {"lower": (lower, 1.644345e-3), "upper": (upper, 5.310113e-3)}
    if verbose:
        print(f"stacked crowns: lower {lower:.9e}, upper {upper:.9e}, closure {closure_error(floor, cells):.1e}")
    assert upper > lower, f"upper {upper} must exceed lower {lower}"
    for name, (got, exp) in expected.items():
        assert abs(got - exp) / exp < tol, f"{name} {got:.9e} vs C2 {exp:.6e}"
    assert abs(closure_error(floor, cells)) < 1e-9
    return lower, upper


if __name__ == "__main__":
    import sys
    import os
    import time
    from scenes import SCENES
    cmd = sys.argv[1] if len(sys.argv) > 1 else "bench"
    if cmd == "selftest":
        selftest()
    elif cmd == "build":
        # build <scene> [out_root]: writes out/reference/<scene>/sun_NNN.npz (chunks) and sky.npz
        name = sys.argv[2]
        out_root = sys.argv[3] if len(sys.argv) > 3 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "out", "reference")
        stride = int(os.environ.get("SUN_STRIDE_DAYS", "3"))
        step = int(os.environ.get("SUN_STEP_MIN", "10"))
        chunk = 256
        d = os.path.join(out_root, name)
        os.makedirs(d, exist_ok=True)
        sc_dict = SCENES[name]()
        S = Scene(sc_dict)
        fx, fy = floor_points()
        Vs, ws, doy, hr = sun_directions(stride_days=stride, step_min=step)
        t0 = time.time()
        if not os.path.exists(os.path.join(d, "sky.npz")):
            Vk, wk = sky_directions(512)
            F = np.zeros((Vk.shape[0], fx.size), np.float32)
            C = np.zeros((Vk.shape[0], S.n_cells), np.float32)
            clos = np.zeros(Vk.shape[0])
            for i, v in enumerate(Vk):
                f, c = trace_direction(S, fx, fy, v)
                F[i] = f; C[i] = c; clos[i] = closure_error(f, c)
            np.savez(os.path.join(d, "sky.npz"), V=Vk, w=wk, floor=F, cells=C, closure=clos)
            print(f"{name} sky done in {time.time() - t0:.1f} s, worst closure {np.abs(clos).max():.2e}")
        nch = (Vs.shape[0] + chunk - 1) // chunk
        for ci in range(nch):
            p = os.path.join(d, f"sun_{ci:03d}.npz")
            if os.path.exists(p):
                continue
            a, b = ci * chunk, min(Vs.shape[0], (ci + 1) * chunk)
            F = np.zeros((b - a, fx.size), np.float32)
            C = np.zeros((b - a, S.n_cells), np.float32)
            clos = np.zeros(b - a)
            for j in range(a, b):
                f, c = trace_direction(S, fx, fy, Vs[j])
                F[j - a] = f; C[j - a] = c; clos[j - a] = closure_error(f, c)
            np.savez(p, V=Vs[a:b], w=ws[a:b], doy=doy[a:b], hour=hr[a:b],
                     floor=F, cells=C, closure=clos)
            print(f"{name} sun chunk {ci + 1}/{nch} done, {time.time() - t0:.1f} s", flush=True)
    else:
        name = cmd if cmd in SCENES else "S1"
        sc = Scene(SCENES[name]())
        fx, fy = floor_points()
        V, w, doy, hr = sun_directions(stride_days=21, step_min=60)
        t0 = time.time()
        worst = 0.0
        for v in V[:20]:
            f, c = trace_direction(sc, fx, fy, v)
            worst = max(worst, abs(closure_error(f, c)))
        print(f"{name}: 20 directions in {time.time() - t0:.2f} s, worst closure {worst:.2e}")
