//! Every placeholder assumption in one file. These values are not sourced (or only partly
//! sourced), so results that depend on them are not calibrated. Each name is re-exported from
//! `constants.rs` or `light.rs`; change the value there, and read the status here.
//!
//! Status: PLACEHOLDER = chosen, not sourced; OPEN = source needed; CHOICE = a modelling decision.
//! Keep this list in step when a placeholder is added, sourced or removed.

pub use crate::constants::{
    AGE_TOL_PER_YEAR, AGE_TOL_START_YR, BACKGROUND_MORT_PER_YEAR, BAL_CLASS_OFFSET_IN,
    CR_LOSS_PER_YEAR, CR_MIN_PCT, CW_LIGHT_GAIN, CW_MULT_MAX, CW_MULT_MIN, DD_ONSET_RD,
    DD_RATE_PER_YEAR, ESTABLISH_MIN_LIGHT, FALLBACK_CROWN_WIDTH_PER_DBH, GERM_HALF_LIGHT, GERM_MAX,
    GRID_BA_COUNT, GRID_BA_MIN, GRID_BA_STEP, GRID_SI_COUNT, GRID_SI_MIN, GRID_SI_STEP,
    HOPKINS_INDEX, K_EVERGREEN, LEAF_ON_FRACTION, LIGHT_DEATH_PER_YEAR, LIGHT_REQ_PER_CROWN_FT,
    MWT_PLACEHOLDER, SEED_LOCAL_WEIGHT, SEED_RAIN_PER_ACRE_YR, SEEDLING_DBH_IN, SEEDLING_HT_FT,
    SEEDLING_SURVIVAL, SHADE_EXPONENT, SHADE_REQ_BASE, SITE_INDEX_BASE, VIGOR_CROWN_LIMIT,
    VIGOR_GAIN_PER_YEAR, VIGOR_L_CRIT, K_PER_M_EVERGREEN,
};
pub use crate::light::{LATITUDE_DEG, LEAF_ON_MONTHS, SUMMER_SUN_ALT_DEG, SUMMER_SUN_AZ_DEG};

/// Each placeholder by name, with its status and what it needs.
pub const REGISTRY: &[(&str, &str, &str)] = &[
    ("SITE_INDEX_BASE", "PLACEHOLDER", "one site index for all stands; site classes not mapped"),
    ("BAL_CLASS_OFFSET_IN", "PLACEHOLDER", "BAL class offset, range 0-2 in"),
    ("HOPKINS_INDEX", "PLACEHOLDER", "not used in growth yet"),
    ("MWT_PLACEHOLDER", "OPEN", "per-species shade modifier MWT not extracted; all 0"),
    ("LATITUDE_DEG", "PLACEHOLDER", "45 N; the island's latitude is not chosen"),
    ("LEAF_ON_MONTHS", "PLACEHOLDER", "May to September leaf-on window"),
    ("LEAF_ON_FRACTION", "PLACEHOLDER", "leaf-on fraction of the year, range 0.33-0.44"),
    ("SUMMER_SUN_ALT_DEG", "CHOICE", "summer sun altitude; the viewer brief asks for 60"),
    ("SUMMER_SUN_AZ_DEG", "PLACEHOLDER", "azimuths sampled across the summer day"),
    ("K_EVERGREEN", "PLACEHOLDER", "evergreen light extinction, range 0.5-1.0"),
    ("K_PER_M_EVERGREEN", "PLACEHOLDER", "sphere model extinction per metre of crown"),
    ("SHADE_EXPONENT", "PLACEHOLDER", "per-species shade-response exponent, rank-based"),
    ("SHADE_REQ_BASE", "PLACEHOLDER", "light requirement by shade class"),
    ("LIGHT_REQ_PER_CROWN_FT", "PLACEHOLDER", "extra light per foot of crown width"),
    ("LIGHT_DEATH_PER_YEAR", "PLACEHOLDER", "death rate when below light requirement"),
    ("DD_ONSET_RD", "PLACEHOLDER", "density-driven mortality onset, relative density"),
    ("DD_RATE_PER_YEAR", "PLACEHOLDER", "extra mortality at full relative density"),
    ("AGE_TOL_START_YR", "PLACEHOLDER", "age after which shade tolerance falls"),
    ("AGE_TOL_PER_YEAR", "PLACEHOLDER", "extra mortality per year past the age"),
    ("BACKGROUND_MORT_PER_YEAR", "PLACEHOLDER", "background annual mortality"),
    ("SEED_RAIN_PER_ACRE_YR", "PLACEHOLDER", "seed supply per acre per year (Python file has 200)"),
    ("SEED_LOCAL_WEIGHT", "PLACEHOLDER", "share of seed from the stand's own trees"),
    ("GERM_MAX", "PLACEHOLDER", "germination at full light (Python file has 0.30)"),
    ("GERM_HALF_LIGHT", "PLACEHOLDER", "light for half germination (Python file has 0.20)"),
    ("SEEDLING_SURVIVAL", "PLACEHOLDER", "seedling survival per cycle (Python file has 0.10)"),
    ("ESTABLISH_MIN_LIGHT", "PLACEHOLDER", "light a new seedling needs to survive"),
    ("SEEDLING_DBH_IN", "PLACEHOLDER", "seedling entry DBH"),
    ("SEEDLING_HT_FT", "PLACEHOLDER", "seedling entry height"),
    ("FALLBACK_CROWN_WIDTH_PER_DBH", "PLACEHOLDER", "crown width for species without a row"),
    ("VIGOR_GAIN_PER_YEAR", "PLACEHOLDER", "vigor change per unit of light"),
    ("VIGOR_L_CRIT", "PLACEHOLDER", "light below which vigor falls"),
    ("VIGOR_CROWN_LIMIT", "PLACEHOLDER", "vigor below which crown ratio falls"),
    ("CR_LOSS_PER_YEAR", "PLACEHOLDER", "crown ratio loss per year at zero vigor"),
    ("CR_MIN_PCT", "PLACEHOLDER", "smallest crown ratio a shaded tree keeps"),
    ("CW_LIGHT_GAIN", "PLACEHOLDER", "crown width response to light"),
    ("CW_MULT_MIN", "PLACEHOLDER", "crown width multiplier floor"),
    ("CW_MULT_MAX", "PLACEHOLDER", "crown width multiplier cap"),
    ("GRID_BA_MIN", "PLACEHOLDER", "run grid: first basal-area target"),
    ("GRID_BA_STEP", "PLACEHOLDER", "run grid: basal-area step"),
    ("GRID_BA_COUNT", "PLACEHOLDER", "run grid: basal-area steps"),
    ("GRID_SI_MIN", "PLACEHOLDER", "run grid: first site index"),
    ("GRID_SI_STEP", "PLACEHOLDER", "run grid: site index step"),
    ("GRID_SI_COUNT", "PLACEHOLDER", "run grid: site index steps"),
];
