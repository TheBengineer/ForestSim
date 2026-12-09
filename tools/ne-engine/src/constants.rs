//! Constants, copied from `docs/notes/python-simulator-retired.md` and `docs/notes/python-simulator-retired.md`.
//! Keep in step with those files; a change there is a change here.

pub const ACRES: f64 = 1.0; // generator block, choice (1 acre: the simulation page; was 10)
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
/// Years per simulation step. Mortality, establishment and growth run each year, so strong trees
/// and weak trees get a chance every year. Output (summaries and tree logs) stays at CYCLE_YEARS.
pub const SIM_STEP_YEARS: u32 = 1;
pub const CR_CHANGE_CAP_PER_YEAR: f64 = 1.0; // percentage points per year, sec. 4.3.2
pub const HOPKINS_INDEX: f64 = 0.0; // placeholder

// Mortality (FVS-NE sec. 5.0). MR = 0.84525 - 0.01074 RELHT + 0.0000002 RELHT^3;
// MORT = MR * (1 - MWT) * 0.1. MWT per species is NOT sourced (placeholder, 0 = no shade
// tolerance modifier). The scale 0.1 and MR form are as recorded in the research notes; at
// MWT 0 they give about 8% per year for every tree, which looks too high. Verify before use.
pub const MORT_MR: (f64, f64, f64) = (0.84525, -0.01074, 0.0000002);
pub const MORT_SCALE: f64 = 0.1;
pub const MWT_PLACEHOLDER: [f64; N_SPECIES] = [0.0; N_SPECIES];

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
    /// Common name, written to species.csv for the viewer.
    pub name: &'static str,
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

/// Number of species in `SPECIES`. Every per-species array is sized with this.
pub const N_SPECIES: usize = 21;

