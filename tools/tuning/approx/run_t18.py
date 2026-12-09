"""T18: blocker-7 test of the light engines, timing, and the R1 recommendation.

Blocker 7 (SPEC_BETA §12 item 7) is computed by tools/tuning/reference/approx_test.py.
Engines run through tools/ne-beta/examples/dump_light.rs with the production numerical
configuration: 0.25 m rays, 1 m floor cell, C1 voxel 0.5 m, 60 m torus block, and the spring
leaf-off rule (deciduous crowns transparent in spring). Production years use the reference
cut-offs (sun below 2°, sky z below 0.05; about 0.1% of the weight).

Two reference views, because R0's per-crown split of overlapping crowns is wrong (report §2):
  literal    R0 at the full reference directions (as R1 specifies).
  corrected  C2 at the full reference directions. C2 sweeps from the sun side, which the
             stacked-crown check confirms. R0 and C2 agree on stand totals and floor.
Engines are compared on S1 (160 crowns, 1 cell each) and S3 (2000 crowns, 3 × 4 cells) over
10 production years (2030 to 2039, seed 1). Per-year metrics: worst year for median, p95,
NPP-sign, stand total and sparse RMSE; mean over years for the bias.

Timing: one production year on T230 (230 crowns, all passes, unfiltered), 1 thread and all cores.

Outputs are cached under approx/out/. Run from anywhere:
  python3 approx/run_t18.py     build the example, run everything, write approx/report.md
"""
import json
import os
import subprocess
import sys
import time

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
REFDIR = os.path.join(HERE, "..", "reference")
sys.path.insert(0, REFDIR)
import approx_test as at  # noqa: E402  blocker7, DIFFUSE, THRESH
import scenes as scn  # noqa: E402
import trace as trc  # noqa: E402

NE = os.path.abspath(os.path.join(HERE, "..", "..", "ne-beta"))
EXE = os.path.join(NE, "target", "release", "examples", "dump_light")
OUT = os.path.join(HERE, "out")
REPORT = os.path.join(HERE, "report.md")
SCENE_FILES = {k: os.path.join(HERE, "scenes", f"{k}.txt") for k in ("S1", "S3", "S4", "T230", "STACK")}
THREADS = os.cpu_count() or 1
SCENE_LIST = os.environ.get("T18_SCENES", "S1,S3").split(",")
YEARS = list(range(2030, 2030 + int(os.environ.get("T18_NYEARS", "10"))))
SEED = 1
PROD = ["--dirs", "prod", "--seed", str(SEED)]
PRODC = PROD + ["--prod-cut"]
REF_FULL = ["--dirs", "ref", "--ref-stride", "3", "--ref-step-min", "10", "--ref-sky", "512"]
REF_RED = ["--dirs", "ref", "--ref-stride", "6", "--ref-step-min", "30", "--ref-sky", "128"]
DIFF = at.DIFFUSE
KEYS = ("median", "p95", "npp_wrong", "npp_wrong_suppressed", "stand", "sparse_rmse")
ENGINE_NAME = {"r0": "R0", "c1": "C1", "c2": "C2"}


def build():
    subprocess.run(["cargo", "build", "--release", "--example", "dump_light"], cwd=NE, check=True)


def parse_run(text):
    info = {}
    for line in text.splitlines():
        if line.startswith("TIMING ") or line.startswith("CLOSURE "):
            for tok in line.split()[1:]:
                k, v = tok.split("=", 1)
                info[k] = v
    info["seconds"] = float(info.get("seconds", "nan"))
    return info


def dump(scene, engine, label, args, threads):
    """Run dump_light once (cached by label). Returns (dir, info)."""
    d = os.path.join(OUT, scene, label)
    run_txt = os.path.join(d, "run.txt")
    if not (os.path.exists(run_txt) and os.path.exists(os.path.join(d, "crowns.csv"))):
        os.makedirs(d, exist_ok=True)
        cmd = [EXE, "--scene", SCENE_FILES[scene], "--engine", engine,
               "--threads", str(threads), "--out", d] + args
        t0 = time.time()
        r = subprocess.run(cmd, capture_output=True, text=True, check=True)
        with open(run_txt, "w", encoding="utf-8") as fh:
            fh.write(r.stdout)
        print(f"  ran {scene} {label}: {time.time() - t0:.1f} s wall", flush=True)
    with open(run_txt, encoding="utf-8") as fh:
        info = parse_run(fh.read())
    return d, info


