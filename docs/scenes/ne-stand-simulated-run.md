# Single-stand growth run (step 2, first pass)

Status: first run of [tools/ne_stand_sim.py](../../tools/ne_stand_sim.py), 50 years in 10-year cycles, from the step 1 stand ([ne-stand-generator-one-stand.md](ne-stand-generator-one-stand.md)). Light layer **off**. Mortality **off** (MWT not sourced). Site index **60 ft (placeholder)**. Design: [ne-stand-simulator-design.md](../plans/ne-stand-simulator-design.md). Constants and their status: [ne_constants.py](../../tools/ne_constants.py).

Run it with:

```bash
python3 tools/ne_stand_sim.py
```

## Output

```text
site index 60.0 ft (placeholder); light OFF; mortality OFF
 year     TPA      BA  saw BA    QMD  B-line  A-line  mean HT
    0   158.3   64.75   35.95   8.66    62.4   119.5     50.9
   10   158.3   78.14   51.24   9.51    62.4   119.5     56.9
   20   158.3   92.00   59.83  10.32    62.4   119.5     62.4
   30   158.3  106.51   67.50  11.11    62.4   119.5     67.4
   40   158.3  121.62   90.49  11.87    62.4   119.5     72.0
   50   158.3  137.38  103.06  12.61    62.4   119.5     76.1
[PASS] a: year-0 BA equals generator: BA 64.750 vs 64.750
[PASS] b: no DBH decreases: 0 trees shrank
[PASS] c: first-cycle DBH growth 0.02-0.35 in/yr for trees >= 5 in: range 0.068 to 0.169 in/yr; 100% in range
[FAIL] d: BA stays below A-line (mortality OFF, expected to fail late): max BA minus A-line = 17.9 ft2/ac
```

## What the run shows

- **Basal area grows about 1.4 ft²/ac per year** over the first 20 years, with no mortality. The guide's rate for 60–80 ft² stands is 1.5–2.0 ft²/ac/yr (silviculture note, p.10). The run is a little below that range. Site index is a placeholder, so this is not a calibrated check.
- **Diameter growth:** the first cycle gives 0.07–0.17 in/yr for trees 5 in and larger. That is in the plausible range for these species.
- **Height:** mean height rises from 51 to 76 ft over 50 years. Two white pines (of 1,583 trees) are above the curve's age-400 limit at site index 60, so their height growth stalls. The cap works as designed but flags a curve-range problem for tall trees on this site index.
- **Stand BA passes the A-line** at about year 40 (121.6 ft²/ac against 119.5 at 158 trees/ac). Without mortality, nothing thins the stand, so this is expected. It is the first test that needs mortality (MWT) before the run means anything after year 30.
- **Trees per acre stays at 158.3:** no mortality and no ingrowth.

## Checks (design doc tests)

| Test | Result |
|---|---|
| (a) year-0 BA equals generator | PASS (64.750) |
| (b) no DBH decreases | PASS (0 trees shrank) |
| (c) first-cycle DBH growth in plausible range, trees ≥ 5 in | PASS (100% in 0.02–0.35 in/yr) |
| (d) BA stays below A-line | FAIL late (max 17.9 ft²/ac over the A-line at year 50) — expected with mortality off |

## Modelling choices in this run (all flagged in ne_constants.py)

- **BAL:** basal area of trees strictly larger than the subject tree (offset 0). The source wording ("two 1-inch classes larger") is ambiguous; the offset is a placeholder, range 0–2 in.
- **Diameter growth per cycle:** annual basal-area growth ABAG (taken as ft²/yr) is iterated 10 times, with BAL and stand BA held at the start of the cycle.
- **Height growth:** each tree's age is found by inverting the Carmean curve at its current height and site index 60; potential growth is the 10-year change in the curve, scaled by PHMOD.
- **RELHT:** height over the mean height of the 40 largest trees per acre (400 trees in the 10-acre block).
- **Crown ratio:** Holdaway equation with the stand BA at cycle start, change capped at 1 point per year. Crown width from the source-01 form with Hopkins index 0. Yellow birch crown width is still suspect (see the one-stand doc).
- **Small trees:** the large-tree diameter equations are applied to all trees ≥ 3 in. FVS-NE's blend for trees under 5 in is not implemented.

## Not in this run

Mortality (MWT open), light layer, ingrowth, site index by site class, the 3 × 3 tile, and harvest.
