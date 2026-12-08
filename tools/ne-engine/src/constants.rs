//! Constants, copied from `tools/ne_constants.py` and `tools/ne_stand_generator.py`.
//! Keep in step with those files; a change there is a change here.

pub const ACRES: f64 = 10.0; // generator block, choice
pub const BA_PER_IN2: f64 = 0.005454154; // ft2 per in2 of DBH
pub const SAWTIMBER_MIN_DBH: f64 = 10.5; // sourced, USDA NRS-132 Table 5
pub const Q_FACTOR: f64 = 1.5; // choice (reverse-J per 2-in class)
pub const CLASS_MIDPOINTS: [f64; 10] = [4.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0];

pub const GMOD_FLOOR: f64 = 0.5; // sourced FVS-NE sec. 4.7.1
pub const POTBAG_FACTOR: f64 = 0.7; // sourced FVS-NE sec. 4.7.1
pub const PHMOD_FACTOR: f64 = 0.8; // sourced FVS-NE sec. 4.7.2
pub const BAL_CLASS_OFFSET_IN: f64 = 0.0; // placeholder (range 0-2)
pub const SITE_INDEX_BASE: f64 = 60.0; // placeholder
pub const CYCLE_YEARS: u32 = 10; // choice
pub const CR_CHANGE_CAP_PER_YEAR: f64 = 1.0; // percentage points per year, sec. 4.3.2
pub const HOPKINS_INDEX: f64 = 0.0; // placeholder

// Mortality (FVS-NE sec. 5.0). MR = 0.84525 - 0.01074 RELHT + 0.0000002 RELHT^3;
// MORT = MR * (1 - MWT) * 0.1. MWT per species is NOT sourced (placeholder, 0 = no shade
// tolerance modifier). The scale 0.1 and MR form are as recorded in the research notes; at
// MWT 0 they give about 8% per year for every tree, which looks too high. Verify before use.
pub const MORT_MR: (f64, f64, f64) = (0.84525, -0.01074, 0.0000002);
pub const MORT_SCALE: f64 = 0.1;
pub const MWT_PLACEHOLDER: [f64; 8] = [0.0; 8];

/// Height-diameter equation form.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HtEq {
    /// Curtis-Arney: HT = 4.5 + P2 exp(-P3 DBH^P4)
    CurtisArney { p2: f64, p3: f64, p4: f64 },
    /// Wykoff: HT = 4.5 + exp(B1 + B2/(DBH+1))
    Wykoff { b1: f64, b2: f64 },
}

#[derive(Clone, Copy, Debug)]
pub struct Species {
    pub code: &'static str,
    pub ht: HtEq,
    /// Diameter growth B1, B2, B3 (FVS-NE Table 4.7.1.1; text extract, verify against PDF).
    pub dg: (f64, f64, f64),
    /// Height growth b1..b5 (Carmean; b6 = 0). Table 4.7.2.1; text extract.
    pub hg: (f64, f64, f64, f64, f64),
    /// Crown-ratio coefficients b1..b4 (Table 4.3.1.1 group row); units of BA/DBH inferred.
    pub cr: Option<(f64, f64, f64, f64)>,
    /// Crown-width coefficients a1..a5 (source 01; Table 4.4.1). YB row suspect.
    pub cw: Option<(f64, f64, f64, f64, f64)>,
}