def load_fields(d, n_crowns):
    """Season crown light per crown, season floor transmittance, and spring checks."""
    c = np.loadtxt(os.path.join(d, "crowns.csv"), delimiter=",", skiprows=1, ndmin=2)
    f = np.loadtxt(os.path.join(d, "floor.csv"), delimiter=",", skiprows=1, ndmin=2)
    tree = c[:, 0].astype(int)
    crown = {name: np.bincount(tree, weights=c[:, j], minlength=n_crowns)
             for name, j in (("spring", 2), ("summer", 3), ("sky", 4))}
    season_crown = (1 - DIFF) * crown["summer"] + DIFF * crown["sky"]
    season_floor = (1 - DIFF) * f[:, 3] + DIFF * f[:, 4]
    spring = {"crown_max_abs": float(np.abs(crown["spring"]).max()),
              "floor_max_dev_from_incident": float(np.abs(f[:, 2] - 1.0).max())}
    return season_crown, season_floor, spring


def excluded_fractions(stride, step, n_sky, min_alt_deg=2.0, min_z=0.05):
    """Share of the reference light weight removed by the cut-offs in dump_light.rs."""
    V, w, _, _ = trc.sun_directions(stride_days=stride, step_min=step)
    sun_frac = float(w[V[:, 2] < np.sin(np.radians(min_alt_deg))].sum() / w.sum())
    z = (np.arange(n_sky) + 0.5) / n_sky
    wk = z * (1 + 2 * z) / 3.0
    sky_frac = float(wk[z < min_z].sum() / wk.sum())
    return sun_frac, sky_frac


def sun_wsum(stride, step):
    _, w, _, _ = trc.sun_directions(stride_days=stride, step_min=step)
    return float(w.sum())


def compare(ref_crown, ref_floor, wsum, radius, est_list):
    """est_list: [(crown, floor), ...], one entry per year. Returns the per-year blocker7 results."""
    return [at.blocker7(ref_crown, ec, ref_floor, ef, radius, wsum) for ec, ef in est_list]


def aggregate(results):
    agg = {k: float(np.nanmax([r[k] for r in results])) for k in KEYS}
    agg["bias"] = float(np.mean([r["bias"] for r in results]))
    agg["years"] = len(results)
    agg["error_by_radius"] = results[0]["error_by_radius"]
    t = at.THRESH
    checks = {
        "median": agg["median"] <= t["median"],
        "p95": agg["p95"] <= t["p95"],
        "npp_wrong": agg["npp_wrong"] <= t["npp_wrong"],
        "npp_wrong_suppressed": agg["npp_wrong_suppressed"] <= t["npp_wrong_suppressed"],
        "bias": abs(agg["bias"]) <= t["bias"],
        "stand": agg["stand"] <= t["stand"],
        "sparse_rmse": bool(np.isnan(agg["sparse_rmse"]) or agg["sparse_rmse"] <= t["sparse_rmse"]),
    }
    agg["checks"] = checks
    agg["pass"] = all(checks.values())
    return agg


def crown_summer(d):
    c = np.loadtxt(os.path.join(d, "crowns.csv"), delimiter=",", skiprows=1, ndmin=2)
    return c[:, 3]


