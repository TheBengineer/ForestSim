"""Synthetic-truth harness: does history matching keep the known truth?

A known parameter vector (the truth) is fed through a deterministic stand-in
simulator to make the observed targets z. Morris screening then ranks the
inputs, and history matching in waves runs over the full box. The check is
that the retained region still contains the truth, which is the PLAN_V4
phase-5 gate in a form that needs no engine.

The stand-in is a numpy function of the physical inputs. To test the real
engine later, pass another callable as `simulator`, or use
`engine_simulator_hook`, which is the named place to connect the alpha engine
through tools/tuning/runner.py. Until that is done it raises NotImplementedError.

  python3 tools/tuning/doe/synthetic.py          # prints a short report
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

import numpy as np

try:
    from .hm import history_match
    from .morris import morris_screening, top_k
except ImportError:  # run as a plain script or imported from the doe directory
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from hm import history_match
    from morris import morris_screening, top_k

D = 10
ACTIVE = (0, 1, 2, 3)
TRUTH = np.array([0.6, 0.3, 0.7, 0.5] + [0.5] * (D - 4))
BOUNDS = np.tile([0.0, 1.0], (D, 1))
VAR_OBS = np.full(4, 0.02 ** 2)
N_OUTPUTS = 4


def _z(X):
    """Map physical [0, 1] inputs to z in [-1, 1]."""
    return 2.0 * np.asarray(X, dtype=float) - 1.0


def standin_simulator(X) -> np.ndarray:
    """Deterministic stand-in for the engine: (n, D) physical inputs -> (n, 4) outputs.

    Only the first four inputs are active, so the inert inputs should be screened
    out by Morris and should not shrink the retained region.
    """
    z = _z(X)
    z = np.atleast_2d(z)
    y1 = np.sin(2.0 * z[:, 0]) + z[:, 1] ** 2 + 0.5 * z[:, 2] * z[:, 3] + 0.3 * z[:, 0] * z[:, 1]
    y2 = z[:, 0] + 0.5 * z[:, 1] ** 3 + 0.2 * z[:, 2]
    y3 = np.exp(-z[:, 2]) + z[:, 3]
    y4 = z[:, 0] * z[:, 2] + 0.2 * z[:, 1]
    return np.column_stack([y1, y2, y3, y4])


def engine_simulator_hook(X) -> np.ndarray:
    """Placeholder for the real engine. Connect it through tools/tuning/runner.py:
    map each row of physical inputs to a parameter file, run the batch, and return the
    summary outputs in the same (n, 4) order as the targets.
    """
    raise NotImplementedError(
        "engine_simulator_hook is not connected: write a parameter file per row, call "
        "tools/tuning/runner.run_batch, and map the outputs to the (n, 4) target order")


def observations(truth=TRUTH, simulator=standin_simulator, noise_sd: float = 0.0,
                 seed: int | None = None) -> np.ndarray:
    """Targets z for a known truth. Noise is optional and zero by default."""
    z = np.asarray(simulator(np.atleast_2d(truth)), dtype=float).ravel()
    if noise_sd > 0:
        rng = np.random.default_rng(seed)
        z = z + rng.normal(0.0, noise_sd, size=z.shape)
    return z


def run_synthetic(simulator=standin_simulator, truth=TRUTH, bounds=BOUNDS,
                  var_obs=VAR_OBS, seed: int = 8, morris_r: int = 20,
                  n_waves: int = 3, n_design=(60, 60, 60), pool_size: int = 20000,
                  z=None) -> dict:
    """Run Morris screening and history matching on the synthetic truth.

    Returns a dict with the Morris ranking, whether the truth is retained, the
    retained fraction and box, and the per-wave alive counts.
    """
    truth = np.asarray(truth, dtype=float)
    if z is None:
        z = observations(truth, simulator)
    var_obs = np.asarray(var_obs, dtype=float)

    scalar = lambda X: np.asarray(simulator(X), dtype=float)[:, 0]   # Morris on output 1
    mor = morris_screening(scalar, bounds, r=morris_r, p=4, seed=seed)
    ranked = [int(i) for i in top_k(mor, len(ACTIVE))]

    res = history_match(simulator, bounds, z, var_obs, n_waves=n_waves,
                        n_design=n_design, pool_size=pool_size, seed=seed)
    truth_unit = (truth - bounds[:, 0]) / (bounds[:, 1] - bounds[:, 0])
    box = res.retained_box()
    inside = bool(box is not None and np.all((truth >= box[:, 0] - 1e-12)
                                             & (truth <= box[:, 1] + 1e-12)))
    return {
        "morris_top": ranked,
        "morris_mu_star": [float(v) for v in mor["mu_star"]],
        "truth_plausible": bool(res.plausible(truth_unit)[0]),
        "truth_in_retained_box": inside,
        "retained_fraction": res.retained_fraction,
        "retained_box": None if box is None else box.tolist(),
        "alive_after_wave": [w.n_alive_after for w in res.waves],
    }


def main() -> int:
    report = run_synthetic()
    print(json.dumps(report, indent=2))
    ok = report["truth_plausible"] and report["truth_in_retained_box"]
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
