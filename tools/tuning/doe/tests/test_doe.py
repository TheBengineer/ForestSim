"""Tests for the design-of-experiments core (Morris, maximin LHS, GP, history matching).

Runs under pytest or as `python -m unittest` from anywhere:
    python3 -m unittest discover -s tools/tuning/doe/tests -v
"""
import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from gp import GP                                   # noqa: E402
from hm import history_match, implausibility, retained_mask  # noqa: E402
from lhs import latin_hypercube, maximin_lhs, min_distance   # noqa: E402
from morris import morris_screening, top_k          # noqa: E402

D = 10
ACTIVE = [0, 1, 2, 3]


def active_z(X):
    """Map physical [0,1] inputs to z in [-1,1] (rows = points)."""
    return 2.0 * np.asarray(X, dtype=float) - 1.0


def screening_function(X):
    """10 inputs, 4 active. Linear, interaction and nonlinear terms in the active set."""
    z = active_z(X)
    return (4.0 * z[:, 0] + 3.0 * z[:, 1] + 2.0 * z[:, 2]
            + 2.0 * z[:, 0] * z[:, 2] + 1.5 * np.sin(2.0 * z[:, 3]))


def emulator_function(X):
    """Smooth nonlinear 10-d function that depends on four inputs."""
    z = active_z(X)
    return (np.sin(2.0 * z[:, 0]) + z[:, 1] ** 2 + 0.5 * z[:, 2] * z[:, 3]
            + 0.3 * z[:, 0] * z[:, 1])


class TestMorris(unittest.TestCase):

    def test_linear_function_gives_exact_effects(self):
        c = np.array([3.0, -2.0, 0.5, 0.0, 1.0])
        f = lambda X: np.asarray(X) @ c          # noqa: E731
        res = morris_screening(f, [(0, 1)] * c.size, r=8, p=4, seed=1)
        np.testing.assert_allclose(res["mu"], c, atol=1e-10)
        np.testing.assert_allclose(res["mu_star"], np.abs(c), atol=1e-10)
        np.testing.assert_allclose(res["sigma"], 0.0, atol=1e-10)

    def test_active_four_rank_first_in_10d(self):
        res = morris_screening(screening_function, [(0, 1)] * D, r=20, p=4, seed=7)
        self.assertEqual(sorted(top_k(res, 4).tolist()), ACTIVE)
        inactive = [j for j in range(D) if j not in ACTIVE]
        np.testing.assert_allclose(res["mu_star"][inactive], 0.0, atol=1e-12)
        self.assertTrue(np.all(res["mu_star"][ACTIVE] > 0.5))

    def test_sigma_flags_interaction_and_nonlinearity(self):
        res = morris_screening(screening_function, [(0, 1)] * D, r=30, p=4, seed=3)
        # factor 3 enters only through sin: its effects vary across the space
        self.assertGreater(res["sigma"][3], 0.0)
        self.assertEqual(res["ee"].shape, (30, D))

    def test_seed_reproducible(self):
        a = morris_screening(screening_function, [(0, 1)] * D, r=10, seed=11)
        b = morris_screening(screening_function, [(0, 1)] * D, r=10, seed=11)
        np.testing.assert_array_equal(a["mu_star"], b["mu_star"])


class TestLHS(unittest.TestCase):

    def test_one_point_per_stratum(self):
        n, d = 40, 5
        X = maximin_lhs(n, d, seed=2, n_iter=300)
        self.assertTrue(np.all((X >= 0) & (X <= 1)))
        strata = np.floor(X * n).astype(int)
        for j in range(d):
            self.assertEqual(sorted(strata[:, j].tolist()), list(range(n)))

    def test_maximin_beats_random_lhs(self):
        rng = np.random.default_rng(0)
        n, d = 30, 4
        random_d = [min_distance(latin_hypercube(n, d, rng)) for _ in range(30)]
        mm = min_distance(maximin_lhs(n, d, seed=0, n_iter=1500))
        self.assertGreater(mm, np.median(random_d))


class TestGP(unittest.TestCase):

    def test_ard_recovers_relevant_dimension(self):
        rng = np.random.default_rng(5)
        X = rng.random((60, 3))
        y = np.sin(4.0 * X[:, 0]) + 0.01 * rng.standard_normal(60)
        gp = GP(seed=1).fit(X, y)
        ell = gp.lengthscales
        self.assertLess(ell[0], ell[1])
        self.assertLess(ell[0], ell[2])

    def test_nugget_and_interpolation(self):
        rng = np.random.default_rng(9)
        X = rng.random((50, 2))
        y = X[:, 0] + X[:, 1] ** 2 + 0.05 * rng.standard_normal(50)
        gp = GP(seed=2).fit(X, y)
        self.assertGreater(gp.params["nugget"], 1e-4)     # noise is not interpolated
        mean, var = gp.predict(X)
        self.assertLess(np.sqrt(np.mean((mean - y) ** 2)), 0.1)
        self.assertTrue(np.all(var >= 0))


