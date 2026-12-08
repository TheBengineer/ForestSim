# Single-stand simulator: design (step 2)

Status: design, not built. Builds on the stand generator ([ne-stand-generator-one-stand.md](../scenes/ne-stand-generator-one-stand.md)) and the step 2 research ([ne-stand-generator-plan.md](../research/ne-stand-generator-plan.md)). All constants are in [tools/ne_constants.py](../../tools/ne_constants.py) with their status. Nothing here is locked in until the constants move to the regular constants file.

## Purpose

Grow one generated stand forward in time with FVS-NE's own equations, add a light layer when its parameters are sourced, and output per-tree and per-stand values by year. The first run is a single stand, not the 3 × 3 tile (step 3).

## Scope

In: 10-year growth cycles, diameter and height growth, crown ratio update, mortality, per-year output of trees, basal area and trees per acre.

Out for now:
- Ingrowth and regeneration (FVS-NE has its own model; not yet extracted).
- Harvest and management.
- Site classes as site-index inputs (the site class is recorded only until a site-index rule exists).
- The 3 × 3 tile.

## State

One tree record per stem, from the generator: species, DBH, height, crown ratio, crown width, x, y. Stand-level: block acres, basal area, trees per acre, site index (placeholder).

## One 10-year cycle

1. **Stand metrics.** Basal area per acre, and each tree's basal area in larger trees (BAL, from the tree's DBH class up).
2. **Relative height.** RELHT = tree height ÷ mean height of the 40 largest trees.
3. **Diameter growth.** POTBAG = B1 · SI · (1 − exp(−B2 · DBH)) · 0.7, GMOD = exp(−B3 · BAL), bounded above 0.5. ABAG = POTBAG · GMOD, iterated for 10 years and converted back to DBH. Small trees (DBH under 5 in) blend to a small-tree model over 1.5–5.0 in; this is not implemented yet.
4. **Height growth.** Carmean curves at age, with PHMOD = [1 − (1 − GMOD)(1 − RELHT)] × 0.8.
5. **Crown ratio update.** Holdaway eq. 4.3.1.1 per cycle, change capped at 1 percentage point per year. Crown width from the source-01 form.
6. **Mortality.** MORT = MR × (1 − MWT) × 0.1, with MR = 0.84525 − 0.01074·RELHT + 0.0000002·RELHT³. MWT is not extracted, so mortality is blocked until it is (see constants, MORT_MWT_SHADE).
7. **Light layer (optional, off by default).** Relative light at each crown from crown geometry and the extinction coefficient; growth multiplier from a shade-response curve (not sourced). Replaces or sits beside MWT; the choice is open.
8. **Output.** Per-tree and per-acre records for the year.

## Light layer: what is in and what is not

- **In (sourced):** deciduous extinction k = 0.55 in leaf-on months (range 0.53–0.67); crown geometry from Beaudet et al. 2002; GLI season and sky parameters.
- **Placeholder:** evergreen k (range 0.5–1.0). Test sensitivity.
- **Open:** shade-response curves, the MWT replacement decision, and leaf-on dates per species (the phenology table exists in the response model but is not yet transcribed).
- **Rule:** the light layer is switched off for the first run. Turn it on only after the shade response is sourced or set as a labelled placeholder.

## Units and checks

- Diameter growth ABAG is taken as ft² per year. Check: an 8-in sugar maple with SI 60 gives about 0.15 in/yr, which is plausible. Confirm against the PDF.
- Crown ratio units (BA in ft²/ac, DBH in inches) are inferred. Check with a known case before relying on it.
- Tests for the first run: (a) the initial stand BA and trees per acre match the generator's output at year 0; (b) no tree grows negative diameter; (c) each species' 10-year diameter growth stays in a plausible range (about 0.05–0.3 in/yr for a free-growing tree); (d) BA does not exceed the A-line.

## Open decisions (for the user)

1. Keep FVS-NE's MWT shade modifier, or replace it with a light multiplier? Using both double-counts shade.
2. First-pass species: the guide's 12, or the plan's 6–7 later.
3. Confirm the q = 1.5 diameter default for the generator.
4. Hopkins index for the island (fixed 0 for now).
5. Site index: how a site class maps to SI. Growth cannot run without it; SI 60 is a placeholder.
6. Licence check for copying FVS-NE coefficients into the repo.

## Blockers before the first run

- Growth coefficients: text extract only; verify Table 4.7.1.1 and 4.7.2.1 against the PDF.
- Site index (open, decision 5).
- MWT per species (open), needed for mortality.
- Yellow birch crown-width row (37101) looks misaligned; check before using birch crown widths.

## Next steps

1. Lock the constants that are sourced and confirmed, and move them to the regular constants file.
2. Implement the 10-year cycle without the light layer, using placeholder SI and MWT = 0 (mortality off), and run the tests above.
3. Add the light layer when its open items are closed.