/// Species in the generator's default mix, in parse order.
pub const SPECIES: [Species; N_SPECIES] = [
    Species {
        code: "SM",
        name: "sugar maple",
        ht: HtEq::CurtisArney { p2: 209.8555, p3: 2.9528, p4: -0.3679 },
        dg: (0.0007439, 0.0706905, 0.016240),
        hg: (3.3721, 0.8407, -0.0150, 2.6208, -0.2661),
        cr: Some((4.180, 0.0025, 1.410, -0.5120)),
        cw: Some((4.9399, 1.0727, 0.0, 0.1096, 0.0493)),
    },
    Species {
        code: "YB",
        name: "yellow birch",
        ht: HtEq::Wykoff { b1: 4.4388, b2: -4.0872 },
        dg: (0.0006668, 0.0768212, 0.019046),
        hg: (2.2835, 0.9794, -0.0054, 0.5819, -0.0281),
        cr: Some((4.180, 0.0025, 1.410, -0.5120)),
        cw: Some((-1.1151, 2.2888, 0.0493, 0.0985, 0.0396)),
    },
    Species {
        code: "AB",
        name: "American beech",
        ht: HtEq::Wykoff { b1: 4.4772, b2: -4.7206 },
        dg: (0.0006911, 0.0730441, 0.013029),
        hg: (29.7300, 0.3631, -0.0127, 16.7616, -0.6804),
        cr: Some((6.210, 0.0073, 9.990, -0.0100)),
        cw: Some((3.9361, 1.1500, 0.0, 0.1237, 0.0691)),
    },
    Species {
        code: "RM",
        name: "red maple",
        ht: HtEq::Wykoff { b1: 4.3379, b2: -3.8214 },
        dg: (0.0007906, 0.0651982, 0.016191),
        hg: (2.9435, 0.9132, -0.0141, 1.6580, -0.1095),
        cr: Some((3.400, 0.0066, 2.870, -0.4340)),
        cw: Some((2.7563, 1.4212, 0.0143, 0.0993, 0.0276)),
    },
    Species {
        code: "WA",
        name: "white ash",
        ht: HtEq::Wykoff { b1: 4.5959, b2: -6.4497 },
        dg: (0.0008992, 0.0925395, 0.015004),
        hg: (1.5768, 0.9978, -0.0156, 0.6705, 0.0182),
        cr: Some((3.733, 0.0040, 3.632, -0.0412)),
        cw: Some((1.7625, 1.3413, 0.0, 0.0957, 0.0)),
    },
    Species {
        code: "EH",
        name: "eastern hemlock",
        ht: HtEq::CurtisArney { p2: 266.4562, p3: 3.9931, p4: -0.3860 },
        dg: (0.0008737, 0.0940538, 0.009149),
        hg: (2.1493, 0.9979, -0.0175, 1.4086, -0.0008),
        cr: Some((5.710, 0.0077, 2.290, -0.2530)),
        cw: Some((6.1924, 1.4491, -0.0178, 0.0341, 0.0)),
    },
    Species {
        code: "WP",
        name: "eastern white pine",
        ht: HtEq::CurtisArney { p2: 2108.8442, p3: 5.6595, p4: -0.1856 },
        dg: (0.0011303, 0.0934796, 0.015496),
        hg: (3.2425, 0.7980, -0.0435, 52.0549, -0.7064),
        cr: Some((6.640, 0.0135, 3.200, -0.0518)),
        cw: Some((0.3914, 0.9923, 0.0, 0.1080, 0.0)),
    },
    Species {
        code: "RS",
        name: "red spruce",
        ht: HtEq::CurtisArney { p2: 2163.9468, p3: 6.2688, p4: -0.2161 },
        dg: (0.0008236, 0.0549439, 0.011942),
        hg: (1.3307, 1.0442, -0.0496, 3.5829, 0.0945),
        cr: Some((5.540, 0.0072, 4.200, -0.0530)),
        cw: None,
    },
    // Northern red oak (QURU). Crown ratio: FVS-NE group 25 row (sourced, ne-stand-generator-plan).
    // Height-diameter, diameter and height growth, and crown width are PLACEHOLDERS borrowed from
    // red maple (intermediate shade, same Wykoff form): the red oak FVS-NE coefficients are not
    // in the repo or the search results. Replace them when the FVS-NE tables are extracted.
    Species {
        code: "RO",
        name: "red oak",
        ht: HtEq::Wykoff { b1: 4.3379, b2: -3.8214 },
        dg: (0.0007906, 0.0651982, 0.016191),
        hg: (2.9435, 0.9132, -0.0141, 1.6580, -0.1095),
        cr: Some((5.840, 0.0082, 3.260, -0.0490)),
        cw: Some((2.7563, 1.4212, 0.0143, 0.0993, 0.0276)),
    },
    // Black cherry (BC), FVS group 21. Growth/height/crown width borrowed from white ash.
    Species {
        code: "BC",
        name: "black cherry",
        ht: HtEq::Wykoff { b1: 4.5959, b2: -6.4497 },
        dg: (0.0008992, 0.0925395, 0.015004),
        hg: (1.5768, 0.9978, -0.0156, 0.6705, 0.0182),
        cr: Some((3.733, 0.0040, 3.632, -0.0412)),
        cw: Some((1.7625, 1.3413, 0.0, 0.0957, 0.0)),
    },
    // Yellow-poplar (YP), FVS group 18/19. Height-diameter from the Python generator; growth borrowed from white ash.
    Species {
        code: "YP",
        name: "yellow-poplar",
        ht: HtEq::CurtisArney { p2: 625.7697, p3: 3.8732, p4: -0.2335 },
        dg: (0.0008992, 0.0925395, 0.015004),
        hg: (1.5768, 0.9978, -0.0156, 0.6705, 0.0182),
        cr: Some((3.733, 0.0040, 3.632, -0.0412)),
        cw: Some((3.3543, 1.1627, 0.0, 0.0857, 0.0)),
    },
    // White oak (WO), FVS group 22. Growth/height/crown width borrowed from red oak.
    Species {
        code: "WO",
        name: "white oak",
        ht: HtEq::Wykoff { b1: 4.3379, b2: -3.8214 },
        dg: (0.0007906, 0.0651982, 0.016191),
        hg: (2.9435, 0.9132, -0.0141, 1.6580, -0.1095),
        cr: Some((4.110, 0.0054, 1.650, -0.1100)),
        cw: Some((2.7563, 1.4212, 0.0143, 0.0993, 0.0276)),
    },
    // Black oak (BO), FVS group 26. Growth/height/crown width borrowed from red oak.
    Species {
        code: "BO",
        name: "black oak",
        ht: HtEq::Wykoff { b1: 4.3379, b2: -3.8214 },
        dg: (0.0007906, 0.0651982, 0.016191),
        hg: (2.9435, 0.9132, -0.0141, 1.6580, -0.1095),
        cr: Some((4.200, 0.0016, 2.760, -0.0250)),
        cw: Some((2.7563, 1.4212, 0.0143, 0.0993, 0.0276)),
    },
    // Paper birch (PB), FVS group 15. Growth/height/crown width borrowed from red maple.
    Species {
        code: "PB",
        name: "paper birch",
        ht: HtEq::Wykoff { b1: 4.3379, b2: -3.8214 },
        dg: (0.0007906, 0.0651982, 0.016191),
        hg: (2.9435, 0.9132, -0.0141, 1.6580, -0.1095),
        cr: Some((5.000, 0.0066, 4.920, -0.0263)),
        cw: Some((2.7563, 1.4212, 0.0143, 0.0993, 0.0276)),
    },
    // Bigtooth aspen (BT), FVS group 20. Growth/height/crown width borrowed from red maple.
    Species {
        code: "BT",
        name: "bigtooth aspen",
        ht: HtEq::Wykoff { b1: 4.3379, b2: -3.8214 },
        dg: (0.0007906, 0.0651982, 0.016191),
        hg: (2.9435, 0.9132, -0.0141, 1.6580, -0.1095),
        cr: Some((4.500, 0.0032, 0.795, -0.1050)),
        cw: Some((2.7563, 1.4212, 0.0143, 0.0993, 0.0276)),
    },
    // Hickory (HI), FVS group 16. Growth/height/crown width borrowed from red oak.
    Species {
        code: "HI",
        name: "hickory",
        ht: HtEq::Wykoff { b1: 4.3379, b2: -3.8214 },
        dg: (0.0007906, 0.0651982, 0.016191),
        hg: (2.9435, 0.9132, -0.0141, 1.6580, -0.1095),
        cr: Some((4.000, 0.0024, -2.830, 0.0210)),
        cw: Some((2.7563, 1.4212, 0.0143, 0.0993, 0.0276)),
    },
    // Basswood (BW), FVS group 27/28. Growth/crown width borrowed from sugar maple; height from yellow birch.
    Species {
        code: "BW",
        name: "basswood",
        ht: HtEq::Wykoff { b1: 4.4388, b2: -4.0872 },
        dg: (0.0007439, 0.0706905, 0.016240),
        hg: (3.3721, 0.8407, -0.0150, 2.6208, -0.2661),
        cr: Some((4.000, 0.0024, -2.830, 0.0210)),
        cw: Some((4.9399, 1.0727, 0.0, 0.1096, 0.0493)),
    },
    // Balsam fir (BF), FVS group 1. Growth borrowed from red spruce; no crown width.
    Species {
        code: "BF",
        name: "balsam fir",
        ht: HtEq::CurtisArney { p2: 2163.9468, p3: 6.2688, p4: -0.2161 },
        dg: (0.0008236, 0.0549439, 0.011942),
        hg: (1.3307, 1.0442, -0.0496, 3.5829, 0.0945),
        cr: Some((5.630, 0.0047, 3.523, -0.0689)),
        cw: None,
    },
    // Tamarack (TA), FVS group 2. Growth borrowed from red spruce; no crown width.
    Species {
        code: "TA",
        name: "tamarack",
        ht: HtEq::CurtisArney { p2: 2163.9468, p3: 6.2688, p4: -0.2161 },
        dg: (0.0008236, 0.0549439, 0.011942),
        hg: (1.3307, 1.0442, -0.0496, 3.5829, 0.0945),
        cr: Some((6.000, 0.0053, 0.431, -0.0012)),
        cw: None,
    },
    // White spruce (WS), FVS group 3. Growth borrowed from red spruce; no crown width.
    Species {
        code: "WS",
        name: "white spruce",
        ht: HtEq::CurtisArney { p2: 2163.9468, p3: 6.2688, p4: -0.2161 },
        dg: (0.0008236, 0.0549439, 0.011942),
        hg: (1.3307, 1.0442, -0.0496, 3.5829, 0.0945),
        cr: Some((7.840, 0.0057, 1.272, -0.1420)),
        cw: None,
    },
    // Red pine (RN), FVS group 4/5 row. Growth/height/crown width borrowed from white pine.
    Species {
        code: "RN",
        name: "red pine",
        ht: HtEq::CurtisArney { p2: 2108.8442, p3: 5.6595, p4: -0.1856 },
        dg: (0.0011303, 0.0934796, 0.015496),
        hg: (3.2425, 0.7980, -0.0435, 52.0549, -0.7064),
        cr: Some((5.540, 0.0072, 4.200, -0.0530)),
        cw: Some((0.3914, 0.9923, 0.0, 0.1080, 0.0)),
    },
];