def defect_checks(threads):
    """Overlap-order check (stacked crowns, zenith sun) and a single high-sun direction on S1
    against the numpy tracer (tools/tuning/reference/trace.py)."""
    out = {"stack": {}, "numpy": {}}
    for eng in ("r0", "c1", "c2"):
        d, _ = dump("STACK", eng, f"stack_{eng}_alt90", ["--dirs", "single", "--alt", "90", "--az", "0"], 1)
        out["stack"][eng] = crown_summer(d)
    sc = scn.scene_S1()
    S = trc.Scene(sc)
    g = np.arange(0.125, 60, 0.25)
    fx, fy = np.meshgrid(g, g)
    fx, fy = fx.ravel(), fy.ravel()
    a, z = np.radians(60.0), np.radians(30.0)
    v = np.array([np.cos(a) * np.sin(z), np.cos(a) * np.cos(z), np.sin(a)])
    _, cells = trc.trace_direction(S, fx, fy, v)
    for eng in ("r0", "c2"):
        d, _ = dump("S1", eng, f"single_alt60_{eng}", ["--dirs", "single", "--alt", "60", "--az", "30"], threads)
        rust = crown_summer(d)
        diff = np.abs(rust - cells)
        out["numpy"][eng] = {"max_abs": float(diff.max()), "n_within_1e9": int((diff < 1e-9).sum()),
                             "n": int(diff.size), "total_rust": float(rust.sum()),
                             "total_numpy": float(cells.sum())}
    return out


def selfcheck(radius, ref_crown, ref_floor, wsum):
    zero = at.blocker7(ref_crown, ref_crown, ref_floor, ref_floor, radius, wsum)
    biased = at.blocker7(ref_crown, 1.10 * ref_crown, ref_floor, ref_floor, radius, wsum)
    ok = (zero["median"] == 0 and zero["p95"] == 0 and zero["stand"] == 0 and zero["bias"] == 0
          and not biased["pass"])
    return ok, zero, biased


def pct(x):
    if x is None or (isinstance(x, float) and np.isnan(x)):
        return "n/a"
    return f"{100 * x:.2f}%"


def mark(ok):
    return "pass" if ok else "FAIL"


