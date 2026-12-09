"""Export reference scenes as text files for examples/dump_light.rs (T18).

Writes scenes/S1.txt, scenes/S3.txt and scenes/T230.txt next to this file. The crown draws
come from tools/tuning/reference/scenes.py, so S1 and S3 are the same crowns as the numpy
reference (T13). T230 is a 230-crown stand from the S3 generator, used for timing.

File format (one crown per line, full precision):
  block_m <side>
  x y z0 top radius kind n_shell n_slice k
with top = z0 + H.

Usage: python3 export_scenes.py
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "reference"))
from scenes import PLOT, scene_S1, scene_S3, scene_S4, _ellipsoid_stand, _pack  # noqa: E402

OUT = os.path.join(HERE, "scenes")


def scene_T230():
    """The S3 generator with 230 crowns (default_rng(10)), for the timing run."""
    rng = np.random.default_rng(10)
    n = 230
    x, y, base, r = _ellipsoid_stand(rng, n, r_median=0.8, r_sigma=0.25, base_lo=0.3, base_hi=1.5)
    return _pack(x, y, base, 3.0 * r, r, np.zeros(n), np.full(n, 3), np.full(n, 4))


def write_scene(sc, path):
    lines = [f"block_m {PLOT:.17g}",
             "# x y z0 top radius kind n_shell n_slice k"]
    n = sc["x"].size
    for i in range(n):
        top = sc["z0"][i] + sc["H"][i]
        lines.append(" ".join(f"{v:.17g}" for v in (
            sc["x"][i], sc["y"][i], sc["z0"][i], top, sc["R"][i],
            int(sc["kind"][i]), int(sc["n_shell"][i]), int(sc["n_slice"][i]), sc["k"][i])))
    with open(path, "w", encoding="ascii") as fh:
        fh.write("\n".join(lines) + "\n")
    print(f"wrote {path} ({n} crowns)")


def main():
    os.makedirs(OUT, exist_ok=True)
    write_scene(scene_S1(), os.path.join(OUT, "S1.txt"))
    write_scene(scene_S3(), os.path.join(OUT, "S3.txt"))
    write_scene(scene_S4(), os.path.join(OUT, "S4.txt"))
    write_scene(scene_T230(), os.path.join(OUT, "T230.txt"))
    # Two identical-footprint ellipsoids stacked vertically (overlap-order check, run_t18.py)
    stack = {"x": np.array([30.0, 30.0]), "y": np.array([30.0, 30.0]),
             "z0": np.array([0.0, 2.0]), "H": np.array([4.0, 4.0]), "R": np.array([3.0, 3.0]),
             "kind": np.array([0, 0]), "n_shell": np.array([1, 1]), "n_slice": np.array([1, 1]),
             "k": np.array([0.5, 0.5])}
    write_scene(stack, os.path.join(OUT, "STACK.txt"))


if __name__ == "__main__":
    main()
