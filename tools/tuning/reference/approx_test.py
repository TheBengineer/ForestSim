"""Approximation test harness (T17): blocker-7 metrics against the per-crown reference (T13).

Blocker 7 (SPEC_BETA §12 item 7), thresholds as written there:
  per-crown median |relative error| <= 2%
  per-crown 95th percentile |relative error| <= 10%
  NPP-sign proxy wrong for <= 1% of trees (<= 2% of suppressed trees)
  10-year bias <= 1%
  stand total within 1%
  sparse-cell relative RMSE <= 5%   (sparse = reference transmission 0.05-0.5)

NPP-sign proxy: a fixed light-response curve and compensation point, until T20 exists. Placeholder
values, marked [ph]: A(x) = Amax (1 - exp(-alpha x / Amax)) with x = I / (sum of sun weights),
Amax = 1, alpha = 20, respiration R = 0.02, so the compensation light is about x = 0.001.
Suppressed trees are the crowns whose reference light is below the 25th percentile.

Error by crown radius: median |relative error| in four quantile bins of crown radius.

Usage (run from tools/tuning/reference):
  python3 approx_test.py selftest [scene]         reference against itself (zero error) and a 10% biased model (flagged)
  python3 approx_test.py raycount [matrices.npz]  S1 floor and sky against the raycount.py matrices
  python3 approx_test.py evaluate SCENE approx.npz  metrics for a candidate model saved as npz with keys
                                                   crown (n_crowns,) season light, floor (n_floor,) transmittance
"""
import glob
import importlib.util
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))
from scenes import SCENES, floor_points, cell_layout  # noqa: E402
from trace import Scene, sky_directions, sun_directions, trace_direction  # noqa: E402
import registry  # noqa: E402  (tools/tuning/registry.py)


def registry_value(name):
    """Numeric value of a registry row. The registry is the only place these constants live."""
    rows = {r["name"]: r for r in registry.load_registry(registry.DEFAULT_REGISTRY)}
    return rows[name]["value_num"]


# Production direction floors (registry rows; the Rust side mirrors them in light::directions).
SUN_MIN_ALT_DEG = registry_value("sun_min_alt_deg")
SKY_MIN_Z = registry_value("sky_min_z")

RAYCOUNT_MATRICES = "/home/ben/projects/ForestSim/tools/tuning/out/raycount/matrices.npz"
RAYCOUNT_SCRIPT = os.path.join(HERE, "..", "experiments", "raycount.py")
OUT_ROOT = os.path.join(HERE, "..", "out", "reference")

ALPHA = 20.0      # [ph] light-response slope
AMAX = 1.0        # [ph]
RESP = 0.02       # [ph] respiration, sets the compensation point
DIFFUSE = 0.3     # [ph] diffuse share, searched in tuning (0.1-0.5)
THRESH = dict(median=0.02, p95=0.10, npp_wrong=0.01, npp_wrong_suppressed=0.02,
              bias=0.01, stand=0.01, sparse_rmse=0.05)


def load_reference(scene, root=OUT_ROOT):
    """Returns dict with per-direction arrays, sun and sky, from out/reference/<scene>."""
    d = os.path.join(root, scene)
    chunks = sorted(glob.glob(os.path.join(d, "sun_*.npz")))
    if not chunks:
        raise FileNotFoundError(f"no sun chunks in {d}; run: python3 trace.py build {scene}")
    parts = [np.load(c) for c in chunks]
    sun = {k: np.concatenate([p[k] for p in parts]) for k in ("w", "floor", "cells")}
    sk = np.load(os.path.join(d, "sky.npz"))
    sky = {"w": sk["w"], "floor": sk["floor"], "cells": sk["cells"]}
    return sun, sky


def season_fields(sun, sky, diffuse=DIFFUSE, n_crowns=None, crown_of_cell=None):
    """Season-average per-cell absorbed light, per crown, and floor transmittance.
    Sun is weighted by sin(alt) dt; the sky is normalised to a unit total. The diffuse share mixes them."""
    ws = sun["w"].astype(np.float64)
    wk = sky["w"].astype(np.float64)
    cell_sun = (ws[:, None] * sun["cells"]).sum(0) / ws.sum()
    cell_sky = (wk[:, None] * sky["cells"]).sum(0) / wk.sum()
    cells = (1 - diffuse) * cell_sun + diffuse * cell_sky
    floor_sun = (ws[:, None] * sun["floor"]).sum(0) / ws.sum()
    floor_sky = (wk[:, None] * sky["floor"]).sum(0) / wk.sum()
    floor = (1 - diffuse) * floor_sun + diffuse * floor_sky
    crown = np.bincount(crown_of_cell, weights=cells, minlength=n_crowns)
    return crown, floor, float(ws.sum())


