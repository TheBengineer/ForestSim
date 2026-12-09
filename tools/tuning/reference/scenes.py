"""Reference scenes S1-S4 for the per-crown light reference (T13).

Every scene is a dict of numpy arrays, one row per crown:
  x, y      crown axis position on the floor (m)
  z0        crown base height (m)
  H         crown height, base to apex or top (m)
  R         horizontal semi-axis (ellipsoid) or base radius (cone) (m)
  kind      0 = ellipsoid (deciduous), 1 = cone (hemlock)
  n_shell   shells per crown (ellipsoid: 3 equal-volume shells in deciduous scenes; cones: 1)
  n_slice   height slices per crown (4 in every scene)
  k         extinction per metre of chord, per crown (uniform 0.5 as in raycount.py)

Scenes
  S1  160 ellipsoid crowns, the raycount.py generator (default_rng(3)), one cell per crown
  S2  the same crowns as S1 with 3 shells x 4 slices per crown
  S3  dense year-10 stand, about 2000 small ellipsoid crowns, 3 x 4 cells (default_rng(10))
  S4  hemlock-mixed stand: 60% cones (1 x 4 cells) and 40% ellipsoids (3 x 4 cells), default_rng(4)

The plot is 60 m x 60 m in all scenes, with the floor sampled at 1 m cell centres.
"""
import numpy as np

PLOT = 60.0
K_EXT = 0.5          # extinction per metre of chord (illustrative, matches raycount.py)


def _ellipsoid_stand(rng, n, r_median, r_sigma, base_lo, base_hi, plot=PLOT):
    x = rng.uniform(0, plot, n)
    y = rng.uniform(0, plot, n)
    r = np.exp(rng.normal(np.log(r_median), r_sigma, n))
    base = rng.uniform(base_lo, base_hi, n)
    return x, y, base, r


def _raycount_order_stand(seed=3, n=160):
    """Same draw order as tools/tuning/experiments/raycount.py (cx, cy, r, base)."""
    rng = np.random.default_rng(seed)
    cx = rng.uniform(0, PLOT, n)
    cy = rng.uniform(0, PLOT, n)
    r = np.exp(rng.normal(np.log(2.5), 0.35, n))
    base = rng.uniform(2.0, 6.0, n)
    return cx, cy, base, r


def _pack(x, y, z0, H, R, kind, n_shell, n_slice):
    n = x.size
    return {
        "x": np.asarray(x, float), "y": np.asarray(y, float),
        "z0": np.asarray(z0, float), "H": np.asarray(H, float), "R": np.asarray(R, float),
        "kind": np.asarray(kind, np.int64),
        "n_shell": np.asarray(n_shell, np.int64), "n_slice": np.asarray(n_slice, np.int64),
        "k": np.full(n, K_EXT),
    }


def scene_S1():
    x, y, base, r = _raycount_order_stand()
    n = x.size
    # raycount ellipsoid: vertical semi-axis 1.5 r, so H = 3 r; one cell per crown
    return _pack(x, y, base, 3.0 * r, r, np.zeros(n), np.ones(n), np.ones(n))


def scene_S2():
    sc = scene_S1()
    n = sc["x"].size
    sc["n_shell"] = np.full(n, 3, np.int64)
    sc["n_slice"] = np.full(n, 4, np.int64)
    return sc


def scene_S3(seed=10, n=2000):
    rng = np.random.default_rng(seed)
    x, y, base, r = _ellipsoid_stand(rng, n, r_median=0.8, r_sigma=0.25, base_lo=0.3, base_hi=1.5)
    return _pack(x, y, base, 3.0 * r, r, np.zeros(n), np.full(n, 3), np.full(n, 4))


def scene_S4(seed=4, n=160, cone_frac=0.6):
    rng = np.random.default_rng(seed)
    x = rng.uniform(0, PLOT, n)
    y = rng.uniform(0, PLOT, n)
    is_cone = rng.uniform(size=n) < cone_frac
    r_e = np.exp(rng.normal(np.log(2.5), 0.35, n))
    base = rng.uniform(2.0, 6.0, n)
    R_c = np.exp(rng.normal(np.log(2.0), 0.3, n))
    z0_c = rng.uniform(1.0, 4.0, n)
    H_c = 3.5 * R_c
    R = np.where(is_cone, R_c, r_e)
    z0 = np.where(is_cone, z0_c, base)
    H = np.where(is_cone, H_c, 3.0 * r_e)
    kind = is_cone.astype(np.int64)
    n_shell = np.where(is_cone, 1, 3)
    n_slice = np.full(n, 4)
    return _pack(x, y, z0, H, R, kind, n_shell, n_slice)


SCENES = {"S1": scene_S1, "S2": scene_S2, "S3": scene_S3, "S4": scene_S4}


def cell_layout(sc):
    """Global cell index offsets. Returns (offset per crown, total cells)."""
    ncell = sc["n_shell"] * sc["n_slice"]
    offset = np.concatenate([[0], np.cumsum(ncell)[:-1]])
    return offset.astype(np.int64), int(ncell.sum())


def floor_points(plot=PLOT, cell=1.0):
    """Floor cell centres, ordered as in raycount.py (row-major over y, then x)."""
    gx, gy = np.meshgrid(np.arange(cell / 2, plot, cell), np.arange(cell / 2, plot, cell))
    return gx.ravel(), gy.ravel()


if __name__ == "__main__":
    for name, fn in SCENES.items():
        sc = fn()
        off, nc = cell_layout(sc)
        print(f"{name}: crowns {sc['x'].size}, cells {nc}, cones {int(sc['kind'].sum())}, "
              f"mean H {sc['H'].mean():.2f} m, mean R {sc['R'].mean():.2f} m")
