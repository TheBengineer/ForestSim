"""Implausibility grading for beta runs (BUILD_PLAN §5 Agent C; PLAN_V4 §8).

  I = |m - d| / sqrt(sigma_obs^2 + sigma_process^2 + sigma_numerical^2 + sigma_parameter^2)

  - one-sided targets (FIA basal area and sawtimber): I = max(0, d - m) / sigma
  - m is the mean over the seed replicates (stands) in a run; sigma_process is the standard error of
    that mean when there are two or more replicates, else PROCESS_FRAC * |d| (placeholder, [ph]
    until the T07 seed-variance test)
  - sigma_numerical = NUMERICAL_FRAC * |d| (placeholder, [ph], until convergence tests)
  - sigma_parameter = 0 by default (parameter uncertainty is carried by the ensemble, not the score)

Groups: a group mean is the mean I over its targets. A set is plausible when the second-largest I is
at most CUTOFF and no group mean exceeds CUTOFF. A missing or non-finite model value gives I = inf.

Stand CSV: the batch schema (stand_id, year, then tpa5, ba5, qmd5, mean_ht5, saw_ba, or the
T05 names TPA5, BA5, QMD5, HT5, SAW). Values are linearly interpolated between logged years.
"""
import math
import statistics

from targets_beta import GROUPS, build_targets

CUTOFF = 3.0
PROCESS_FRAC = 0.05  # [ph]
NUMERICAL_FRAC = 0.01  # [ph]
PARAMETER_SIGMA = 0.0

COLUMN_ALIASES = {
    "tpa5": ("tpa5", "TPA5", "tpa5_ac"),
    "ba5": ("ba5", "BA5", "ba5_ft2_ac"),
    "qmd5": ("qmd5", "QMD5", "qmd5_in"),
    "ht5": ("mean_ht5", "HT5", "ht5", "ht5_ft"),
    "saw": ("saw_ba", "SAW", "saw", "saw_ft2_ac"),
}


def sigma_total(sigma_obs, sigma_process=0.0, sigma_numerical=0.0, sigma_parameter=0.0):
    return math.sqrt(sigma_obs ** 2 + sigma_process ** 2 + sigma_numerical ** 2 + sigma_parameter ** 2)


def implausibility(model, data, sigma_obs, one_sided=None, sigma_process=0.0, sigma_numerical=0.0,
                   sigma_parameter=0.0):
    """Implausibility of one model value against one data value. inf for a missing model value."""
    if model is None or not math.isfinite(model):
        return math.inf
    s = sigma_total(sigma_obs, sigma_process, sigma_numerical, sigma_parameter)
    if s <= 0:
        raise ValueError("total sigma must be positive")
    if one_sided == "lower":
        gap = max(0.0, data - model)
    elif one_sided is None:
        gap = abs(model - data)
    else:
        raise ValueError(f"unknown one_sided: {one_sided!r}")
    return gap / s


def score_target(target, replicates, process_frac=PROCESS_FRAC, numerical_frac=NUMERICAL_FRAC,
                 parameter_sigma=PARAMETER_SIGMA):
    """Grade one target against the replicate values of its model output."""
    d = target["d"]
    vals = []
    for v in replicates or []:
        if v is None:
            continue
        v = float(v)
        if math.isfinite(v):
            vals.append(v)
    base = {"id": target["id"], "group": target["group"], "label": target["label"], "d": d,
            "lo": target["lo"], "hi": target["hi"], "one_sided": target.get("one_sided"),
            "n_replicates": len(vals)}
    if not vals:
        base.update(model=None, residual=None, sigma_obs=target["sigma_obs"], sigma_process=None,
                    sigma_numerical=None, sigma_total=None, I=math.inf)
        return base
    m = statistics.fmean(vals)
    if len(vals) >= 2:
        sp = statistics.stdev(vals) / math.sqrt(len(vals))
    else:
        sp = process_frac * abs(d)
    sn = numerical_frac * abs(d)
    I = implausibility(m, d, target["sigma_obs"], target.get("one_sided"), sp, sn, parameter_sigma)
    base.update(model=m, residual=m - d, sigma_obs=target["sigma_obs"], sigma_process=sp,
                sigma_numerical=sn, sigma_total=sigma_total(target["sigma_obs"], sp, sn, parameter_sigma), I=I)
    return base


def grade(outputs, targets=None, cutoff=CUTOFF, process_frac=PROCESS_FRAC, numerical_frac=NUMERICAL_FRAC,
          parameter_sigma=PARAMETER_SIGMA):
    """outputs: {target_id: float | list of replicate floats | None}. Targets default to build_targets()."""
    targets = build_targets() if targets is None else targets
    rows = []
    for t in targets:
        raw = outputs.get(t["id"])
        reps = raw if isinstance(raw, (list, tuple)) else [raw]
        rows.append(score_target(t, reps, process_frac, numerical_frac, parameter_sigma))

    group_mean = {}
    for g in GROUPS:
        ivals = [r["I"] for r in rows if r["group"] == g]
        if ivals:
            group_mean[g] = math.inf if any(math.isinf(v) for v in ivals) else statistics.fmean(ivals)

    ranked = sorted(rows, key=lambda r: r["I"], reverse=True)
    second = ranked[1]["I"] if len(ranked) >= 2 else 0.0
    largest = ranked[0] if ranked else None
    max_group = max(group_mean.items(), key=lambda kv: kv[1]) if group_mean else (None, 0.0)
    plausible = bool(rows) and second <= cutoff and all(v <= cutoff for v in group_mean.values())
    return {
        "cutoff": cutoff,
        "targets": rows,
        "group_mean": group_mean,
        "max_I": largest["I"] if largest else 0.0,
        "max_I_target": largest["id"] if largest else None,
        "second_largest_I": second,
        "max_group": max_group[0],
        "max_group_mean": max_group[1],
        "n_near_failure": sum(1 for r in rows if cutoff < r["I"]),
        "n_missing": sum(1 for r in rows if r["model"] is None),
        "plausible": plausible,
    }


def _interpolate(series, age):
    """series: sorted (year, value) pairs with values present. None outside the logged range."""
    if not series or age < series[0][0] or age > series[-1][0]:
        return None
    for i, (x, y) in enumerate(series):
        if x == age:
            return y
        if x > age:
            x0, y0 = series[i - 1]
            return y0 + (y - y0) * (age - x0) / (x - x0)
    return series[-1][1]


def _column(row, metric):
    for name in COLUMN_ALIASES[metric]:
        if name in row and row[name] not in (None, ""):
            return float(row[name])
    return None


def stand_outputs(stand_rows, targets=None):
    """Batch stand rows (one per stand per logged year) to {target_id: [value per stand]}.

    Each stand is one seed replicate. Values are interpolated at each target's age."""
    targets = build_targets() if targets is None else targets
    by_stand = {}
    for r in stand_rows:
        sid = r.get("stand_id", "0")
        by_stand.setdefault(sid, []).append(r)
    out = {}
    for t in targets:
        reps = []
        for sid in sorted(by_stand):
            series = sorted(
                ((int(float(r["year"])), _column(r, t["metric"])) for r in by_stand[sid]
                 if _column(r, t["metric"]) is not None),
                key=lambda p: p[0])
            reps.append(_interpolate(series, t["age"]))
        out[t["id"]] = reps
    return out


def grade_stand_rows(stand_rows, targets=None, **kw):
    targets = build_targets() if targets is None else targets
    return grade(stand_outputs(stand_rows, targets), targets, **kw)