/// Species metadata for the viewer (species.csv): code, name, evergreen flag, shade exponent.
pub fn species_csv() -> String {
    let mut out = String::from("code,name,evergreen,shade_exponent\n");
    for (i, sp) in SPECIES.iter().enumerate() {
        out.push_str(&format!("{},{},{},{}\n", sp.code, sp.name, EVERGREEN[i] as u8, SHADE_EXPONENT[i]));
    }
    out
}

/// Generator default mix as basal-area shares, same order as `SPECIES`.
pub const MIX_DEFAULT: [f64; N_SPECIES] = [
    0.234, 0.117, 0.117, 0.078, 0.039, 0.078, 0.039, 0.039, 0.039, // SM YB AB RM WA EH WP RS RO
    0.03, 0.02, 0.02, 0.01, 0.03, 0.01, 0.02, 0.02, 0.02, 0.01, 0.01, 0.01, // BC YP WO BO PB BT HI BW BF TA WS RN
];

// ---------------------------------------------------------------- run grid (batch / WASM setup)
// The stand grid the viewer and batch runs cycle through. PLACEHOLDER ranges: not sourced, chosen
// to span the New England stands the model is first tested on.
pub const GRID_BA_MIN: f64 = 60.0;   // ft2/ac, first basal-area target
pub const GRID_BA_STEP: f64 = 2.0;   // ft2/ac per step
pub const GRID_BA_COUNT: usize = 11; // 60..=80
pub const GRID_SI_MIN: f64 = 50.0;   // ft, first site index
pub const GRID_SI_STEP: f64 = 5.0;   // ft per step
pub const GRID_SI_COUNT: usize = 5;  // 50..=70

