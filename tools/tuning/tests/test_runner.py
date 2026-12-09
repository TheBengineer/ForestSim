"""Tests for the batch runner: hashing, parameter text, cache hits, replicates and the
32-worker smoke run. The engine is replaced by a stub command that writes fake output.

  python3 -m unittest discover -s tools/tuning/tests -v
"""
import json
import os
import sys
import tempfile
import textwrap
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
TUNING = HERE.parent
if str(TUNING) not in sys.path:
    sys.path.insert(0, str(TUNING))

import runner  # noqa: E402
from runner import (RunSpec, canonical_params, cache_key,  # noqa: E402
                    fnv1a64, fnv_hex, parse_param_text, replicate_specs, run_batch)

STUB_SOURCE = textwrap.dedent('''\
    """Stub engine: writes a deterministic fake stand table and a manifest."""
    import hashlib, json, os, sys, time
    params_path, out_dir, seed, years = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
    text = open(params_path).read()
    # switches travel in the parameter file, not the environment: a process pool may not inherit env changes
    switches = dict(line.split("=", 1) for line in text.splitlines() if line.startswith("stub_"))
    if float(switches.get("stub_fail", "0")) == 1.0:
        sys.stderr.write("stub failure\\n")
        sys.exit(3)
    time.sleep(float(switches.get("stub_sleep", "0")))
    digest = hashlib.sha256((text + seed + years).encode()).hexdigest()[:12]
    with open(os.path.join(out_dir, "stand_annual.csv"), "w") as fh:
        fh.write("year,ba5_ft2_ac\\n")
        fh.write(f"{years},{int(digest, 16) % 1000}\\n")
    with open(os.path.join(out_dir, "manifest.json"), "w") as fh:
        json.dump({"schema": 1, "params_hash": digest, "seed": int(seed)}, fh)
''')


def params(k=1.0, **switches):
    p = {"light_k": 0.5 * k, "mort_bg": 0.05, "fertility": 1.0}
    p.update(switches)
    return p


