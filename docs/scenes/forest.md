# Forest scene: growth and management

`tron/scene_forest.c`, run with `./tron_web --scene forest`. Six minutes per run: a growth phase
(3 minutes) and a management phase (3 minutes). Simulated time runs at 4 years per second in both
phases, so growth covers about 720 years and management about 720 more.

## The landscape

A 120 x 80 grid. Elevation is fractal value noise, pulled down near the map edge so that a sea
sits round the coast. Cells below the sea level are water; cells above a rock level are bare rock
(no trees, and roads cost more). Six rivers start on high ground and run downhill, one cell at a
time, until they reach water or a local low point (a lake). Fertility is noise, scaled by moisture:
the cells within two steps of water are fully fertile and the rest fall off to about 35 % at 14
steps. Everything is drawn from the xorshift generator seeded by `init`, so a seed gives the same
land, rivers, first trees, fires and crew decisions every time.

## Phase 1: growth

Each year, in this order:

1. **Ageing and death.** Every tree ages one year. It dies with a probability that rises with
   crowding (more than three neighbouring trees in the 3 x 3 block) and with age (past
   `60 + 120 * fertility` years, the old-age rate jumps).
2. **Seeding.** Each tree of 12 years or more, with a 12 % chance, drops a seed on a random cell
   within three steps. The seed takes if the cell is dry-land fertile, empty, not a road or a mill,
   and passes a fertility roll.
3. **Fire.** Lightning starts a fire on a random tree about 0.4 % of years. A burning cell burns
   out the next year, becomes ash for 30 years, and sets light to each neighbouring tree with a
   35 % chance. Ash does not regrow until the countdown runs out.

The growth phase starts from a sparse scatter (about 8 % of fertile cells), so the forest
establishes over the first minutes and then fills to its crowding limit.

## Phase 2: management

At the switch, the land is divided into 24 stands by a Voronoi split of land cells around random
seed points. The first sawmill goes up on a river bank nearest the biggest stand, and three logging
crews start from there. Each year:

- **Wages** are paid for every crew (`WAGE` per crew per year).
- **Access.** A stand is accessible when a road or sawmill touches it.
- **Roads.** When no stand can be reached and no survey is running, the richest unreachable stand
  gets a road survey: a cheapest-path search from the road and mill network into the stand.
  Each step costs 1, plus 2 for a tree, 6 for rock, and 40 times the height change. Water is
  impassable. The surveyed path is built at `ROAD_PER_YEAR` cells a year, each at `ROAD_COST`.
  A road that cannot be paid for stalls until the cash arrives.
- **Choosing a stand.** An idle crew picks the accessible stand with the most mature timber
  (age 60 or more), discounted by its distance from the nearest sawmill. Only one crew works a
  stand at a time.
- **Felling.** A crew on site fells up to four of the oldest mature trees a year. The felled cells
  queue for replanting, and their logs go into the pending pile. A stand is cut out when it has
  fewer than three mature trees left, and its crew moves on.
- **Sawmills.** A sawmill processes up to `MILL_RATE` logs a year, each sold at `PRICE`. When logs
  pile up past 40, a new sawmill is surveyed to a river bank (max four). A sawmill is a road
  source, so the network reaches it.
- **Replanting.** While the cash lasts, up to ten felled cells a year are replanted at
  `PLANT_COST` each. Otherwise the cut land regrows from seed.

Trees on a road or sawmill cell are removed, and felling is free, so a crew keeps cutting even
when cash runs low. Income then comes back from the sawmills.

## What is on screen

- **Map.** Water, rock and ground (fertility shades the ground); trees coloured from young to old
  and sized by age; stumps, ash and flames; roads and sawmills; the stand boundaries (phase 2);
  crews as yellow discs moving between stands and the mill.
- **Panel.** The phase and year; trees, canopy, health (stocking, reduced by crowding, from a
  fertility-based potential); mean age; burned trees; an age structure histogram in five classes
  (0-20, 21-40, 41-60, 61-80, 81+); in phase 2 the felling, the pending logs, sawmills, roads,
  replanting, cash and revenue, and crews at work; and a short event log.
- **HUD** (`--hud`). Phase, year, trees, health and the seed.

## Notes and limits

- Logs are pooled, not routed along the roads. A sawmill's capacity is what limits the throughput.
- Stands are fixed Voronoi cells and do not follow the terrain.
- Health is an index, not a measurement. Its scale is set by the fertility potential, so a value
  near 100 is not a biological claim.
- A stand that cannot be reached is retried after 40 years; a sawmill site is retried after 60.
