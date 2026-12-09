"""Tests for the beta adapter (runner_beta.py): parameter text, a 1-year C2 demo run through
`sim run`, and the cache. The run tests need the release binary in tools/ne-beta/target/release/sim
and skip without it.

  python3 -m unittest discover -s tools/tuning/tests -v
"""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
TUNING = HERE.parent
if str(TUNING) not in sys.path:
    sys.path.insert(0, str(TUNING))

import registry as reg  # noqa: E402
import runner_beta as rb  # noqa: E402
from targets_beta import build_targets  # noqa: E402

ROWS = reg.load_registry(rb.REGISTRY)
SIM_AVAILABLE = rb.SIM_BIN.is_file()
SIM_COLUMNS = ["ba5_ft2_ac", "qmd5_in", "tpa5_ac", "ht5_ft", "saw_ft2_ac"]


class ParamTextTest(unittest.TestCase):
    def test_pending_rows_are_left_out(self):
        text = rb.param_text({}, ROWS)
        names = {line.split("=")[0].strip() for line in text.splitlines()
                 if line and not line.startswith("#")}
        self.assertNotIn("c_br", names)              # placeholder with no value
        self.assertNotIn("crown_transmission_canham", names)  # fixed, pending
        self.assertIn("fertility", names)            # tuned, has a value

    def test_vector_overrides_a_tuned_row(self):
        text = rb.param_text({"fertility": 1.1}, ROWS)
        self.assertIn("fertility = 1.1\n", text)

    def test_rejects_non_tuned_names_and_out_of_range_values(self):
        with self.assertRaises(KeyError):
            rb.param_text({"latitude_deg": 45}, ROWS)   # fixed row, not tunable
        with self.assertRaises(ValueError):
            rb.param_text({"fertility": 9.0}, ROWS)     # above hi


@unittest.skipUnless(SIM_AVAILABLE, "sim release binary not built (cargo build --release in tools/ne-beta)")
class OneYearC2RunTest(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()          # scratch, not the repo
        self.cache = Path(self._tmp.name) / "cache"

    def tearDown(self):
        self._tmp.cleanup()

    def test_run_has_columns_and_repeat_is_a_cache_hit(self):
        vector = {"fertility": 1.1}
        first = rb.run_beta(vector, seed=1, years=1, cache_dir=self.cache)
        self.assertEqual(first.status, "ran")
        self.assertEqual(len(first.stand_rows), 1)
        self.assertEqual(first.stand_rows[0]["year"], "0")   # age 0 is the first logged year
        for grade_col in rb.SIM_TO_GRADING.values():
            self.assertIn(grade_col, first.stand_rows[0])
        header = (Path(first.out_dir) / "stand_annual.csv").read_text().splitlines()[0].split(",")
        for col in SIM_COLUMNS:
            self.assertIn(col, header)
        self.assertEqual(set(first.outputs), {t["id"] for t in build_targets()})

        real_run = subprocess.run
        calls = []

        def counting(argv, *a, **kw):
            calls.append(argv[1])
            return real_run(argv, *a, **kw)

        with mock.patch.object(rb.subprocess, "run", side_effect=counting):
            second = rb.run_beta(vector, seed=1, years=1, cache_dir=self.cache)
        self.assertEqual(second.status, "cached")
        self.assertEqual(second.key, first.key)
        self.assertNotIn("run", calls)                        # no second sim run
        self.assertEqual(second.stand_rows, first.stand_rows)
        self.assertEqual(second.outputs, first.outputs)


if __name__ == "__main__":
    unittest.main()
