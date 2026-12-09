"""Unit tests for targets_beta, grading and report_beta. Run from anywhere:

  python3 -m unittest discover -s tools/tuning/tests -v
"""
import csv
import math
import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
TUNING = os.path.dirname(HERE)
if TUNING not in sys.path:
    sys.path.insert(0, TUNING)

import grading  # noqa: E402
import report_beta  # noqa: E402
from grading import grade, implausibility, score_target, stand_outputs  # noqa: E402
from targets_beta import GROUPS, PUBLISHED, build_targets, load_published  # noqa: E402


def _t(tid, group, d=100.0, sigma=5.0, one_sided=None, metric="ba5", age=50):
    return {"id": tid, "group": group, "label": tid, "d": d, "sigma_obs": sigma, "lo": d - sigma,
            "hi": d + sigma, "one_sided": one_sided, "metric": metric, "age": age}


def _fixture_rows(n_stands=2):
    """Batch-schema stand rows: stand_id, year, then the T05-style columns, every 10 years to 230."""
    rows = []
    for s in range(n_stands):
        for year in range(0, 231, 10):
            age = max(year, 1)
            rows.append({
                "stand_id": str(s),
                "year": str(year),
                "tpa5": f"{1500 * math.exp(-age / 60) + 100 + 20 * s:.1f}",
                "ba5": f"{120 * (1 - math.exp(-age / 40)) + 2 * s:.2f}",
                "qmd5": f"{2 + 0.06 * age:.3f}",
                "mean_ht5": f"{min(70.0, 5 + 0.5 * age):.2f}",
                "saw_ba": f"{max(0.0, 0.25 * (age - 40)):.2f}",
            })
    return rows


def _write_csv(path, rows):
    cols = list(rows[0].keys())
    with open(path, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=cols)
        w.writeheader()
        w.writerows(rows)


class TestTargets(unittest.TestCase):
    def setUp(self):
        self.targets = build_targets()
        self.by_id = {t["id"]: t for t in self.targets}

    def test_published_file_present(self):
        self.assertTrue(os.path.exists(PUBLISHED))
        self.assertGreater(len(load_published()), 0)

    def test_groups_cover_all_targets(self):
        self.assertTrue(set(t["group"] for t in self.targets) <= set(GROUPS))
        for g in GROUPS:
            self.assertTrue(any(t["group"] == g for t in self.targets), g)

    def test_e1_is_widened(self):
        e1 = self.by_id["E1"]
        self.assertEqual(e1["d"], 10000.0)
        self.assertEqual((e1["lo"], e1["hi"]), (5000.0, 15000.0))
        self.assertEqual(e1["group"], "recruitment")

    def test_e2_from_notes(self):
        self.assertEqual(self.by_id["E2"]["d"], 4.0)
        self.assertEqual(self.by_id["E2"]["age"], 20)

    def test_fia_ba_and_sawtimber_are_one_sided(self):
        for t in self.targets:
            if t["id"].startswith("F_ba5") or t["id"].startswith("F_saw"):
                self.assertEqual(t["one_sided"], "lower", t["id"])
            elif t["id"].startswith("F_"):
                self.assertIsNone(t["one_sided"], t["id"])
            else:
                self.assertIsNone(t["one_sided"], t["id"])

    def test_fia_age40_ba_and_qmd_left_out(self):
        self.assertNotIn("F_ba540", self.by_id)
        self.assertNotIn("F_qmd540", self.by_id)
        self.assertIn("F_tpa540", self.by_id)

    def test_fia_ba_floor_is_lowest_state_median(self):
        # independent read of the 51-70 class basal area column, one value per state
        seen, vals = set(), []
        with open(PUBLISHED, newline="") as f:
            for r in csv.DictReader(f):
                if r["source"].startswith("USDA Forest Service FIA") and r["stand_age_yr"].startswith("51-70"):
                    if r["region"] not in seen and r["basal_area_ft2_ac"]:
                        seen.add(r["region"])
                        vals.append(float(r["basal_area_ft2_ac"]))
        self.assertEqual(self.by_id["F_ba560"]["d"], min(vals))

    def test_ne578_and_nrs_targets_present(self):
        self.assertEqual(self.by_id["M_BA49"]["d"], 102.0)
        self.assertEqual(self.by_id["M_QMD87"]["d"], 10.0)
        self.assertNotIn("M_BA114", self.by_id)  # plateau ages are not all kept

    def test_target_count(self):
        self.assertEqual(len(self.targets), 30)


class TestImplausibility(unittest.TestCase):
    def test_two_sided(self):
        self.assertAlmostEqual(implausibility(105, 100, 5), 1.0)
        self.assertAlmostEqual(implausibility(90, 100, 5), 2.0)

    def test_one_sided_penalises_only_below(self):
        self.assertAlmostEqual(implausibility(90, 100, 5, "lower"), 2.0)
        self.assertEqual(implausibility(130, 100, 5, "lower"), 0.0)

    def test_sigma_terms_add_in_quadrature(self):
        # sqrt(3^2 + 4^2) = 5, so a gap of 10 is I = 2
        self.assertAlmostEqual(implausibility(110, 100, 3, None, 4, 0, 0), 2.0)

    def test_missing_model_is_infinite(self):
        self.assertEqual(implausibility(None, 100, 5), math.inf)
        self.assertEqual(implausibility(float("nan"), 100, 5), math.inf)

    def test_unknown_side_rejected(self):
        with self.assertRaises(ValueError):
            implausibility(1, 2, 1, "upper")

    def test_zero_sigma_rejected(self):
        with self.assertRaises(ValueError):
            implausibility(1, 2, 0)

    def test_process_sigma_from_replicates(self):
        t = _t("X", "structure", d=100.0, sigma=5.0)
        reps = [102.0, 104.0, 106.0, 108.0]
        r = score_target(t, reps, process_frac=0.05, numerical_frac=0.0)
        se = (sum((v - 105) ** 2 for v in reps) / 3) ** 0.5 / 2
        self.assertAlmostEqual(r["model"], 105.0)
        self.assertAlmostEqual(r["sigma_process"], se)
        self.assertAlmostEqual(r["I"], 5.0 / math.hypot(5.0, se))

    def test_single_replicate_uses_fraction(self):
        r = score_target(_t("X", "structure", d=100.0, sigma=5.0), [100.0], process_frac=0.05, numerical_frac=0.0)
        self.assertAlmostEqual(r["sigma_process"], 5.0)


