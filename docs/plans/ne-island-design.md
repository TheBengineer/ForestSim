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

## Rendering: a satellite view of New England

The overview should read as a satellite image of New England: a top-down view with hillshaded
relief, forest canopy that looks like canopy, water, roads and clearings. Not a flat colour map.

- **Hillshade.** Shade each raster cell from its slope and aspect (standard sun angle, a low
  northwest sun, as in aerial photographs). Relief shows the Green Mountain spine and the valleys.
- **Canopy texture.** Each stand gets a texture from its cover type: conifer (hemlock, spruce,
  fir) dark and fine-grained; northern hardwood mixed and textured; birch and young regrowth
  lighter and brighter. Texture is per pixel, from noise scaled to the crown size, so it does
  not repeat in blocks.
- **Stand edges.** Edges show as a soft tone change, not hard polygon outlines, as in imagery.
  Recent cuts show as bright clearings with slash and skid trails; roads show as pale lines.
- **Water.** Lakes, rivers and the sea in blue with a soft specular tint. Wetlands darker and
  mottled.
- **Seasons (core, not a late stage).** The whole picture follows the season from the first build.
  One simulated year is four seasons, so the season is read from the sim clock and changes as the
  clock runs faster.
  - Spring: fresh light green on hardwoods, bare brown on the lowland, meltwater in the rivers.
  - Summer: full green canopy, dark conifers unchanged.
  - Autumn: hardwood canopy turns yellow, orange and red by species and stand; conifers stay dark.
  - Winter: deciduous stands go grey-brown (leaf-off, the texture shows the bare crowns);
    conifers stay dark green. Snow covers the high ground and fades down the slopes with altitude.
    Lakes and swamps freeze to pale ice, which is what makes them loggable.
  - Transitions blend over a few weeks of sim time, so the change reads as a gradient.

Resolution note: the raster stays at about 100 m for simulation, but the view is drawn per screen
pixel from the stand map and the textures, so it stays sharp at zoom. Imagery is not drawn from
cells, so a 100 m raster does not show as blocks.

Decision for the user (seasons): one simulated year is four seasons, so accelerated time also
speeds the seasons. Alternative: a separate, slower season clock. Proposed: tie seasons to the
sim clock.

Decision for the user: how much of the island should fit on screen at once (about 1/4, or the
whole island with the tract zoom)?

## Platform (decided: web app)

The island is a standalone web app, not a tron_web scene. Consequences:

- The simulation and renderer run in the browser. The render is a canvas or WebGL view of the
  stand map and textures; the tron_web raylib code is reference only.
- The language is open: TypeScript/JavaScript for the whole app, or C compiled to WebAssembly
  if the simulation code is reused. Decide before stage 0.
- The screensaver `forest` and `grid` scenes stay as they are. Nothing in the island is shared
  at build time with them.
- Interactivity becomes possible (pan, zoom, select a tract, mark trees), which the screensaver
  could not offer.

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
