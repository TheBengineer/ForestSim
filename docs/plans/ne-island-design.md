# Island design (draft, design only, no code)

Status: draft for the user's decisions. Revision 2 corrects the draft after the Opus review
(numbers, seasons clock, seasonal claims). Supersedes `ne-island-forest.md` where they differ.
Existing scenes (`forest`, `grid`) are references only.

## Platform (decided: web app)

The island is a standalone web app, not a tron_web scene.

- The simulation and renderer run in the browser. The render is a canvas or WebGL view of the
  stand map and textures; the tron_web raylib code is reference only.
- The language is open: TypeScript/JavaScript for the whole app, or C compiled to WebAssembly if
  the simulation code is reused. Decide before stage 0.
- The screensaver `forest` and `grid` scenes stay as they are. Nothing in the island is shared
  at build time with them.
- Interactivity becomes possible (pan, zoom, select a tract, mark trees).

## Decided: the larger island (about one New England state)

The island is about 160 x 100 km, which is 16,000 km² (1.6 million ha). That is about two-thirds
of Vermont (24,900 km²) or New Hampshire (23,200 km²), so "about a state" holds.

How it works at this size:

- **Stands are vectors, not raster cells.** A 100 m cell is 1 ha, so a 15 ha stand is 15 cells and
  its edges step. Stand boundaries are stored as polygons. The raster (100 m) holds terrain, water,
  geology and soil only. A tile rasterises stand polygons when it is drawn, so edges stay smooth at
  every zoom.
- **Stand count near 100,000.** Management stands of 5–30 ha, averaging about 15 ha, give about
  100,000 stands on 1.6 M ha. This replaces the 2000–4000 figure from revision 1, which implied
  400–800 ha stands.
- **Cost.** At about 500 operations per stand per year, 100,000 stands is 50 M operations a year.
  At one year per 4 s that is about 12.5 M operations a second, which a worker running WebAssembly
  can do. At faster growth speeds, stands that are not being worked are updated every N years
  (for example a decade step during growth), so the cost per simulated year stays near 5 M operations.
- **Tiles.** Dirty tiles are rebuilt as before; a stand change touches only the tiles it lies in.
- **Open for the first build:** whether the first build uses 100,000 real stands or a smaller
  stand set to prove the pipeline. Both use the same design.

## Scale: a correction

Revision 1 said a 160 x 100 km island has 2000–4000 stands of 2–20 ha. That does not add up:
160 x 100 km is 1.6 million ha, so 2000–4000 stands average 400–800 ha. At 100 m a cell is 1 ha,
so a 2–20 ha stand is only 2–20 cells, and region growing gives stair-stepped edges. The scale is
open (see decisions). Two consistent options:

- **Small island, fine cells:** about 40 x 25 km (100,000 ha) on a 25 m raster. About 3000 stands
  average 33 ha (about 500 cells each), enough for smooth polygons.
- **Full island, compartments:** about 160 x 100 km on a 100 m raster, with the 2000–4000 units
  treated as compartments. Stands are split out only inside the tract the camera is on.

## Three levels of detail

1. **Island raster** (terrain, water, geology, soils). Used for elevation, rivers, geology,
   wetness and soil class. Cell size per the scale decision.
2. **Stand map** (the management unit). Polygons with a site class, species mix, a
   diameter-class histogram, basal area and age. Drawn from the raster (region growing by
   geology and wetness), with boundaries smoothed to vectors so edges do not stair-step.
3. **Tree view** (click a stand). Trees are drawn from the stand's state on demand and never
   stored. The generator is seeded by the stand id, so the same stand, in the same state, always
   renders the same trees. See "Stand as the unit of calculation" below.

Single source of truth: the stand's histogram is the state. The tree view and the canopy texture
are both drawn from it (crown size from mean diameter, gaps from basal area). Marks write back to
the histogram, so the three views agree.

## Rendering: a satellite view of New England

A top-down image with hillshaded relief, canopy that looks like canopy, water, roads and clearings.
Not a flat colour map.

- **Hillshade.** Shade each raster cell from its slope and aspect, lit from the northwest (315°)
  at a 45° sun height. The northwest light is a map-making convention for readability, not a
  claim about aerial photographs.
- **Canopy texture.** Per stand, from the histogram: conifer (hemlock, spruce, fir) dark and
  fine; northern hardwood mixed and textured; birch and young regrowth lighter. Texture noise is
  filtered at the pixel size, so it does not shimmer at the overview (one pixel is about 80 m at
  the full-island overview, far larger than a crown).
