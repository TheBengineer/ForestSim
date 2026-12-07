# Island design (draft, design only, no code)

Status: draft for the user's decisions. Supersedes the stage plan in `ne-island-forest.md` where
they differ. Existing scenes (`forest`, `grid`) are references only.

## What changes from the grid scene

- Resolution. The grid scene uses 160 x 110 cells, one per town-scale patch. A forest stand is
  2–20 ha and has its own species mix, age and structure, so a single pixel cannot show it.
  The island needs a finer raster with stands as polygons on top.
- Scope. Stands are the unit of management: marking, cutting and replanting all act on a stand,
  so the model has to be per stand, not per cell.

## Three levels of detail

1. **Island raster** (terrain, water, geology, soils). A fine grid, sized so one cell is about
   100 m. A 1600 x 1000 raster covers about 160 x 100 km. Used for elevation, rivers, geology,
   wetness and soil class.
2. **Stand map** (the management unit). About 2000–4000 stands on the island, each a polygon
   with a site class, species mix, a diameter-class histogram, basal area and age. Stands are
   drawn from the raster (region growing by geology and wetness), not random Voronoi.
3. **Tree view** (inside one stand, on zoom). Individual trees or diameter-class dots, used only
   when the camera is on a stand, so marking and felling can be seen.

Rendering: the overview paints each stand polygon in a colour for its cover type and age class;
a tract view shows stand outlines and canopy texture; the stand view draws trees.

## Decisions for the user

1. **Island size and cell size.** Proposed: 100 m raster, about 160 x 100 km island.
   Alternative: 50 m raster on a smaller island (about 80 x 50 km) for finer stands.
2. **Stand count.** Proposed: 2000–4000 stands, so a few hundred per tract. Alternative: fewer,
   larger stands (about 500) that are simpler to mark.
3. **Geology driver.** Proposed: belts from the research (`docs/research/ne-geology-cross-section.md`,
   its Vermont marble width is unverified), used as the input to soil class and drainage, not as
   a direct picture of the land.
4. **Time.** Proposed: years per second as in the stage-0 clock of the plan; marking and felling
   run at a readable pace even when growth is fast.

## Not decided yet

- How marking is shown (per-tree marks in the tree view, or a stand-level mark).
- The species list and growth model (after the silviculture research is reviewed).
- Whether trucks and towns are in the first build.