/// Species in the generator's default mix, in parse order.
pub const SPECIES: [Species; 8] = [
    Species {
        code: "SM",
        ht: HtEq::CurtisArney { p2: 209.8555, p3: 2.9528, p4: -0.3679 },
        dg: (0.0007439, 0.0706905, 0.016240),
        hg: (3.3721, 0.8407, -0.0150, 2.6208, -0.2661),
        cr: Some((4.180, 0.0025, 1.410, -0.5120)),
        cw: Some((4.9399, 1.0727, 0.0, 0.1096, 0.0493)),
    },
    Species {
        code: "YB",
        ht: HtEq::Wykoff { b1: 4.4388, b2: -4.0872 },
        dg: (0.0006668, 0.0768212, 0.019046),
        hg: (2.2835, 0.9794, -0.0054, 0.5819, -0.0281),
        cr: Some((4.180, 0.0025, 1.410, -0.5120)),
        cw: Some((-1.1151, 2.2888, 0.0493, 0.0985, 0.0396)),
    },
    Species {
        code: "AB",
        ht: HtEq::Wykoff { b1: 4.4772, b2: -4.7206 },
        dg: (0.0006911, 0.0730441, 0.013029),
        hg: (29.7300, 0.3631, -0.0127, 16.7616, -0.6804),
        cr: Some((6.210, 0.0073, 9.990, -0.0100)),
        cw: Some((3.9361, 1.1500, 0.0, 0.1237, 0.0691)),
    },
    Species {
        code: "RM",
        ht: HtEq::Wykoff { b1: 4.3379, b2: -3.8214 },
        dg: (0.0007906, 0.0651982, 0.016191),
        hg: (2.9435, 0.9132, -0.0141, 1.6580, -0.1095),
        cr: Some((3.400, 0.0066, 2.870, -0.4340)),
        cw: Some((2.7563, 1.4212, 0.0143, 0.0993, 0.0276)),
    },
    Species {
        code: "WA",
        ht: HtEq::Wykoff { b1: 4.5959, b2: -6.4497 },
        dg: (0.0008992, 0.0925395, 0.015004),
        hg: (1.5768, 0.9978, -0.0156, 0.6705, 0.0182),
        cr: Some((3.733, 0.0040, 3.632, -0.0412)),
        cw: Some((1.7625, 1.3413, 0.0, 0.0957, 0.0)),
    },
    Species {
        code: "EH",
        ht: HtEq::CurtisArney { p2: 266.4562, p3: 3.9931, p4: -0.3860 },
        dg: (0.0008737, 0.0940538, 0.009149),
        hg: (2.1493, 0.9979, -0.0175, 1.4086, -0.0008),
        cr: Some((5.710, 0.0077, 2.290, -0.2530)),
        cw: Some((6.1924, 1.4491, -0.0178, 0.0341, 0.0)),
    },
    Species {
        code: "WP",
        ht: HtEq::CurtisArney { p2: 2108.8442, p3: 5.6595, p4: -0.1856 },
        dg: (0.0011303, 0.0934796, 0.015496),
        hg: (3.2425, 0.7980, -0.0435, 52.0549, -0.7064),
        cr: Some((6.640, 0.0135, 3.200, -0.0518)),
        cw: Some((0.3914, 0.9923, 0.0, 0.1080, 0.0)),
    },
    Species {
        code: "RS",
        ht: HtEq::CurtisArney { p2: 2163.9468, p3: 6.2688, p4: -0.2161 },
        dg: (0.0008236, 0.0549439, 0.011942),
        hg: (1.3307, 1.0442, -0.0496, 3.5829, 0.0945),
        cr: Some((5.540, 0.0072, 4.200, -0.0530)),
        cw: None,
    },
];

/// Generator default mix as basal-area shares, same order as `SPECIES`.
pub const MIX_DEFAULT: [f64; 8] = [0.35, 0.15, 0.15, 0.10, 0.05, 0.10, 0.05, 0.05];

// ---------------------------------------------------------------- light layer (off by default)
// Crown geometry (Beaudet et al. 2002, sourced): crown depth = 0.45 * height (m); crown radius =
// 0.1 * DBH (cm -> m). Units as recorded in the notes; confirm against the paper.
pub const CROWN_DEPTH_COEF: f64 = 0.45;
pub const CROWN_RADIUS_COEF: f64 = 0.1;
/// Extinction per unit of crown overlap (Beer-Lambert on plan cover), leaf-on deciduous.
/// Sourced as LAI extinction (Vose et al. 1995, 0.53-0.67); applied here to cover, which is a
/// modelling choice (placeholder in its use). Range 0.53-0.67.
pub const K_DECIDUOUS: f64 = 0.55;
/// Evergreen extinction: placeholder, no source found. Range 0.5-1.0.
pub const K_EVERGREEN: f64 = 0.75;
/// Leaf-on fraction of the year for deciduous species: placeholder (about 153 days; the notes
/// give a 122-160 day proxy). Range 0.33-0.44.
pub const LEAF_ON_FRACTION: f64 = 0.42;

/// Evergreen flag per `SPECIES` index (eastern hemlock, white pine, red spruce).
pub const EVERGREEN: [bool; 8] = [false, false, false, false, false, true, true, true];

/// Shade-response exponent per `SPECIES` index: growth multiplier = relative light ^ exponent.
/// PLACEHOLDER, rank-based from NRS-132 Table 1 shade classes: very tolerant (beech, hemlock)
/// 0.5; tolerant (sugar maple, red spruce) 0.75; intermediate (birch, red maple, ash, white pine)
/// 1.0. No numeric curve is sourced.
pub const SHADE_EXPONENT: [f64; 8] = [0.75, 1.0, 0.5, 1.0, 1.0, 0.5, 1.0, 0.75];

// Sphere (crown-envelope ray) model, CPU. Extinction per metre of crown path, placeholder:
// the sun-mode value per crown (0.55 deciduous, 0.75 evergreen) divided by a typical crown
// diameter of about 6 m. Not sourced.
pub const K_PER_M_DECIDUOUS: f64 = 0.55 / 6.0;
pub const K_PER_M_EVERGREEN: f64 = 0.75 / 6.0;