// ---------------------------------------------------------------- light layer (off by default)
// Placeholder latitude, solar hours and leaf-on window. Moved here from light.rs, which re-exports them.
/// Placeholder latitude (the plan's 45 N; the island's latitude is not chosen).
pub const LATITUDE_DEG: f64 = 45.0;
/// Solar hours sampled each day (local solar time).
pub const SUN_HOURS: [f64; 3] = [9.0, 12.0, 15.0];
/// Leaf-on months (May to September), a placeholder for the leaf-on window.
pub const LEAF_ON_MONTHS: [u32; 5] = [5, 6, 7, 8, 9];
/// Sun altitude for the summer light, degrees. New England midsummer noon is near 70; the
/// working value is 60, as the viewer's brief asks.
pub const SUMMER_SUN_ALT_DEG: f64 = 60.0;
/// Azimuths from due south sampled across the summer day, degrees (west positive).
pub const SUMMER_SUN_AZ_DEG: [f64; 3] = [-45.0, 0.0, 45.0];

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

/// Evergreen flag per `SPECIES` index (eastern hemlock, white pine, red spruce; red oak is deciduous).
pub const EVERGREEN: [bool; N_SPECIES] = [
    false, false, false, false, false, true, true, true, false, // SM YB AB RM WA EH WP RS RO
    false, false, false, false, false, false, false, false, true, false, true, true, // BC YP WO BO PB BT HI BW BF TA WS RN
];

/// Shade-response exponent per `SPECIES` index: growth multiplier = relative light ^ exponent.
/// PLACEHOLDER, rank-based from NRS-132 Table 1 shade classes: very tolerant (beech, hemlock)
/// 0.5; tolerant (sugar maple, red spruce) 0.75; intermediate (birch, red maple, ash, white pine)
/// 1.0. No numeric curve is sourced.
pub const SHADE_EXPONENT: [f64; N_SPECIES] = [
    0.75, 1.0, 0.5, 1.0, 1.0, 0.5, 1.0, 0.75, 1.0, // SM YB AB RM WA EH WP RS RO
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.75, 0.75, 1.0, 0.75, 1.0, // BC YP WO BO PB BT HI BW BF TA WS RN
];

