# Stand generator and tiled light test: plan

Status: plan, not started. Depends on the forest response model ([ne-forest-response-model.md](ne-forest-response-model.md)) and the light-layer parameters, which are still open.

## Sequence

1. **Stand generator (can start now).** Creates one stand's initial stems: species mix, stems per hectare, diameter and height distributions, and crown dimensions. Inputs: site class (from [ne-site-class-design.md](ne-site-class-design.md)), species set (full FVS-NE list, simplified only if needed), and the guide's stocking targets. It needs no light parameters.
2. **Single-stand model.** Runs FVS-NE growth on the generated stand, with the light layer added once its parameters exist. Output: per-species height, diameter, crown position and light received per year.
3. **Tiled test (3 × 3).** Repeat the single stand in a 3 × 3 grid and wrap the edges, so the left edge shades the right edge and vice versa. Compare the centre tile with the edge tiles: if the light layer is right, they agree, and any difference shows where the wrap has broken.
4. **Rules, then simulation.** Once the single-stand and tiled tests agree, distil the rules into simpler per-cell models for the island simulation.

## Points the tiled test exposes

- **Direction matters.** A wrap-around shade depends on which way the sun comes from. Low winter sun crosses the wrap far more than high summer sun. So the tiled test only works if the light layer uses sun altitude and azimuth (see the solar-angle note in the forest response model), not a single angle or a vertical cover count.
- **FVS-NE is distance-independent.** It has no geometry, so on its own it cannot show a shadow crossing an edge. The tiled test therefore checks the light layer, not FVS-NE. This is the reason the test is useful: it is the first place spatial shade is tested.
- **Edge tiles versus centre.** In a 3 × 3 torus every tile has neighbours on all sides, so the centre and edge tiles should match. A mismatch means the wrap or the light calculation is wrong.

## Open before step 2

- Light extinction and shade-response parameters (open, see the forest response model).
- Leaf-on dates per species: deciduous done for 13 species (Harvard Forest); evergreens need needle retention (open).
- Species set and simplification threshold (decision: full set first).

## Proposed sub-session

Start after the light parameters are sourced, or start now on step 1 (stand generator) alone, since it does not depend on light. Brief for the sub-session: build the stand generator, output one stand as a species-by-diameter table, and document it under `docs/scenes/`.

## Decision: wait for light parameters (user, this session)

The sub-session does not start yet. It waits until the light-layer parameters are sourced: light extinction, shade-response curves, and the decision on the FVS-NE shade modifier (see the forest response model).

## Visuals for the stand simulation (user request)

Build visual output for the stand, so results can be inspected later:

- **Stand plan view:** tree crowns as circles, sized by crown radius, coloured by species, over the 3 × 3 tiled plot, with the wrap-around edges visible.
- **Light map:** relative light at each crown and at ground level, for a chosen date and sun position, so the edge shading can be checked by eye.
- **Stratum profile:** height against diameter by species, showing overstory and understory.
- **Time series:** basal area, stems per hectare, and light received by species, per year.
- **Leaf-on overlay:** a band showing each deciduous species' leaf-on period (from the Harvard Forest table), so the winter light gap is visible.

Output format and tool: to be chosen when the sub-session starts (a static image per run, or a page that can be replayed).