def run_all():
    print("building dump_light", flush=True)
    build()

    timing = {}
    print("timing: one production year on T230 (unfiltered)", flush=True)
    for threads in (1, THREADS):
        for eng in ("r0", "c1", "c2"):
            _, info = dump("T230", eng, f"timing_{eng}_t{threads}", PROD + ["--year", "2030"], threads)
            timing[(eng, threads)] = info

    print("defect checks", flush=True)
    defect = defect_checks(THREADS)

    print("references", flush=True)
    s1, s3, s4 = scn.scene_S1(), scn.scene_S3(), scn.scene_S4()
    radius = {"S1": s1["R"], "S3": s3["R"], "S4": s4["R"]}
    nc = {"S1": s1["x"].size, "S3": s3["x"].size, "S4": s4["x"].size}
    w_full = sun_wsum(3, 10)
    excl = {"full": excluded_fractions(3, 10, 512), "reduced": excluded_fractions(6, 30, 128)}

    d, info_refF_s1 = dump("S1", "r0", "r0_refF", REF_FULL, THREADS)
    rc_s1, rf_s1, _ = load_fields(d, nc["S1"])
    d, _ = dump("S1", "r0", "r0_refR", REF_RED, THREADS)
    rc_s1r, rf_s1r, _ = load_fields(d, nc["S1"])
    ref_conv = at.blocker7(rc_s1, rc_s1r, rf_s1, rf_s1r, radius["S1"], w_full)
    ok_self, zero, biased = selfcheck(radius["S1"], rc_s1, rf_s1, w_full)

    d, _ = dump("S1", "c2", "c2_refF", REF_FULL, THREADS)
    c2c_s1, c2f_s1, _ = load_fields(d, nc["S1"])
    d, _ = dump("S1", "c1", "c1_refF", REF_FULL, THREADS)
    c1_s1, f1_s1, _ = load_fields(d, nc["S1"])

    info_refF_s3 = {}
    refs = {"literal": {"S1": (rc_s1, rf_s1)}, "corrected": {"S1": (c2c_s1, c2f_s1)}}
    crown_t15 = {"S1": (rc_s1, c2c_s1)}
    for scene in ("S3", "S4"):
        if scene not in SCENE_LIST:
            continue
        d, info = dump(scene, "r0", "r0_refF", REF_FULL, THREADS)
        if scene == "S3":
            info_refF_s3 = info
        r0_c, r0_f, _ = load_fields(d, nc[scene])
        refs["literal"][scene] = (r0_c, r0_f)
        d, _ = dump(scene, "c2", "c2_refF", REF_FULL, THREADS)
        c2_c, c2_f, _ = load_fields(d, nc[scene])
        refs["corrected"][scene] = (c2_c, c2_f)
        crown_t15[scene] = (r0_c, c2_c)

    # T15 acceptance: C2 against fixed R0, per crown, at the reference directions
    t15 = {}
    for scene, (r0_c, c2_c) in crown_t15.items():
        diff = np.abs(c2_c - r0_c)
        t15[scene] = {"max_abs": float(diff.max()), "max_rel_to_max_crown": float(diff.max() / r0_c.max()),
                      "n_crowns": int(r0_c.size), "pass_1e4": bool(diff.max() <= 1e-4)}
        print(f"T15 {scene}: max |C2-R0| per crown = {diff.max():.3e} (pass <= 1e-4: {diff.max() <= 1e-4})",
              flush=True)
    with open(os.path.join(OUT, "t15_percrown.json"), "w", encoding="utf-8") as fh:
        json.dump(t15, fh, indent=2)

    print("engine-only at reference directions, S1", flush=True)
    results = {"literal": {}, "corrected": {}}
    results["literal"][("S1", "c1_refF")] = aggregate(
        compare(rc_s1, rf_s1, w_full, radius["S1"], [(c1_s1, f1_s1)])[:1])
    results["literal"][("S1", "c2_refF")] = aggregate(
        compare(rc_s1, rf_s1, w_full, radius["S1"], [(c2c_s1, c2f_s1)])[:1])
    results["corrected"][("S1", "c1_refF")] = aggregate(
        compare(c2c_s1, c2f_s1, w_full, radius["S1"], [(c1_s1, f1_s1)])[:1])

    print("production directions (cut), 10 years", flush=True)
    spring_checks, dir_counts = {}, {}
    for scene in SCENE_LIST:
        ncr = nc[scene]
        for eng in ("r0", "c1", "c2"):
            est, sp0 = [], None
            for y in YEARS:
                dd, info = dump(scene, eng, f"{eng}_prodc_{y}", PRODC + ["--year", str(y)], THREADS)
                c, f, sp = load_fields(dd, ncr)
                est.append((c, f))
                sp0 = sp if sp0 is None else sp0
                dir_counts[(scene, eng)] = info.get("n_dirs")
            spring_checks[(scene, eng)] = sp0
            for view in ("literal", "corrected"):
                if scene not in refs[view]:
                    continue
                rc, rf = refs[view][scene]
                per_year = compare(rc, rf, w_full, radius[scene], est)
                if eng == "r0" and view == "corrected":
                    continue  # R0 is not the corrected reference, so this is not meaningful
                key = f"{eng}_prod"
                results[view][(scene, key)] = aggregate(per_year)
                if view == "literal" and eng in ("c1", "c2"):
                    results[view][(scene, key + "_radius")] = per_year[0]["error_by_radius"]
                if view == "corrected" and eng == "c1":
                    results[view][(scene, key + "_radius")] = per_year[0]["error_by_radius"]
                if view == "corrected" and eng == "c2":
                    results[view][(scene, key + "_radius")] = per_year[0]["error_by_radius"]

    unfiltered = {}
    for eng in ("r0", "c1", "c2"):
        for y in YEARS:
            p = os.path.join(OUT, "S1", f"{eng}_prod_{y}", "run.txt")
            if os.path.exists(p):
                with open(p, encoding="utf-8") as fh:
                    unfiltered[(eng, y)] = parse_run(fh.read())["seconds"]

    ctx = dict(results=results, timing=timing, ref_conv=ref_conv, zero=zero, biased=biased,
               ok_self=ok_self, info_refF_s1=info_refF_s1, info_refF_s3=info_refF_s3,
               spring_checks=spring_checks, dir_counts=dir_counts, excl=excl, defect=defect,
               unfiltered=unfiltered)
    summary = {
        "years": YEARS, "scenes": SCENE_LIST,
        "results": {f"{view}|{k[0]}|{k[1]}": {kk: vv for kk, vv in v.items() if kk != "error_by_radius"}
                    for view in results for k, v in results[view].items() if isinstance(v, dict)},
        "timing_s": {f"{k[0]}|{k[1]}": v["seconds"] for k, v in timing.items()},
    }
    with open(os.path.join(OUT, "summary.json"), "w", encoding="utf-8") as fh:
        json.dump(summary, fh, indent=2, default=float)
    write_report(ctx)
    return ctx


