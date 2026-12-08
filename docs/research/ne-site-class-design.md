# Site classes: design proposal for the island generator

Status: a design proposal. The rule is partly supported by the sources listed in the other notes; drainage numbers for Vermont marble valleys are not.

## Proposal

Each cell's forest comes from several inputs together, not from a band name:

1. **Bedrock** (hardness, calcareousness): base pH, calcium and weathering rate.
2. **Surficial material** (till, outwash, lake clay, marine clay, thin ledge): texture, water-holding, depth.
3. **Drainage class** (well, moderately well, somewhat poorly, poorly): set by the material and slope position, and it modifies the bedrock effect.
4. **Slope and aspect:** moisture and temperature; water and soil movement.
5. **Tree growth class:** an output of 1–4, supplied by the silviculture session from the USDA guide.

Compute the site class from inputs 1–4, then look up species and growth for that class. The band name is a label for where the inputs usually fall together.

## Support so far

- Calcareous, well-drained till is rich: Stockbridge series (NRCS). See [ne-soils-calcareous-and-drainage.md](ne-soils-calcareous-and-drainage.md).
- Shallow limestone soil can be poor despite lime: Benson series (NRCS). Same file.
- The richness ordering (calcareous till, then enriched granite or schist, then northern hardwood till, then sandy or hardpan till, then shallow or wet soils) matches the USDA guide's Table 2 and p.3 text. See [ne-usda-guide-site-and-soil-notes.md](ne-usda-guide-site-and-soil-notes.md).

## Not supported

- The drainage-class numbers and tree-size tables from the silviculture summary come from New Hampshire granitic till, not Vermont marble.
- The case of a marble band on poorly drained ground, which the proposal says may be as poor as granite. This is background knowledge and is untested.