- **Stand edges.** Soft tone change at the overview. A hard outline and a marking tint appear
  only on the active tract. Recent cuts show as bright clearings with slash and skid trails;
  roads show as pale lines.
- **Water.** Lakes, rivers and the sea in blue with a soft highlight. Wetlands darker and mottled.
- **Automatic camera.** A screensaver-style tour: overview, then tract, then stand. Not
  user-driven zoom unless the web app adds that.

## Seasons: one clock, a range of speeds

Seasons are part of the picture from the first build. The clock must reach a slow setting of one
simulated year per 4 seconds (so one season is 1 s), which is the watchable pace for management.
The clock runs from that slow setting up to a fast growth speed (the revision-1 rate was 4 years
per second, which strobes at 30 fps: about two frames per season).

- **Slowest (management):** 1 year per 4 s. Marking, felling and hauling run here, so a season
  lasts about 1 s.
- **Growth:** faster, up to the fast setting. The picture holds at summer, with no seasonal events.
  The model still uses the winter share of each year to decide whether wet ground can be worked.
- **Conflict to decide:** at the slowest setting a season lasts 1 s, below the 2–3 s we proposed as
  the minimum for drawing seasons. Either the season transitions are drawn at 1 s (faster blend,
  less legible), or the clock's slowest setting is 1 year per 8 s (seasons of 2 s).
- **Fit check:** at 1 year per 4 s a 15–20 year selection cycle takes 60–80 s of screen time, so it
  fits a 360 s scene several times.

Season looks (claims from the review are unverified; check against sources before building):

- **Spring:** green-up starts in the valleys and moves uphill. Red maple swamps show red flowers
  early. Mud season: roads are posted and hauling stops (a real logging constraint).
- **Summer:** full green canopy; conifers unchanged.
- **Autumn:** colour starts high and moves downhill. Each species has its own colour: red maple
  red, sugar maple orange, birch and aspen yellow, oak russet and late. Tamarack (larch), a
  swamp conifer, turns gold and drops its needles, so "conifers stay dark" has that exception.
- **Winter:** leaf-off hardwoods show as grey-white (snow visible through bare crowns) against
  dark conifers. Snow lies widely in midwinter, so the altitude fade applies only to early and
  late winter. Frozen lakes look white, not pale blue. Frozen swamps and lakes are the loggable
  window.
- **Transitions** blend over a few weeks of sim time, so the change reads as a gradient.

## Resolution and geology

- Simulation raster: 25 m (small island) or 100 m (full island), per the scale decision.
- Geology feeds soils and drainage, not a direct picture of the land. Set a minimum belt width in
  cells: at about 160 km the real Adirondack-to-Maine section (400+ km) squeezes belts to under
  half width, and a few-km marble band would fall to a handful of cells.
- The Vermont marble width and the Monkton and Danby ages are unverified (see the research note).

## Stand as the unit of calculation

- **State per stand.** Species shares (for example 40% fir, 17% maple, the rest split among the
  other species), a diameter-class histogram per species, basal area, age, and site class. These
  are the only stored numbers for trees.
- **Rare species.** A species whose expected count in a stand is below one tree is kept as a
  probability of one tree, drawn from the stand's seed. A stand with one lonely cherry tree is a
  stand whose cherry share rounds to one tree. The count is an expectation, not a stored tree.
- **Tree view is generated.** Click a stand and the view draws its trees from the state: positions
  are sampled inside the stand polygon, counts and sizes come from the shares and histogram. The
  generator is seeded by the stand id. Nothing is saved; the view is rebuilt when the stand is
  clicked again.
- **Stable under small changes.** Position and seed order are fixed by the stand id, so a small
  change in state (one thinning) keeps most trees in place. A large change (a clearcut) is a new
  set of trees, which is correct.
- **Marking** writes back to the stand's histogram, so the next tree view shows the marked stand.

## Map engine: tiled, scroll and zoom (Google Earth style)

The island (or region) is shown as a tiled map, not one texture. The user pans and zooms; the map
loads only the tiles in view.

- **Tile pyramid.** A quadtree of 512 x 512 px tiles. The top level is the whole area at a few
  hundred metres per pixel. Each level halves the metres per pixel. The finest level shows stands
  as individual polygons with edges. Tiles are addressed like web map tiles (z, x, y).
