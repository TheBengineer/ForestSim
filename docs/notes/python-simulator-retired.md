# Retired: the Python simulator

The files `tools/ne_constants.py`, `tools/ne_stand_generator.py` and `tools/ne_stand_sim.py` were
replaced by the Rust engine in `tools/ne-engine`, which compiles to the browser. Nothing builds or
runs them now. The viewer's packing and build scripts (`tools/viewer/*.py`) are still Python and stay.

**Last commit containing the files: `af0531c`.** To read or run them again:

```bash
git show af0531c:tools/ne_constants.py
git checkout af0531c -- tools/ne_stand_sim.py tools/ne_stand_generator.py tools/ne_constants.py
```

## Values at retirement

Output of `python3 tools/ne_constants.py` at `af0531c`: every constant whose status is placeholder,
choice or open.

```
GENERATOR  block_acres              choice       10  whole-tree rounding is spread over the block
GENERATOR  target_ba                choice       65.0  
GENERATOR  q_factor                 choice       1.5  reverse-J per 2-in class; the guide's sigmoid shape is the alternative
GENERATOR  class_width_in           choice       2  
GENERATOR  min_dbh_in               choice       3.0  FVS-NE blend below 3 in not implemented
GENERATOR  mix_default              choice       {'SM': 0.35, 'YB': 0.15, 'AB': 0.15, 'RM': 0.1, 'EH': 0.1, 'WA': 0.05, 'WP': 0.05, 'RS': 0.05}  basal-area shares; one shared diameter distribution
GENERATOR  hopkins_index            placeholder  0.0  crown width uses HI; set from island elevation and latitude later
LIGHT      k_evergreen              placeholder  0.75  test sensitivity over the range; do not treat as sourced
LIGHT      shade_response_curve     open         None  use FVS-NE MWT/GMOD or a rank placeholder; see research notes sec. 3
LIGHT      leaf_on_dates            open         None  phenology table in ne-forest-response-model.md, not yet transcribed
SIM        years                    choice       50  
SIM        light_layer_on           choice       False  
SIM        mwt_replaces_light       open         None  
SIM        species_set              choice       '12 guide species'  
GROWTH     BAL_CLASS_OFFSET_IN      placeholder  0  
GROWTH     GROWTH_CYCLE_YEARS       choice       10  
GROWTH     SITE_INDEX_BASE          placeholder  60.0  site classes do not yet map to site index; needed before growth runs
CROWN      CROWN_RATIO_UNITS        inferred     'inferred ft2/ac (BA) and in (DBH)'  text does not state the units; confirm
CROWN      CROWN_WIDTH_SUSPECT      open         ['YB']  YB gives 53 ft at 16 in; likely a column misalignment
MORTALITY  MORT_MWT_SHADE           open         {}  needed for the mortality formula; also the light-layer replacement question
MORTALITY  DD_ONSET_RD              placeholder  0.55  density-dependent mortality starts above this RD
MORTALITY  DD_RATE_PER_YEAR         placeholder  0.1  
MORTALITY  BACKGROUND_MORT_PER_YEAR placeholder  0.002  
ESTABLISHMENT SEED_RAIN_PER_ACRE_YR    placeholder  200.0  sets how fast a pasture fills
ESTABLISHMENT GERM_MAX                 placeholder  0.3  one value for all species; species differ in practice
ESTABLISHMENT GERM_HALF_LIGHT          placeholder  0.2  forest-floor light is a crown-cover proxy; heat is not modelled apart from it
ESTABLISHMENT SEEDLING_SURVIVAL        placeholder  0.1  
ESTABLISHMENT SEEDLING_DBH_IN          placeholder  0.5  
ESTABLISHMENT SEEDLING_HT_FT           placeholder  1.5
```

## Where the Python values differ from the Rust engine

These were found while consolidating placeholders. The Rust values are the ones the browser uses.

- `SEED_RAIN_PER_ACRE_YR`: Python 200, Rust 1400.
- `GERM_MAX`: Python 0.30, Rust 1.00.
- `GERM_HALF_LIGHT`: Python 0.20, Rust 0.01.
- `SEEDLING_SURVIVAL`: Python 0.10, Rust 1.00.

The parity test (`tools/ne-engine/tests/parity.rs`) keeps the Python golden numbers as literals, so it
needs no Python to run.