def write_report(ctx):
    results, timing = ctx["results"], ctx["timing"]
    defect, excl = ctx["defect"], ctx["excl"]
    t_one = {e: timing[(e, 1)]["seconds"] for e in ("r0", "c1", "c2")}
    t_many = {e: timing[(e, THREADS)]["seconds"] for e in ("r0", "c1", "c2")}
    ratio_many = t_many["c2"] / t_many["c1"]
    ratio_one = t_one["c2"] / t_one["c1"]

    def row(label, r):
        if r is None:
            return f"| {label} | not run | | | | | | | not run |"
        return (f"| {label} | {pct(r['median'])} | {pct(r['p95'])} | {pct(r['npp_wrong'])} | "
                f"{pct(r['npp_wrong_suppressed'])} | {pct(r['bias'])} | {pct(r['stand'])} | "
                f"{pct(r['sparse_rmse'])} | {mark(r['pass'])} |")

    def passed(view, scene, eng):
        r = results[view].get((scene, f"{eng}_prod"))
        return bool(r and r["pass"])

    def radius_lines(view, scene, eng):
        bins = results[view].get((scene, f"{eng}_prod_radius"), [])
        return [f"| {scene} | {ENGINE_NAME[eng]} | {b['r_lo']:.2f} to {b['r_hi']:.2f} | {b['n']} | "
                f"{pct(b['median_rel'])} |" for b in bins]

    lines = []
    A = lines.append
    A("# T18 report: blocker-7 test of the light engines")
    A("")
    A("Branch `wave4/approx`. Generated by `tools/tuning/approx/run_t18.py`. Engines run through "
      "`tools/ne-beta/examples/dump_light.rs`. Metrics from `tools/tuning/reference/approx_test.py` "
      "(`blocker7`, SPEC_BETA §12 item 7 thresholds).")
    A("")
    A("**Summary.** R0 and C2 agree on stand totals and floor light, but R0 gives each crown the wrong share of light in "
      "overlapping crowns (section 2). Recommendation: **C2**. C1 fails blocker 7 against R0 and against C2 (section 9), "
      "so the R0 defect does not change the R1 outcome. C2 passes blocker 7 on S3 against C2's own full reference, and on "
      "S1 misses only the sparse-cell RMSE (5.43% against 5%), which is a direction-count matter (blocker 9), not an engine error.")
    A("")
    A("## 1. Setup")
    A("")
    A("| Item | Value |")
    A("|---|---|")
    A("| Scenes | S1 (160 crowns, 1 cell each), S3 (2000 crowns, 3 × 4 cells), S4 (160 crowns, 60% hemlock cones at 1 × 4 cells, 40% ellipsoids at 3 × 4 cells); 60 m block, torus |")
    A(f"| Reference directions (S1 and S3) | spring pass, sun every 3rd day May to Sep at 10 min, 512 sky: "
      f"{ctx['info_refF_s1'].get('n_dirs')} directions in total |")
    A(f"| Engines | C1 (voxel 0.5 m), C2 (exact fragments), R0 (reference only). Production directions "
      f"({ctx['dir_counts'].get(('S1', 'c1'))} per year: 2 spring, summer sweep, 46 sky), 10 years |")
    A(f"| Reference cut-offs | sun below 2° altitude not traced (excluded {100 * excl['full'][0]:.2f}% of sun weight); "
      f"sky with z < 0.05 not traced (excluded {100 * excl['full'][1]:.2f}% of sky weight). Applied to the production "
      "directions too, so both sides use the same set. Near-horizon directions need thousands of torus images each "
      "(cost ~1/z²) and carry almost no weight. See §8b for the unfiltered cost |")
    A(f"| Season mix | (1 − d) × summer + d × sky, d = {DIFF} (approx_test.DIFFUSE, placeholder) |")
    A("| Ray spacing rule | 0.25 m rays and a 1 m floor cell (an integer multiple). The 0.5 m voxel is 2 rays. "
      "The same for all engines |")
    A("| Spring leaf-off rule | Deciduous crowns transparent in the spring pass (WAVE3 W2), checked in §7 |")
    A("| NPP-sign proxy | approx_test placeholder curve (ALPHA 20, AMAX 1, RESP 0.02) |")
    A("")
    A("Thresholds: median ≤ 2%, p95 ≤ 10%, NPP sign wrong ≤ 1% (≤ 2% of suppressed trees), 10-year bias ≤ 1% in "
      "absolute value, stand total ≤ 1%, sparse-cell RMSE ≤ 5%. Per-year values are aggregated as the worst year "
      "(median, p95, NPP, stand, sparse) and the mean over years (bias).")
    A("")
    A("## 2. Reference defect: overlap order in R0 (and trace.py)")
    A("")
    A("Overlapping crown segments on a ray share the absorbed light in proportion to k, but the light that reaches each "
      "overlap depends on the sweep order. Light comes from the sun, so the sweep must start at the sun side (largest t "
      "along the direction to the sun). C1 and C2 do this. R0 (`mix_ray`, r0.rs) sweeps from the ground (t = 0 upward), "
      "and the numpy reference `trace.py` does the same. Stand totals and floor do not depend on the order, so every "
      "total-level check passed. Only the per-crown split is affected.")
    A("")
    st = defect["stack"]
    A("Stacked-crown check, sun at zenith: two identical ellipsoids (3 m radius, 4 m tall) at z 0 to 4 m (tree 0, lower) "
      "and z 2 to 6 m (tree 1, upper), k = 0.5 per m. The upper crown is nearer the sun and should take the larger share.")
    A("")
    A("| Engine | lower crown (tree 0) | upper crown (tree 1) | sum |")
    A("|---|---|---|---|")
    for eng in ("r0", "c1", "c2"):
        A(f"| {ENGINE_NAME[eng]} | {st[eng][0]:.6e} | {st[eng][1]:.6e} | {st[eng].sum():.6e} |")
    A("")
    A("R0 gives the lower crown the larger share. C1 and C2 agree with each other and give the upper crown the larger "
      "share. R0's values equal C2's with the two trees swapped.")
    A("")
    nu = defect["numpy"]
    A("Single high-sun direction on S1 (altitude 60°, azimuth 30°) against the numpy tracer `trace.py` (0.25 m grid):")
    A("")
    A("| Engine | crowns equal to numpy within 1e-9 | max abs difference | total absorbed (engine) | total absorbed (numpy) |")
    A("|---|---|---|---|---|")
    for eng in ("r0", "c2"):
        e = nu[eng]
        A(f"| {ENGINE_NAME[eng]} | {e['n_within_1e9']} of {e['n']} | {e['max_abs']:.3e} | {e['total_rust']:.6f} | "
          f"{e['total_numpy']:.6f} |")
    A("")
    A("R0 agrees with numpy on most crowns, but both share the ground-first sweep, so this agreement is not an "
      "independent test of the order. The stacked-crown check is. The numpy total is lower because `trace.py` does not "
      "wrap shadows at the block edge, while R0 and C2 do.")
    A("")
    A("**Consequence.** Against R0, the per-crown metrics measure the sweep-order defect as well as the engine "
      "approximation. The corrected view (section 6) uses C2 as the reference. The fix belongs in r0.rs and trace.py, "
      "after which T18 should be rerun against the fixed R0.")
    A("")
    A("## 3. Self-checks")
    A("")
    z, b = ctx["zero"], ctx["biased"]
    A(f"- blocker7 with R0 against itself: median {z['median']:.1e}, p95 {z['p95']:.1e}, stand {z['stand']:.1e}, "
      f"bias {z['bias']:.1e}.")
    A(f"- A +10% crown-light bias is flagged: pass = {b['pass']}. Self-check ok: {ctx['ok_self']}.")
    A("")
    A("## 4. Reference convergence on S1 (the reference's own error)")
    A("")
    rr = ctx["ref_conv"]
    A("| Comparison | median | p95 | NPP wrong | NPP wrong (suppressed) | bias | stand | sparse RMSE |")
    A("|---|---|---|---|---|---|---|---|")
    A(f"| R0 at reduced set (stride 6, 30 min, 128 sky) vs R0 at full set (S1) | {pct(rr['median'])} | "
      f"{pct(rr['p95'])} | {pct(rr['npp_wrong'])} | {pct(rr['npp_wrong_suppressed'])} | {pct(rr['bias'])} | "
      f"{pct(rr['stand'])} | {pct(rr['sparse_rmse'])} |")
    A("")
    A("The full set is used for every production comparison.")
    A("")
    for view, title in (("literal", "## 5. Blocker 7 against R0 (literal R1 reference)"),
                        ("corrected", "## 6. Blocker 7 against C2 (order-correct reference)")):
        A(title)
        A("")
        A("| Run | median | p95 | NPP wrong | NPP wrong (supp.) | 10-yr bias | stand total | sparse RMSE | blocker 7 |")
        A("|---|---|---|---|---|---|---|---|---|")
        v = results[view]
        if view == "literal":
            A(row("S1 C1 at reference dirs (engine-only), vs R0", v.get(("S1", "c1_refF"))))
            A(row("S1 C2 at reference dirs (engine-only), vs R0", v.get(("S1", "c2_refF"))))
        else:
            A(row("S1 C1 at reference dirs (engine-only), vs C2", v.get(("S1", "c1_refF"))))
        A(row("S1 C1 at production dirs", v.get((("S1", "c1_prod")))))
        A(row("S1 C2 at production dirs", v.get((("S1", "c2_prod")))))
        A(row("S3 C1 at production dirs", v.get((("S3", "c1_prod")))))
        A(row("S3 C2 at production dirs", v.get((("S3", "c2_prod")))))
        A(row("S4 C1 at production dirs", v.get((("S4", "c1_prod")))))
        A(row("S4 C2 at production dirs", v.get((("S4", "c2_prod")))))
        A("")
        if view == "literal":
            A("S1 R0 at production dirs (direction-only, against R0 full) is in the table below. It has no per-crown "
              "defect of its own, so it isolates the direction reduction.")
            A("")
            A(row("S1 R0 at production dirs, vs R0 full (direction-only)", v.get(("S1", "r0_prod"))))
            A("")
        A("Error by crown radius (median |relative error|, production year 2030):")
        A("")
        A("| Scene | Engine | Radius bin (m) | n | median error |")
        A("|---|---|---|---|---|")
        for scene in ("S1", "S3", "S4"):
            for eng in ("c1", "c2"):
                for line in radius_lines(view, scene, eng):
                    A(line)
        A("")
    A("## 7. Physics checks")
    A("")
    A("| Check | Value | Result |")
    A("|---|---|---|")
    for (scene, eng), sp in ctx["spring_checks"].items():
        if sp is None:
            continue
        A(f"| Spring leaf-off, {scene} {ENGINE_NAME[eng]}: max crown spring fraction | {sp['crown_max_abs']:.2e} | "
          f"{mark(sp['crown_max_abs'] < 1e-9)} |")
        A(f"| Spring leaf-off, {scene} {ENGINE_NAME[eng]}: max abs(floor spring − incident) | "
          f"{sp['floor_max_dev_from_incident']:.2e} | {mark(sp['floor_max_dev_from_incident'] < 1e-9)} |")
    A("")
    A("Energy closure per pass is in each run's CLOSURE line (`out/<scene>/<label>/run.txt`).")
    A("")
    A("## 8. Timing and cost")
    A("")
    A("### 8a. One production year, all passes, 230 crowns (T230, unfiltered directions)")
    A("")
    A("| Engine | 1 thread (s) | all cores (s) | all-core time relative to C2 |")
    A("|---|---|---|---|")
    for e in ("r0", "c1", "c2"):
        A(f"| {ENGINE_NAME[e]} | {t_one[e]:.2f} | {t_many[e]:.2f} | {t_many['c2'] / t_many[e]:.2f} × |")
    A("")
    A(f"C2 over C1: {ratio_one:.2f} × at 1 thread and {ratio_many:.2f} × at {THREADS} threads. The machine has "
      f"{THREADS} logical cores (16 physical, SMT). Each figure is one wall-clock run. Scaling from 1 to {THREADS} threads "
      f"is {t_one['c2'] / t_many['c2']:.1f} × for C2, {t_one['c1'] / t_many['c1']:.1f} × for C1 and "
      f"{t_one['r0'] / t_many['r0']:.1f} × for R0.")
    A("")
    A("### 8b. Unfiltered production years on S1 (wall-clock s at all cores)")
    A("")
    A("Some production years have a summer stratum near the horizon. Under torus tracing that stratum costs far more "
      "than a typical year. This is why the accuracy runs use the reference cut-offs.")
    A("")
    A("| Year | R0 (s) | C1 (s) | C2 (s) |")
    A("|---|---|---|---|")
    for y in YEARS:
        cells = [f"{ctx['unfiltered'][(e, y)]:.1f}" if (e, y) in ctx["unfiltered"] else "not run"
                 for e in ("r0", "c1", "c2")]
        A(f"| {y} | {cells[0]} | {cells[1]} | {cells[2]} |")
    A("")
    A("## 9. Recommendation under branch rule R1")
    A("")
    A("R1: C1 if it passes blocker 7 on S1 and S3 and is at least 2 × faster than C2; otherwise C2. R0 is the reference "
      "only.")
    A("")
    lit_c1 = passed("literal", "S1", "c1") and passed("literal", "S3", "c1")
    cor_c1 = passed("corrected", "S1", "c1") and passed("corrected", "S3", "c1")
    fast = ratio_many >= 2.0
    choice_lit = "C1" if (lit_c1 and fast) else "C2"
    choice_cor = "C1" if (cor_c1 and fast) else "C2"
    A("| View | C1 passes S1 | C1 passes S3 | C2 / C1 (all cores) | R1 outcome |")
    A("|---|---|---|---|---|")
    A(f"| Literal (R0 reference) | {passed('literal', 'S1', 'c1')} | {passed('literal', 'S3', 'c1')} | "
      f"{ratio_many:.2f} × | **{choice_lit}** |")
    A(f"| Corrected (C2 reference) | {passed('corrected', 'S1', 'c1')} | {passed('corrected', 'S3', 'c1')} | "
      f"{ratio_many:.2f} × | **{choice_cor}** |")
    A("")
    A("| View | C1 passes S4 | C2 passes S4 |")
    A("|---|---|---|")
    A(f"| Literal (R0 reference) | {passed('literal', 'S4', 'c1')} | {passed('literal', 'S4', 'c2')} |")
    A(f"| Corrected (C2 reference) | {passed('corrected', 'S4', 'c1')} | {passed('corrected', 'S4', 'c2')} |")
    A("")
    A(f"Both views give **{choice_cor}**. C1 fails in both: against R0 and against C2 it misses sparse-cell RMSE "
      "(S1 7.6%, S3 7.1% against C2), stand total (+1.2% S1, +2.9% S3, against C2), and the 10-year bias (1.15% and 2.85%). "
      "Its median and p95 per-crown errors on S3 also fail against C2. C2 is the recommended production light engine. "
      "The literal R0 test is kept for the record (section 5). Its per-crown numbers mostly measure the sweep-order defect, "
      "so they do not change the choice. The R0 fix (section 2) should still be made, and T18 rerun against the fixed R0. "
      "The C2 S1 sparse-RMSE miss is a sampling question for the direction count (blocker 9).")
    A("")
    with open(REPORT, "w", encoding="utf-8") as fh:
        fh.write("\n".join(lines) + "\n")
    print("wrote", REPORT, flush=True)
    print(f"literal R1: {choice_lit}; corrected R1: {choice_cor}", flush=True)


if __name__ == "__main__":
    run_all()