class StubCase(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = Path(self._tmp.name)
        self.stub = self.root / "stub_engine.py"
        self.stub.write_text(STUB_SOURCE)
        self.command = [sys.executable, str(self.stub), "{params}", "{out}", "{seed}", "{years}"]
        self.cache = self.root / "cache"

    def tearDown(self):
        self._tmp.cleanup()

    def params(self, k=1.0, **switches):
        return params(k, **switches)


class TestHashing(unittest.TestCase):

    def params(self, k=1.0):
        return params(k)

    def test_fnv1a64_known_vectors(self):
        # published FNV-1a 64-bit test values
        self.assertEqual(fnv1a64(b""), 0xCBF29CE484222325)
        self.assertEqual(fnv1a64(b"a"), 0xAF63DC4C8601EC8C)
        self.assertEqual(fnv1a64(b"foobar"), 0x85944171F73967E8)
        self.assertEqual(fnv_hex(fnv1a64(b"a")), "af63dc4c8601ec8c")

    def test_canonical_text_is_order_and_spelling_independent(self):
        a = canonical_params({"b": 2, "a": 0.5})
        b = canonical_params("# comment\na = 0.5\n\nb = 2.0  # trailing\n")
        self.assertEqual(a, b)
        self.assertEqual(a, "a=0.5\nb=2.0\n")

    def test_parse_rejects_bad_lines(self):
        with self.assertRaises(ValueError):
            parse_param_text("no equals sign here")
        with self.assertRaises(ValueError):
            parse_param_text("x = 1\nx = 2")
        with self.assertRaises(TypeError):
            canonical_params({"flag": True})

    def test_cache_key_depends_on_seed_years_command_and_params(self):
        base = cache_key(self.params(), 1, 230, "cmd")
        self.assertEqual(base, cache_key(self.params(), 1, 230, "cmd"))
        self.assertNotEqual(base, cache_key(self.params(), 2, 230, "cmd"))
        self.assertNotEqual(base, cache_key(self.params(), 1, 100, "cmd"))
        self.assertNotEqual(base, cache_key(self.params(), 1, 230, "other"))
        self.assertNotEqual(base, cache_key(self.params(k=2.0), 1, 230, "cmd"))
        self.assertEqual(len(base), 16)

    def test_replicates_get_distinct_seeds(self):
        specs = replicate_specs("x", self.params(), base_seed=10, reps=5)
        seeds = [s.seed for s in specs]
        self.assertEqual(seeds, [10, 11, 12, 13, 14])
        self.assertEqual(len({s.name for s in specs}), 5)
        with self.assertRaises(ValueError):
            replicate_specs("x", self.params(), 1, 0)

    def test_default_command_points_at_alpha_binary(self):
        cmd = runner.default_command()
        self.assertTrue(cmd[0].endswith(os.path.join("ne-engine", "target", "release", "ne-engine")))
        self.assertIn("{params}", cmd)


class TestRunner(StubCase):

    def test_run_writes_outputs_and_logs(self):
        specs = [RunSpec("only", self.params(), seed=7, years=20)]
        (res,) = run_batch(specs, self.cache, command=self.command, workers=2,
                           command_id="stub-v1")
        self.assertEqual(res.status, "ran")
        out = Path(res.out_dir)
        self.assertTrue((out / "stand_annual.csv").is_file())
        self.assertTrue((out / "params.txt").is_file())
        self.assertTrue((out / "done.json").is_file())
        self.assertEqual(res.engine_manifest_hash, None)  # stub wrote params_hash, not hash
        log = (self.cache / "runs.jsonl").read_text().strip().splitlines()
        self.assertEqual(json.loads(log[-1])["status"], "ran")

    def test_repeat_run_is_a_cache_hit(self):
        specs = replicate_specs("rep", self.params(), base_seed=1, reps=3, years=20)
        first = run_batch(specs, self.cache, command=self.command, workers=3,
                          command_id="stub-v1")
        self.assertEqual([r.status for r in first], ["ran"] * 3)
        second = run_batch(specs, self.cache, command=self.command, workers=3,
                           command_id="stub-v1")
        self.assertEqual([r.status for r in second], ["cached"] * 3)
        self.assertEqual([r.key for r in first], [r.key for r in second])
        # the cached output is the one the first run wrote
        self.assertEqual((Path(first[0].out_dir) / "stand_annual.csv").read_text(),
                         (Path(second[0].out_dir) / "stand_annual.csv").read_text())

    def test_changed_parameter_misses_the_cache(self):
        run_batch([RunSpec("a", self.params(), 1, 20)], self.cache,
                  command=self.command, workers=1, command_id="stub-v1")
        (res,) = run_batch([RunSpec("a", self.params(k=3.0), 1, 20)], self.cache,
                           command=self.command, workers=1, command_id="stub-v1")
        self.assertEqual(res.status, "ran")

    def test_failed_run_is_not_cached(self):
        (res,) = run_batch([RunSpec("bad", self.params(stub_fail=1), 1, 20)], self.cache,
                           command=self.command, workers=1, command_id="stub-v1")
        self.assertEqual(res.status, "failed")
        self.assertEqual(res.returncode, 3)
        self.assertIn("stub failure", res.error)
        self.assertFalse((Path(res.out_dir) / "done.json").exists())
        (again,) = run_batch([RunSpec("bad", self.params(stub_fail=0), 1, 20)], self.cache,
                             command=self.command, workers=1, command_id="stub-v1")
        self.assertEqual(again.status, "ran")

    def test_missing_binary_is_reported_as_failure(self):
        (res,) = run_batch([RunSpec("nobin", self.params(), 1, 20)], self.cache,
                           command=["/nonexistent/ne-engine-xyz", "{params}"],
                           workers=1, command_id="missing")
        self.assertEqual(res.status, "failed")
        self.assertIn("FileNotFoundError", res.error)

    def test_identical_specs_in_one_batch_run_once(self):
        spec = RunSpec("dup", self.params(), 4, 20)
        a, b = run_batch([spec, RunSpec("dup-copy", self.params(), 4, 20)], self.cache,
                         command=self.command, workers=2, command_id="stub-v1")
        self.assertEqual(a.status, "ran")
        self.assertEqual(b.status, "cached")
        self.assertEqual(a.key, b.key)

    def test_thirty_two_worker_smoke_run_with_stub(self):
        specs = replicate_specs("smoke", self.params(stub_sleep=0.05), base_seed=100,
                                reps=64, years=20)
        results = run_batch(specs, self.cache, command=self.command, workers=32,
                            command_id="stub-v1")
        self.assertEqual(len(results), 64)
        self.assertTrue(all(r.status == "ran" for r in results))
        self.assertEqual([r.name for r in results], [s.name for s in specs])
        again = run_batch(specs, self.cache, command=self.command, workers=32,
                          command_id="stub-v1")
        self.assertTrue(all(r.status == "cached" for r in again))


if __name__ == "__main__":
    unittest.main()