def blocker7(ref_crown, est_crown, ref_floor, est_floor, radius, sun_wsum,
             ref_years=None, est_years=None):
    """Blocker-7 metrics. ref_crown and est_crown: season light per crown (n,).
    ref_floor and est_floor: season floor transmittance (m,). radius: crown radius per crown (n,).
    ref_years and est_years: optional (years, n) arrays for the bias; default is a single year."""
    ref = np.asarray(ref_crown, float)
    est = np.asarray(est_crown, float)
    ok = ref > 0
    rel = np.abs(est[ok] - ref[ok]) / ref[ok]
    med = float(np.median(rel))
    p95 = float(np.percentile(rel, 95))

    def npp(I):
        x = I / sun_wsum
        return AMAX * (1 - np.exp(-ALPHA * x / AMAX)) - RESP
    sign_wrong = np.sign(npp(est)) != np.sign(npp(ref))
    suppressed = ref <= np.percentile(ref, 25)
    npp_wrong = float(np.mean(sign_wrong))
    npp_wrong_sup = float(np.mean(sign_wrong[suppressed])) if suppressed.any() else 0.0

    if ref_years is None:
        ref_years = ref[None, :]
        est_years = est[None, :]
    stand_by_year = (np.asarray(est_years, float).sum(1) - np.asarray(ref_years, float).sum(1)) \
        / np.asarray(ref_years, float).sum(1)
    bias = float(np.mean(stand_by_year))
    stand = float(abs(est.sum() - ref.sum()) / ref.sum())

    sparse = (ref_floor >= 0.05) & (ref_floor <= 0.5)
    if sparse.any():
        rmse = np.sqrt(np.mean((est_floor[sparse] - ref_floor[sparse]) ** 2))
        sparse_rmse = float(rmse / np.mean(ref_floor[sparse]))
    else:
        sparse_rmse = float("nan")

    edges = np.quantile(radius, [0, .25, .5, .75, 1.0])
    bins = []
    for lo, hi in zip(edges[:-1], edges[1:]):
        m = ok & (radius >= lo) & (radius <= hi)
        if m.any():
            e = np.abs(est[m] - ref[m]) / ref[m]
            bins.append({"r_lo": float(lo), "r_hi": float(hi), "n": int(m.sum()),
                         "median_rel": float(np.median(e))})

    res = dict(median=med, p95=p95, npp_wrong=npp_wrong, npp_wrong_suppressed=npp_wrong_sup,
               bias=bias, stand=stand, sparse_rmse=sparse_rmse, error_by_radius=bins)
    res["pass"] = bool(med <= THRESH["median"] and p95 <= THRESH["p95"]
                       and npp_wrong <= THRESH["npp_wrong"]
                       and npp_wrong_sup <= THRESH["npp_wrong_suppressed"]
                       and abs(bias) <= THRESH["bias"] and stand <= THRESH["stand"]
                       and (np.isnan(sparse_rmse) or sparse_rmse <= THRESH["sparse_rmse"]))
    return res


def scene_geometry(scene):
    sc = SCENES[scene]()
    off, nc = cell_layout(sc)
    n = sc["x"].size
    crown_of_cell = np.repeat(np.arange(n), sc["n_shell"] * sc["n_slice"])
    return sc, crown_of_cell, n


def selftest(scene="S1", diffuse=DIFFUSE):
    sun, sky = load_reference(scene)
    sc, coc, n = scene_geometry(scene)
    crown, floor, wsum = season_fields(sun, sky, diffuse, n, coc)
    rad = sc["R"]
    zero = blocker7(crown, crown, floor, floor, rad, wsum)
    biased = blocker7(crown, 1.10 * crown, floor, floor * 1.0, rad, wsum)
    print(f"{scene} self-test (reference against itself):")
    print("  median %.2e  p95 %.2e  npp_wrong %.2e  bias %.2e  stand %.2e  sparse_rmse %.2e  pass %s"
          % (zero["median"], zero["p95"], zero["npp_wrong"], zero["bias"], zero["stand"],
             zero["sparse_rmse"], zero["pass"]))
    print("  biased +10% in crown light: median %.3f  p95 %.3f  bias %.3f  pass %s (must be False)"
          % (biased["median"], biased["p95"], biased["bias"], biased["pass"]))
    if zero["median"] != 0 or zero["p95"] != 0 or zero["stand"] != 0 or zero["bias"] != 0:
        raise SystemExit("self-test FAILED: nonzero error against itself")
    if biased["pass"]:
        raise SystemExit("self-test FAILED: biased model was not flagged")
    print("  self-test ok")
    return zero, biased