// Sphere (crown-envelope ray) model, CPU. Extinction per metre of crown path, placeholder:
// the sun-mode value per crown (0.55 deciduous, 0.75 evergreen) divided by a typical crown
// diameter of about 6 m. Not sourced.
pub const K_PER_M_DECIDUOUS: f64 = 0.55 / 6.0;
pub const K_PER_M_EVERGREEN: f64 = 0.75 / 6.0;

// ---------------------------------------------------- density, mortality and establishment
// All PLACEHOLDERS unless stated. Mirrored in docs/notes/python-simulator-retired.md (MORTALITY, ESTABLISHMENT).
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
/// Shade tolerance falls with age: trees older than AGE_TOL_START_YR get a shade-mortality and
/// disease multiplier of 1 + AGE_TOL_PER_YEAR per year beyond it. Placeholder, not sourced.
pub const AGE_TOL_START_YR: f64 = 50.0;
pub const AGE_TOL_PER_YEAR: f64 = 0.08;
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
pub const SEED_NEIGHBOUR_SHARE: f64 = 1.0 / N_SPECIES as f64;
/// Germination at full forest-floor light, fraction of seeds. Placeholder.
pub const GERM_MAX: f64 = 1.00;
/// Forest-floor light at which germination is half its maximum. Placeholder.
pub const GERM_HALF_LIGHT: f64 = 0.01;
/// Fraction of germinated seedlings alive at the end of the cycle. Placeholder.
pub const SEEDLING_SURVIVAL: f64 = 1.00;
/// Entry size of a new seedling. Placeholder.
/// Light a new seedling must get at its spot, relative to full sun, or it dies before it is
/// saved. Checked right after germination (point light from the crowns above). PLACEHOLDER.
pub const ESTABLISH_MIN_LIGHT: f64 = 0.80;

pub const SEEDLING_DBH_IN: f64 = 0.5;
/// Seedlings enter at about 2 in tall. PLACEHOLDER, from the professor's description (4-6 in after
/// the first year or two).
pub const SEEDLING_HT_FT: f64 = 0.15;
/// Seedlings below this height grow slowly, at SEEDLING_SLOW_FT_PER_YR, whatever their light: the
/// first years are slow (4-6 in after 1-2 years, professor's description), then the curve takes
/// over. PLACEHOLDER, not sourced.
pub const SEEDLING_RELEASE_HT_FT: f64 = 0.5;
pub const SEEDLING_SLOW_FT_PER_YR: f64 = 0.15;
/// Young trees' height growth also responds to the light on their crown, up to this height; above
/// it the BAL modifier alone applies. Without it, BAL puts every seedling in a stand on the same
/// suppression (the stand's whole basal area is larger than a seedling). PLACEHOLDER.
pub const HT_LIGHT_FADE_FT: f64 = 15.0;
/// Crown width for a tree without a crown-width row (red spruce), as ft per inch of DBH.
/// Placeholder; used only for forest-floor light.
pub const FALLBACK_CROWN_WIDTH_PER_DBH: f64 = 1.0;

// ---------------------------------------------------- shade, vigor, decline and snags
// All PLACEHOLDERS, not sourced. A tree's vigor (1 = healthy) follows its growth light each
// cycle. Shaded trees lose vigor, lose crown, then decline; a declining tree can die of disease;
// any tree can die outright. Dead trees stand as snags with no crown for one cycle, then fall.
/// Vigor change per year per unit of growth light above (+) or below (-) VIGOR_L_CRIT.
pub const VIGOR_GAIN_PER_YEAR: f64 = 0.15;
/// Growth light below which a tree loses vigor.
pub const VIGOR_L_CRIT: f64 = 0.35;
/// Below this vigor a tree loses crown ratio.
pub const VIGOR_CROWN_LIMIT: f64 = 0.6;
/// Crown ratio points lost per year at zero vigor, scaled by the deficit below VIGOR_CROWN_LIMIT.
pub const CR_LOSS_PER_YEAR: f64 = 1.0;
/// Smallest crown ratio a shaded tree keeps, percent.
pub const CR_MIN_PCT: f64 = 5.0;