// ---------------------------------------------------- density, mortality and establishment
// All PLACEHOLDERS unless stated. Mirrored in tools/ne_constants.py (MORTALITY, ESTABLISHMENT).
/// Reineke stand density index: SDI = TPA * (QMD / 10 in)^exponent.
/// SOURCED: Solomon & Zhang (2000), GTR NC-212, eq. [4] for mixed hardwoods in New England:
/// ln(QMD) = 6.08 - 0.66 ln(TPA). Its slope gives the exponent 1/0.66 = 1.515.
pub const SDI_EXPONENT: f64 = 1.515;
pub const SDI_REF_DBH_IN: f64 = 10.0;
/// Maximum SDI: TPA on the eq. [4] line at QMD 10 in, = exp((6.08 - ln 10) / 0.66) = 305.9.
/// Sourced (same paper). It is an upper boundary from plots that were self-thinning.
pub const SDI_MAX: f64 = 305.9;
/// Relative density (SDI / SDI_MAX) where density-driven mortality starts. Placeholder 0.55
/// (the usual self-thinning onset in the literature; not sourced here).
pub const DD_ONSET_RD: f64 = 0.55;
/// Extra annual mortality at full relative density (RD = 1). Placeholder.
pub const DD_RATE_PER_YEAR: f64 = 0.10;
/// Background annual mortality, present at any density. Placeholder.
pub const BACKGROUND_MORT_PER_YEAR: f64 = 0.002;

/// Seed supply per acre per year, from trees in the stand and in the surroundings within about
/// 200 yd (600 ft). PLACEHOLDER (sets how fast a pasture fills; not sourced).
pub const SEED_RAIN_PER_ACRE_YR: f64 = 1400.0;
/// Share of seed supply from the stand's own trees (by basal area); the rest comes from the
/// surroundings. PLACEHOLDER: 0.5, not sourced.
pub const SEED_LOCAL_WEIGHT: f64 = 0.5;
/// Share of the surrounding seed pool for each species: even across the 8 species, per the
/// user's observation that seed from every tree type nearby reaches the stand. Choice.
pub const SEED_NEIGHBOUR_SHARE: f64 = 1.0 / 8.0;
/// Germination at full forest-floor light, fraction of seeds. Placeholder.
pub const GERM_MAX: f64 = 1.00;
/// Forest-floor light at which germination is half its maximum. Placeholder.
pub const GERM_HALF_LIGHT: f64 = 0.20;
/// Fraction of germinated seedlings alive at the end of the cycle. Placeholder.
pub const SEEDLING_SURVIVAL: f64 = 1.00;
/// Entry size of a new seedling. Placeholder.
pub const SEEDLING_DBH_IN: f64 = 0.5;
pub const SEEDLING_HT_FT: f64 = 1.5;
/// Crown width for a tree without a crown-width row (red spruce), as ft per inch of DBH.
/// Placeholder; used only for forest-floor light.
pub const FALLBACK_CROWN_WIDTH_PER_DBH: f64 = 1.0;

// ---------------------------------------------------- shade, vigor, decline and snags
// All PLACEHOLDERS, not sourced. A tree's vigor (1 = healthy) follows its growth light each
// cycle. Shaded trees lose vigor, lose crown, then decline; a declining tree can die of disease;
// any tree can die outright. Dead trees stand as snags with no crown for one cycle, then fall.
/// Vigor change per year per unit of growth light above (+) or below (-) VIGOR_L_CRIT.
pub const VIGOR_GAIN_PER_YEAR: f64 = 0.05;
/// Growth light below which a tree loses vigor.
pub const VIGOR_L_CRIT: f64 = 0.35;
/// Below this vigor a tree loses crown ratio.
pub const VIGOR_CROWN_LIMIT: f64 = 0.6;
/// Crown ratio points lost per year at zero vigor, scaled by the deficit below VIGOR_CROWN_LIMIT.
pub const CR_LOSS_PER_YEAR: f64 = 1.0;
/// Smallest crown ratio a shaded tree keeps, percent.
pub const CR_MIN_PCT: f64 = 5.0;
/// Below this vigor a tree is declining and disease can kill it.
pub const VIGOR_DECLINE: f64 = 0.3;
/// Annual death chance from disease at zero vigor, scaled by the deficit below VIGOR_DECLINE.
pub const DISEASE_RATE_PER_YEAR: f64 = 0.15;
/// Annual outright death chance at any vigor (windthrow, injury).
pub const BACKGROUND_OUTRIGHT_PER_YEAR: f64 = 0.002;