def _raycount_trans64(rc, fx, fy, v):
    """raycount.py's trans() formula evaluated in float64 (the stored matrices use float32)."""
    dx, dy, dz = v
    ox = fx[None, :] - rc.cx[:, None]
    oy = fy[None, :] - rc.cy[:, None]
    oz = -rc.zc[:, None] * np.ones((1, fx.size))
    ah2 = (rc.r * rc.r)[:, None]
    av2 = (rc.av * rc.av)[:, None]
    qa = (dx * dx + dy * dy) / ah2 + dz * dz / av2
    qb = 2 * ((ox * dx + oy * dy) / ah2 + oz * dz / av2)
    qc = (ox * ox + oy * oy) / ah2 + oz * oz / av2 - 1.0
    disc = qb * qb - 4 * qa * qc
    hit = disc > 0
    s = np.sqrt(np.where(hit, disc, 0.0))
    t1 = np.maximum((-qb - s) / (2 * qa), 0.0)
    t2 = np.maximum((-qb + s) / (2 * qa), 0.0)
    return np.exp(-rc.K * np.where(hit, t2 - t1, 0.0).sum(axis=0))


def check_raycount(matrices=RAYCOUNT_MATRICES):
    """S1 floor from the tracer against raycount.py's own directions.
    (a) against the stored matrices.npz (float32): reported only, the gap is float32 cancellation;
    (b) against raycount's trans() formula evaluated in float64: acceptance 1e-6.
    Energy closure per direction: acceptance 1e-6."""
    spec = importlib.util.spec_from_file_location("raycount", RAYCOUNT_SCRIPT)
    rc = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(rc)
    d = np.load(matrices)
    TS, TV = d["TS"], d["TV"]
    S_rc, _ = rc.sun_dirs()
    V_rc, _ = rc.sky_dirs(512)
    assert TS.shape[0] == S_rc.shape[0] and TV.shape[0] == V_rc.shape[0]
    sc = Scene(SCENES["S1"]())
    fx, fy = floor_points()
    assert np.allclose(fx, rc.FX) and np.allclose(fy, rc.FY), "floor grid differs from raycount"
    dirs = [("sun", S_rc, TS), ("sky", V_rc, TV)]
    res = {}
    clos = 0.0
    for name, V, stored in dirs:
        e_stored, e_f64 = [], []
        for i in range(V.shape[0]):
            f, c = trace_direction(sc, fx, fy, V[i])
            clos = max(clos, abs(float(c.sum() + f.mean() - 1.0)))
            e_stored.append(float(np.max(np.abs(f - stored[i]))))
            e_f64.append(float(np.max(np.abs(f - _raycount_trans64(rc, fx, fy, V[i])))))
        res[name] = (max(e_stored), max(e_f64), float(np.median(e_stored)))
        print(f"{name}: {V.shape[0]} dirs  vs stored float32 matrix: max {res[name][0]:.2e} "
              f"(median {res[name][2]:.2e})  vs float64 raycount formula: max {res[name][1]:.2e}")
    print(f"energy closure worst {clos:.2e}")
    ok = max(res["sun"][1], res["sky"][1]) <= 1e-6 and clos <= 1e-6
    print("acceptance (float64 formula, closure):", "PASS" if ok else "FAIL")
    return ok


def evaluate(scene, approx_path, diffuse=DIFFUSE):
    sun, sky = load_reference(scene)
    sc, coc, n = scene_geometry(scene)
    rc_crown, rc_floor, wsum = season_fields(sun, sky, diffuse, n, coc)
    a = np.load(approx_path)
    res = blocker7(rc_crown, a["crown"], rc_floor, a["floor"], sc["R"], wsum)
    for k, v in res.items():
        if k != "error_by_radius":
            print(f"{k}: {v}")
    for b in res["error_by_radius"]:
        print(f"radius {b['r_lo']:.2f}-{b['r_hi']:.2f} m  n={b['n']}  median {b['median_rel']:.3f}")
    return res


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else "selftest"
    if cmd == "selftest":
        selftest(sys.argv[2] if len(sys.argv) > 2 else "S1")
    elif cmd == "raycount":
        check_raycount(sys.argv[2] if len(sys.argv) > 2 else RAYCOUNT_MATRICES)
    elif cmd == "evaluate":
        evaluate(sys.argv[2], sys.argv[3])
    else:
        raise SystemExit(__doc__)