- **What a tile stores.** Not final colours. Each tile holds the base layers: a stand-id or
  class texture, a hillshade layer, and an age-class layer. Season colour and marking tint are
  applied in the shader from uniforms, so a season change re-renders no tile.
- **Dirty tiles.** The worker reports changed stands as diffs. A stand change marks only the tiles
  it touches as dirty, at every level it appears on. Dirty tiles are re-rendered in idle frames,
  with a per-frame budget (for example 2 to 4 tiles). Stands that change every year are not a
  problem: the map keeps showing the last tile while the new one renders.
- **Coarse levels from fine ones.** Upper levels are aggregated from the level below (dominant class
  per block), so a zoomed-out tile never needs the stand list.
- **Cache.** Tiles live in a GPU texture cache, least-recently-used out. Visible tiles plus a
  one-tile margin are kept. Tile data is persisted (IndexedDB) so a revisit does not rebuild terrain.
- **Scale.** The simulation grows with the number of stands (and so area), but the per-frame cost
  of drawing depends only on the tiles in view, not on the whole area.

This keeps the screen fast while the sim covers a much larger area. A larger region means more
stands and more tiles, not a bigger per-frame cost.

## Performance budget (web app)

Target: 60 fps on a current flagship phone and a current laptop (integrated or discrete GPU). A
mid-range phone is not the floor any more. These are
estimates from typical per-operation costs, not measurements; they must be checked on real devices
at stage 0.

- **Raster size.** Both scale options are the same raster: about 1600 x 1000 cells (1.6 M). The
  choice changes the area per cell, not the compute. Memory for the per-cell layers (elevation,
  wetness, geology, soil) is about 26 MB as Float32.
- **Stands are the simulation unit.** Each stand carries a diameter histogram per species (about
  6 species x 10 classes). A year of growth is roughly 500 simple operations per stand, so 4000
  stands is about 2 M operations a year. At 1 year per 4 s that is about 0.5 M operations a second,
  which is a small fraction of one core. A stand count near 10 000 still fits.
- **The stand is the smallest unit of calculation.** Individual trees are not simulated or stored;
  see "Stand as the unit of calculation" below. (Island-wide tree counts are around 10^8. That
  could be computed in principle, but storing and updating them each year is not worth it here.)
- **Simulation runs off the main thread.** A Web Worker (WebAssembly for the inner loops) owns the
  stands and the road graph. It sends back only the changed stands, in slices, so no single frame
  waits on a full update. Stands are updated round-robin: a slice of the stands per frame for
  seasonal and cosmetic state, and event-driven updates for marking and felling in the active tract.
- **Rendering is GPU-side.** The overview is one raster texture of stand ids plus a small stand
  table. The fragment shader computes the season colour from a uniform, so a season change
  re-uploads nothing. The per-frame upload is the stand table (about 40 KB for 4000 stands) and
  only the dirty stands. Hillshade is precomputed once.
- **Hauling.** Trucks are a few hundred agents. Routes are cached shortest paths between landings
  and mills on the road graph, recomputed only when the road network changes.
- **One-off generation.** Terrain, hydrology (priority flood and flow accumulation on 1.6 M cells)
  and stand building run once per island, in the worker, with a loading screen. Expect seconds,
  not frames.
- **Floor.** Mid-range hardware is no longer the floor. If a device is slower, the tile resolution
  and the dirty-tile budget drop; the sim does not change.

## Decisions for the user

1. **Scale.** Decided: the larger island (about 160 x 100 km, about 100,000 stands). See the section
   above. The small-island option is dropped.
2. **Seasons clock.** Slowest 1 year per 4 s with variable speed up to growth (proposed). Pick how
   the 1 s season is drawn, or slow the slowest setting to 1 year per 8 s.
3. **Marking display.** Proposed: one per-stand list of removals by diameter class, shown as a
   spreading fill in the tract view and as marks on trees in the tree view.
4. **Language.** TypeScript, or C compiled to WebAssembly (decide before stage 0).
5. **Area.** Current island (about 40 x 25 km or 160 x 100 km), or a larger region? The tiled engine
   scales with area; the stand count sets the simulation cost.

## Not decided yet

- The species list and growth model (after the silviculture research is reviewed).
- Whether trucks and towns are in the first build.
- Mud season and posted roads in the hauling model.
