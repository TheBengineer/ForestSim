"""Synthetic-truth checks: the stand-in simulator recovers a known truth in the retained region.

  python3 -m unittest discover -s tools/tuning/doe/tests -v
"""
import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import synthetic  # noqa: E402
from hm import history_match  # noqa: E402
from synthetic import (ACTIVE, BOUNDS, TRUTH, VAR_OBS, engine_simulator_hook,  # noqa: E402
                       observations, run_synthetic, standin_simulator)


class TestStandIn(unittest.TestCase):

    def test_shape_and_determinism(self):
        X = np.random.default_rng(0).random((7, synthetic.D))
        a = standin_simulator(X)
        self.assertEqual(a.shape, (7, synthetic.N_OUTPUTS))
        np.testing.assert_array_equal(a, standin_simulator(X))

    def test_inert_inputs_do_not_move_outputs(self):
        X = np.tile(TRUTH, (5, 1))
        X[:, 4:] = np.random.default_rng(1).random((5, synthetic.D - 4))
        base = standin_simulator(np.tile(TRUTH, (5, 1)))
        np.testing.assert_allclose(standin_simulator(X), base)

    def test_observations_are_the_truth_output_without_noise(self):
        z = observations()
        np.testing.assert_allclose(z, standin_simulator(TRUTH[None, :])[0])
        noisy = observations(noise_sd=0.1, seed=3)
        self.assertFalse(np.allclose(noisy, z))

    def test_engine_hook_is_a_named_placeholder(self):
        with self.assertRaises(NotImplementedError):
            engine_simulator_hook(TRUTH[None, :])


class TestSyntheticTruth(unittest.TestCase):

    @classmethod
    def setUpClass(cls):
        # one run shared by the checks below, to keep the suite fast
        cls.report = run_synthetic(seed=8, morris_r=20, n_waves=3,
                                   n_design=(60, 60, 60), pool_size=20000)

    def test_morris_recovers_the_active_inputs(self):
        self.assertEqual(set(self.report["morris_top"]), set(ACTIVE))
        mu = np.asarray(self.report["morris_mu_star"])
        self.assertTrue(np.all(mu[list(ACTIVE)] > 0))
        self.assertTrue(np.all(mu[4:] < 1e-9))

    def test_truth_is_retained(self):
        self.assertTrue(self.report["truth_plausible"])
        self.assertTrue(self.report["truth_in_retained_box"])

    def test_region_shrinks_and_excludes_far_points(self):
        self.assertLess(self.report["retained_fraction"], 0.2)
        alive = self.report["alive_after_wave"]
        self.assertEqual(alive, sorted(alive, reverse=True))
        far = np.array([0.05, 0.95, 0.05, 0.95] + [0.5] * (synthetic.D - 4))
        r = history_match(standin_simulator, BOUNDS, observations(), VAR_OBS,
                          n_waves=2, n_design=(60, 60), pool_size=5000, seed=3)
        self.assertFalse(r.plausible(far)[0])

    def test_recovery_with_noisy_observations_still_contains_truth(self):
        z = observations(noise_sd=0.02, seed=11)
        report = run_synthetic(z=z, var_obs=np.full(4, 0.02 ** 2 + 0.02 ** 2),
                               seed=5, morris_r=10, n_waves=2,
                               n_design=(60, 60), pool_size=8000)
        self.assertTrue(report["truth_in_retained_box"])


if __name__ == "__main__":
    unittest.main()