/// Shade classes (rows of `SHADE_MORT_PCT`): 0 very tolerant, 1 tolerant, 2 intermediate, 3 intolerant.
/// Per species, from the NRS-132 shade classes (see SHADE_EXPONENT).
/// Light requirement by shade class (rows of SHADE_MORT_PCT): the relative light a tree needs,
/// plus LIGHT_REQ_PER_CROWN_FT for each foot of crown width, since a wider crown needs more light.
/// A tree below its requirement dies at up to LIGHT_DEATH_PER_YEAR a year, scaled by the shortfall.
/// PLACEHOLDER: not sourced.
pub const SHADE_REQ_BASE: [f64; 4] = [0.05, 0.10, 0.20, 0.35];
pub const LIGHT_REQ_PER_CROWN_FT: f64 = 0.004;
pub const LIGHT_DEATH_PER_YEAR: f64 = 0.30;
/// Foliage mortality: a crown ratio below FOLIAGE_CR_CRIT (percent) adds annual death chance,
/// scaled by how far under it the crown is and by size (DBH over FOLIAGE_DBH_REF_IN, capped at 2).
/// Large trees need more foliage to run their stems, so the same short crown kills them sooner.
/// PLACEHOLDER: not sourced.
/// Crown width follows the light a tree gets: the allometric width times
/// (1 + CW_LIGHT_GAIN * (light - 0.5)), clamped to [CW_MULT_MIN, CW_MULT_MAX]. A lit crown spreads,
/// a shaded one shrinks. PLACEHOLDER: not sourced.
pub const CW_LIGHT_GAIN: f64 = 0.8;
pub const CW_MULT_MIN: f64 = 0.5;
pub const CW_MULT_MAX: f64 = 1.8;
pub const FOLIAGE_CR_CRIT: f64 = 30.0;
pub const FOLIAGE_MORT_PER_YEAR: f64 = 0.05;
pub const FOLIAGE_DBH_REF_IN: f64 = 10.0;

pub const SHADE_CLASS: [usize; N_SPECIES] = [
    1, 2, 0, 2, 2, 0, 2, 1, 2, // SM YB AB RM WA EH WP RS RO
    2, 2, 2, 2, 3, 3, 2, 1, 1, 2, 1, 2, // BC YP WO BO PB BT HI BW BF TA WS RN (see the table below)
];
/// Annual mortality, in percent, by relative light at 0, 10, ..., 100 percent, per shade class.
/// PLACEHOLDER shape: tolerant classes die less in shade and more in full light; intolerant classes
/// die most in shade. Not sourced; tune against the viewer and the literature.
pub const SHADE_MORT_PCT: [[f64; 11]; 4] = [
    [20.000, 16.000, 10.000, 6.000, 4.000, 2.000, 0.000, 0.000, 0.000, 0.000, 0.000],
    [30.000, 24.000, 20.000, 16.000, 10.000, 6.000, 4.000, 0.000, 0.000, 0.000, 0.000],
    [50.000, 44.000, 40.000, 32.000, 24.000, 16.000, 10.000, 4.000, 0.000, 0.000, 0.000],
    [80.000, 70.000, 60.000, 50.000, 40.000, 24.000, 12.000, 6.000, 2.000, 0.000, 0.000],
];
/// Below this vigor a tree is declining and disease can kill it.
pub const VIGOR_DECLINE: f64 = 0.3;
/// Annual death chance from disease at zero vigor, scaled by the deficit below VIGOR_DECLINE.
pub const DISEASE_RATE_PER_YEAR: f64 = 0.15;
/// Annual outright death chance at any vigor (windthrow, injury).
pub const BACKGROUND_OUTRIGHT_PER_YEAR: f64 = 0.002;
/// Self-thinning: above DD_ONSET_RD, the stand loses trees at up to SELF_THIN_RATE_PER_YEAR a year
/// (scaled by relative density), biased to small trees: full weight at or below SELF_THIN_FULL_DBH_IN,
/// none at or above SELF_THIN_ZERO_DBH_IN. The professor's description: 0.5 in trees are the main
/// mortality in the first 30 years. PLACEHOLDER, not sourced.
pub const SELF_THIN_RATE_PER_YEAR: f64 = 0.30;
pub const SELF_THIN_FULL_DBH_IN: f64 = 0.5;
pub const SELF_THIN_ZERO_DBH_IN: f64 = 4.0;
