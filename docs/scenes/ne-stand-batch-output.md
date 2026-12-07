# Batch output: formats for the 3D view

Status: format for the Rust engine ([tools/ne-engine](../../tools/ne-engine)). Produced by `ne-engine batch`. Light layer and mortality are off; site index is the placeholder grid (50–70 ft).

Run a 100-stand batch with tree logging:

```bash
cd tools/ne-engine
cargo run --release -- batch 100 50 8 out/stands.csv out/trees.csv
```

Arguments: `N years threads stands.csv trees.csv`. Omit `trees.csv` to skip tree logging.

## Layout

Stands sit on a 10-wide grid of 10-acre blocks. Stand `id` has origin `((id % 10) × side, (id ÷ 10) × side)` ft, with `side` = √(43 560 × 10) ≈ 660 ft. A 100-stand batch tiles a 6,600 ft square. Tree positions in `trees.csv` are absolute (origin included), so the viewer does not need to add offsets.

## stands.csv (one row per stand per cycle)

| Column | Meaning |
|---|---|
| stand_id | 0 … N−1 |
| origin_x_ft, origin_y_ft | block origin in the batch layout |
| ba_target | generator basal-area target, ft²/ac |
| site_index | site index, ft at base age 50 (placeholder grid) |
| year | 0, 10, 20 … years |
| tpa | trees per acre |
| ba | basal area, ft²/ac |
| saw_ba | sawtimber (> 10.5 in) basal area, ft²/ac |
| qmd | quadratic mean DBH, in |
| mean_ht | mean height, ft |

## trees.csv (one row per tree per logged year)

| Column | Meaning |
|---|---|
| stand_id | matches stands.csv |
| year | logged year (0, then each 10-year cycle end) |
| tree_id | unique within the stand and stable across years. Year-0 trees use their generation index; seedlings added by establishment take the next unused id (the largest id in the stand plus one, counting up). Dead trees' ids are not reused, so an id never refers to two trees. |
| species | guide code: SM, YB, AB, RM, WA, EH, WP, RS |
| x_ft, y_ft | absolute position, ft |
| dbh_in | DBH, in |
| height_ft | height, ft |
| crown_ratio_pct | crown ratio, % (empty if the species has no coefficients) |
| crown_width_ft | forest-grown crown width, ft (empty for red spruce) |
| rel_light | relative light driving growth, 0–1 (empty unless the light layer is on) |

Size: 100 stands × 50 years with logging is about 1.0 million tree rows (53 MB as CSV), and takes 0.4 s on 8 threads.

## Limits for animation

- **Time resolution:** growth runs in 10-year cycles, and the log holds cycle-end states only. A smooth yearly animation needs interpolation between logged years (position and size). Interpolation is a display choice, not a simulated result.
- **Positions are fixed:** trees do not move between years in the model; the animation shows growth in size, not movement. Positions come from the seeded random layout (seed = stand id), so they are reproducible but not the Python generator's positions.
- **Mortality is off by default:** with mortality off, tree counts stay the same across years and stands past about year 40 exceed the A-line (see the single-stand run). The flat `mortality` flag removes most trees, so use `densdep` for density-driven loss. Ingrowth exists only through `establish` (off by default).
- **Crown widths:** yellow birch values are suspect (see the one-stand note).

## Density-dependent mortality and establishment (placeholder, off by default)

Two new flags, both placeholders (see `tools/ne_constants.py`, MORTALITY and ESTABLISHMENT):

- `densdep` replaces flat `mortality`. Relative density RD = SDI / MAX_SDI, with SDI the Reineke index of the stand (TPA × (QMD/10 in)^1.515). MAX_SDI = 305.9 is sourced: it is the TPA on the Solomon & Zhang (2000) mixed-hardwood maximum line at QMD 10 in. Below RD 0.55 the only loss is background (0.2%/yr). Above it, extra loss rises linearly to 10%/yr at RD 1 (the onset and rate are still placeholders). Each tree has the same chance; thinning is not yet biased toward small trees.
- `establish` adds seedlings each cycle. Seed supply comes from the stand and its surroundings (within about 200 yd): each species gets 0.5 × its basal-area share in the stand + 0.5 × an even 1/8 share of the surrounding pool, so every species nearby can seed the stand, even a pure-species or pasture start. Expected count per species = seed supply (200 seeds/ac/yr) × years × block acres × that species' share × germination × 10% survival, rounded to whole trees. Germination = 0.30 × L / (L + 0.20), where L is forest-floor light, a crown-cover proxy: exp(−0.55 × crown area / block area). Heat is not modelled apart from this proxy. Seedlings enter at 0.5 in DBH and 1.5 ft tall.
- `pasture` sets the BA target to 0 so the stand starts with no trees. Use it with `establish` to grow a forest from a pasture.

Example, a pasture that fills over 100 years:

```bash
cargo run --release -- batch 4 100 4 out/stands.csv out/trees.csv densdep,establish,pasture
```

Limits: the onset, the density rate, the background rate and all germination and seed values are still unsourced placeholders, and the germination curve uses one value for all species. With the sourced maximum, a grid stand (about 146 TPA at year 0) passes the density onset around year 50 and falls to about 87 TPA by year 100. A pasture reaches about 322 TPA by year 100, just under the onset.

## Mortality (placeholder, off by default)

Pass `mortality` as the sixth argument to `ne-engine batch` to turn it on:

```bash
cargo run --release -- batch 100 50 8 out/stands.csv out/trees.csv mortality
```

Each tree dies in a cycle with probability `1 − (1 − p)^10`, where `p = MR(RELHT) × (1 − MWT) × 0.1` per year, and MR is the FVS-NE sec. 5.0 expression. Draws come from a per-stand seed, so results are the same for any thread count.

**Not trustworthy yet.** MWT is unsourced and set to 0 for all species. MR barely varies with RELHT, so the formula gives about 8.4% mortality per year for every tree. In one test stand, trees per acre fell from 146 to 64 in 10 years and to 2 by year 50. That is not plausible, so either the 0.1 scale or the MR form is misread in the notes. Check the FVS-NE PDF before using mortality output. For density-related loss see `densdep` below.

## Light layer (placeholder, off by default)

Pass `light` in the sixth argument (alone, or with `mortality`, comma-separated):

```bash
cargo run --release -- batch 100 50 8 out/stands.csv out/trees.csv light
```

Each tree's relative light is exp(−Σ k_j × overlap_ij), summed over taller trees j whose crowns overlap its crown in plan. Crown geometry from Beaudet et al. 2002 (crown depth 0.45 × height; radius 0.1 × DBH in cm). Deciduous crowns shade only in leaf-on months, which is a placeholder 42% of the year. Evergreen crowns shade all year. Growth is scaled by relative light raised to a shade exponent. Exponents are rank-based placeholders (0.5 very tolerant, 0.75 tolerant, 1.0 intermediate), and the evergreen k (0.75) is a placeholder. Height growth is not scaled.

Effect on the test stand (60 ft²/ac, 50 years, SI 60): basal area 115 ft²/ac with light off, 104 with it on. Mean relative light at year 0 is 0.80, and 11% of trees are below 0.5.

**Limits:** no sun direction, so the seasonal effect is only leaf-on versus leaf-off. No wrap at block edges, so edge trees get too much light. Crown density inside the crown is ignored. The shade curve and k values are not sourced; treat the light numbers as a structure test, not a calibration.

## Determinism

Output does not depend on the thread count: the batch tests check that 1 and 4 threads give identical CSVs.