class TestEmulatorCoverage(unittest.TestCase):

    def test_heldout_95pct_intervals_cover_at_least_90pct(self):
        rng = np.random.default_rng(21)
        noise_sd = 0.05
        X = maximin_lhs(150, D, seed=4, n_iter=500)
        y = emulator_function(X) + noise_sd * rng.standard_normal(150)
        # the noise sd is known (replicate seeds in practice), so it floors the nugget
        gp = GP(n_starts=4, max_iter=400, seed=6, nugget_floor=noise_sd ** 2).fit(X, y)

        Xt = rng.random((300, D))
        ft = emulator_function(Xt)
        yt = ft + noise_sd * rng.standard_normal(300)

        # predictive interval for a new noisy run
        m, v = gp.predict(Xt, include_noise=True)
        cover_obs = np.mean(np.abs(yt - m) <= 1.96 * np.sqrt(v))
        self.assertGreaterEqual(cover_obs, 0.90)

        # emulator interval for the underlying function
        m, v = gp.predict(Xt, include_noise=False)
        cover_f = np.mean(np.abs(ft - m) <= 1.96 * np.sqrt(v))
        self.assertGreaterEqual(cover_f, 0.90)
        self.assertLess(np.sqrt(np.mean((m - ft) ** 2)), 0.1)


class TestHistoryMatching(unittest.TestCase):

    TRUTH = np.array([0.6, 0.3, 0.7, 0.5] + [0.5] * (D - 4))
    VAR_OBS = np.array([0.05 ** 2, 0.05 ** 2])

    @staticmethod
    def sim(X):
        X = np.asarray(X, dtype=float)
        y1 = 3.0 * X[:, 0] + 2.0 * X[:, 1] + np.sin(3.0 * X[:, 2])
        y2 = 2.0 * X[:, 0] * X[:, 1] + X[:, 3]
        return np.column_stack([y1, y2])

    def setUp(self):
        self.z = self.sim(self.TRUTH[None, :])[0]
        self.bounds = np.tile([0.0, 1.0], (D, 1))

    def test_implausibility_and_mask_rules(self):
        I = implausibility(np.array([[1.0, 1.0]]), np.array([[0.0, 0.0]]),
                           np.array([1.0, 1.0 + 3.5]), np.array([0.5 ** 2, 0.5 ** 2]))
        np.testing.assert_allclose(I, [[0.0, 7.0]])
        # two outputs: largest rule, so one output over the cutoff rules the point out
        self.assertFalse(retained_mask(np.array([[2.9, 4.0]]), cutoff=3.0)[0])
        # three outputs: second-largest rule, one output may fail
        self.assertTrue(retained_mask(np.array([[2.9, 4.0, 2.5]]), cutoff=3.0)[0])
        self.assertFalse(retained_mask(np.array([[2.9, 4.0, 4.0]]), cutoff=3.0)[0])

    def test_truth_retained_and_region_shrinks(self):
        res = history_match(self.sim, self.bounds, self.z, self.VAR_OBS,
                            n_waves=3, n_design=(60, 60, 60),
                            pool_size=20000, seed=8)
        self.assertEqual(len(res.waves), 3)
        self.assertTrue(res.plausible(self.TRUTH)[0])
        self.assertLess(res.retained_fraction, 0.1)
        self.assertLessEqual(res.waves[-1].n_alive_after,
                             res.waves[0].n_alive_after)
        box = res.retained_box()
        self.assertTrue(np.all((self.TRUTH >= box[:, 0] - 1e-12)
                               & (self.TRUTH <= box[:, 1] + 1e-12)))

    def test_distant_point_is_ruled_out(self):
        res = history_match(self.sim, self.bounds, self.z, self.VAR_OBS,
                            n_waves=2, n_design=(60, 60), pool_size=5000, seed=3)
        far = np.array([0.05, 0.95, 0.05, 0.95] + [0.5] * (D - 4))
        self.assertFalse(res.plausible(far)[0])


if __name__ == "__main__":
    unittest.main()
