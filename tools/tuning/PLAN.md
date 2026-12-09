# Tuning plan: design of experiments for the engine's placeholders

## Goal
Set the engine's placeholder parameters so that simulated seedlings and pasture-seeded stands match
the data we already have: the professor's seedling description, Holleran's expert statements, the
NE-578 / SIMTIM and NRS-132 Table 17 simulated stands, and the FIA state medians by age class.
Experiments are designed around those data tables, not around new data.

## Adjustability (done)
- `tools/ne-engine/src/params.rs`: 35 scalar placeholders plus the shade exponent for sugar maple.
  Each has a default (the constant in `constants.rs`), a range, and a kind (Sourced or Placeholder).
- Growth and light code read values through `params::active()`. The batch and probe commands take
  an optional parameter file (`name = value` lines). With defaults, output matches the pre-change
  build exactly (checked on trees.csv and on the stands columns).
- Sourced values (height multiplier 0.8, growth floor 0.5, diameter factor 0.7) are fixed in the
  design unless `--include-sourced` is given.

## Engine outputs used for grading
- `ne-engine probe [years] [paramfile]`: one sugar maple seedling, year by year, in three scenarios:
  `open` (no neighbours), `stand_open` (in a stand of 130 trees at 12 in, full light), and
  `stand_shade` (same stand, light 0.155).
- `ne-engine batch 2 230 2 stands.csv "" pasture,establish,light,vigor paramfile`: two stands seeded
  from empty pasture, logged every 10 years. Columns include `tpa`, `tpa5` (trees 5 in and up),
  `ba`, `qmd`, `mean_ht`, `mean_ht5`, `saw_ba`.

## Targets (tools/tuning/targets.py, 42 bands)
Each target is a band [lo, hi]. A value inside the band scores 0.
- **seedling** (7): open height at year 2 (0.33-0.5 ft); open height at year 10 (13-17 ft); shade height at
  year 10 (6-8 ft); open DBH at year 10 (1.8-2.4 in); shade DBH at year 10 (0.4-0.7 in); peak annual height
  growth in the open (1-2 ft/yr); mean growth in the open, years 3-12 (1-2 ft/yr).
- **expert** (2): TPA at age 10 (8,000-12,000); QMD at age 20 (3-5 in).
- **model** (13): QMD at ages 49, 67, 87, 114, 157 (NRS-132 Table 17, +-10%); BA at ages 30, 49, 67,
  87, 114, 157, 196, 230 (NE-578 / SIMTIM, +-15%).
- **fia** (20): for ages 40, 60, 85, 125 (class midpoints), TPA (5 in and up), BA, QMD, mean height
  (5 in and up), and sawtimber BA. The band runs from the lowest to the highest state median.

## Loss
Relative miss per target: 0 inside the band, otherwise the distance to the nearest edge divided by the
band midpoint. Loss = mean over the four groups of (mean of squared misses in the group). Groups count
equally, so the 20 FIA bands do not outweigh the others.

## Design
1. Default set, then a Latin hypercube of 200 runs over the 32 free parameters. Parameters whose range
   spans 20x or more are sampled on a log scale.
2. Refinement: 60 runs in +-25% of each range around the best set from stage 1.
3. Each run takes under a second. The whole design took 38 s on this machine.

## Review changes (after the Opus review, subagent report)
- Stand outputs now include `ba5` and `qmd5` (trees 5 in and up). FIA BA and QMD, NE-578 BA and the NRS-132 QMD and Holleran's typical-DBH statement are graded on that basis.
- Probe shade scenario now applies the species shade exponent (`growth_multiplier`).
- Tuning stands run at site index 60 (`si60` flag), four stands per run.
- Dropped: FIA age-40 BA and QMD (they conflict with the 49-year NE-578 and NRS-132 values); BA targets at ages 67, 114 and 196 (one plateau).
- Scoring: each target's miss in half-widths of its band. A run is feasible if no target is more than 3 half-widths out and the 5-in QMD rises with age. Feasible runs rank by the sum of scores.
- Each run reports any parameter sitting at a bound.

## First results (run 20261208-201640, 261 runs, before the review changes)
- Default: loss 0.324, 12 of 42 targets in band.
- Best (run 221): loss 0.055, but only 10 of 42 in band. It lowers the loss by shrinking the small-tree
  classes and collapses large-tree size (QMD at age 157 about 3.9 in, against a target of 12.6-15.4).
- Sensitivity (Spearman): the release height of seedlings, the diameter at which self-thinning stops,
  and the age-tolerance rate are the strongest predictors of loss. The sourced values are not in the
  design.

## Result after the review changes (run 20261208-202116)
- No run is feasible. Best (run 204): largest score 3.8, sum 38, 10 of 37 in band. Default: largest score 10.2, sum 74.
- Blocking targets are structural, not parameter-tunable in the current model. Stand BA at 30 years is about 170 ft²/ac against 77-105 (NE-578). The 5-inch QMD at 49 years is 9.8 in against 5.4-6.6 (NRS-132). Diameter grows too fast relative to the published stands, and nothing caps basal area.
- The best run gets its loss down by killing nearly all seedlings (TPA at 10 years is 430 against 8,000-12,000), which breaks the expert target.
- Open seedling height at year 10 stays short of 15 ft at the sourced height multiplier 0.8.
- Unresolved review items: seedlings still carry the seedling DBH in growth (BA, SDI, QMD in the summary exclude them only through the 5-inch outputs); no density limit on diameter growth; the 2-in and 4-in expert and FIA bands still rest on min-max ranges, not on percentiles.

## Known limits
- The loss rewards getting many targets roughly right; it does not require every long-run target to
  stay in band. The best set trades large-tree size for small-tree numbers. A better objective might
  count targets in band first, then use the loss as a tie-break, or add a penalty for any group with a
  large miss.
- Stand targets assume the pasture start is comparable to an unthinned even-aged stand. FIA plots include
  past harvests and mixed species; the NE-578 rows are SIMTIM output for sugar-maple-dominated stands.
- Interpolation: stand values between 10-year logs are linearly interpolated at target ages.
- The probe is one seedling, not a whole stand, and it uses the stand's basal area only through the
  BAL term. Seedling height in the open does not reach 15 ft at the sourced height multiplier 0.8.
- Shade diameter is about 0.3 in too large at year 10 (0.8 against 0.5), with the sugar maple shade
  exponent in the design.
- Not in the design: species-level composition. The pasture seeds every species in the default mix in
  proportion to the seed shares, so species-level FIA and NE-578 composition is not graded.
- Charts are SVG. Not checked in a browser.

## Open questions for review
- Is the objective right, given that the best set is worse on several long-run targets?
- Should the sourced values join the design? If so, with what ranges?
- Are the FIA class midpoints and state-median bands fair stand-age targets for an unthinned pasture?
- Is the design big enough (200 + 60 runs, 32 factors), or should it be sequential?