class TestPlausibilityRule(unittest.TestCase):
    def _grade(self, specs, values):
        targets = [_t(tid, g) for tid, g in specs]
        outputs = {tid: v for (tid, _), v in zip(specs, values)}
        return grade(outputs, targets, process_frac=0.0, numerical_frac=0.0)

    def test_second_largest_zero_and_group_means_ok_is_plausible(self):
        # I values: structure 5, 0, 0 (mean 1.67) and height 0 -> only one target is off
        specs = [("a", "structure"), ("b", "structure"), ("c", "structure"), ("d", "height_si")]
        res = self._grade(specs, [100 + 25, 100, 100, 100])  # sigma 5 -> I = 5 for a
        self.assertEqual(res["max_I"], 5.0)
        self.assertEqual(res["second_largest_I"], 0.0)
        self.assertTrue(res["plausible"])

    def test_second_largest_above_cutoff_fails_even_with_low_group_means(self):
        # two groups each mean 2 (4 and 0), but the two largest I are both 4
        specs = [("a", "structure"), ("b", "structure"), ("c", "height_si"), ("d", "height_si")]
        res = self._grade(specs, [120, 100, 120, 100])
        self.assertTrue(all(v <= 3 for v in res["group_mean"].values()))
        self.assertEqual(res["second_largest_I"], 4.0)
        self.assertFalse(res["plausible"])

    def test_group_mean_above_cutoff_fails(self):
        # one target at I = 3.5 is the only deviation; the structure group mean is 3.5
        specs = [("a", "structure"), ("b", "density")]
        res = self._grade(specs, [117.5, 100])
        self.assertAlmostEqual(res["group_mean"]["structure"], 3.5)
        self.assertFalse(res["plausible"])

    def test_missing_output_is_not_plausible(self):
        specs = [("a", "structure"), ("b", "density")]
        res = self._grade(specs, [100, None])
        self.assertEqual(res["n_missing"], 1)
        self.assertEqual(res["max_I"], math.inf)
        self.assertFalse(res["plausible"])

    def test_replicate_lists_are_averaged(self):
        t = [_t("a", "structure")]
        res = grade({"a": [96.0, 104.0]}, t, process_frac=0.0, numerical_frac=0.0)
        self.assertAlmostEqual(res["targets"][0]["model"], 100.0)
        self.assertEqual(res["targets"][0]["I"], 0.0)


class TestStandOutputs(unittest.TestCase):
    def test_interpolates_between_logged_years(self):
        rows = [{"stand_id": "0", "year": "0", "ba5": "0"}, {"stand_id": "0", "year": "10", "ba5": "100"}]
        t = [_t("a", "structure", metric="ba5", age=5), _t("b", "structure", metric="ba5", age=20)]
        out = stand_outputs(rows, t)
        self.assertAlmostEqual(out["a"][0], 50.0)
        self.assertIsNone(out["b"][0])

    def test_alias_columns_and_replicates(self):
        rows = [{"stand_id": "0", "year": "0", "TPA5": "0"}, {"stand_id": "0", "year": "10", "TPA5": "10"},
                {"stand_id": "1", "year": "0", "TPA5": "4"}, {"stand_id": "1", "year": "10", "TPA5": "14"}]
        t = [_t("a", "density", metric="tpa5", age=10)]
        self.assertEqual(stand_outputs(rows, t)["a"], [10.0, 14.0])


class TestReportRenders(unittest.TestCase):
    def test_report_from_fixture_csv(self):
        with tempfile.TemporaryDirectory() as tmp:
            stand_csv = os.path.join(tmp, "stand_annual_fixture.csv")
            _write_csv(stand_csv, _fixture_rows(2))
            out = os.path.join(tmp, "report")
            rc = report_beta.main([stand_csv, "--out", out, "--title", "Fixture run"])
            self.assertEqual(rc, 0)
            with open(os.path.join(out, "report.md")) as f:
                md = f.read()
            self.assertIn("# Fixture run", md)
            self.assertIn("**Verdict:", md)
            self.assertIn("| E1 | recruitment |", md)
            self.assertIn("## Group means", md)
            with open(os.path.join(out, "implausibility.svg")) as f:
                svg_text = f.read()
            self.assertTrue(svg_text.startswith("<svg"))
            self.assertIn("F_ba560", svg_text)

    def test_report_marks_missing_target(self):
        with tempfile.TemporaryDirectory() as tmp:
            stand_csv = os.path.join(tmp, "short.csv")
            # only years 0-20, so ages 40 and up have no values and every such target is missing
            rows = [r for r in _fixture_rows(1) if int(r["year"]) <= 20]
            _write_csv(stand_csv, rows)
            out = os.path.join(tmp, "report")
            report_beta.main([stand_csv, "--out", out])
            with open(os.path.join(out, "report.md")) as f:
                md = f.read()
            self.assertIn("NOT PLAUSIBLE", md)
            self.assertIn("missing", md)


if __name__ == "__main__":
    unittest.main()
