//! Runtime-adjustable placeholders. Each tunable value starts at its constant in `constants.rs`
//! (the default); a parameter file (`name = value` lines, `#` comments) overrides any of them for
//! one process. The batch runner installs the file once at start; everything else reads the
//! active set through `active()`. The WASM build uses the defaults.
//!
//! Kind: SOURCED values come from a published source (see constants.rs); the tuning wrapper leaves
//! them fixed unless asked. PLACEHOLDER and CHOICE values are free to move within [lo, hi].

use crate::constants::*;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Sourced,
    Placeholder,
}

macro_rules! scalar_params {
    ($( $name:ident = $default:expr, $lo:expr, $hi:expr, $kind:ident ; )*) => {
        /// The adjustable values. Field names are the keys used in parameter files.
        #[derive(Clone, Copy, Debug)]
        pub struct Params {
            $( pub $name: f64, )*
            /// Shade-response exponent by species (index as `SPECIES`). Key `shade_exponent_sm` is index 0.
            pub shade_exponent: [f64; N_SPECIES],
        }

        impl Default for Params {
            fn default() -> Self {
                Params { $( $name: $default, )* shade_exponent: SHADE_EXPONENT }
            }
        }

        /// Every scalar tunable: key, lower and upper bound for a design, kind.
        pub const TUNABLE: &[(&str, f64, f64, Kind)] = &[
            $( (stringify!($name), $lo, $hi, Kind::$kind), )*
            ("shade_exponent_sm", 0.5, 1.0, Kind::Placeholder),
        ];

        impl Params {
            /// Current value of a key (scalar or `shade_exponent_sm`).
            pub fn get(&self, key: &str) -> Option<f64> {
                $( if key == stringify!($name) { return Some(self.$name); } )*
                if key == "shade_exponent_sm" { return Some(self.shade_exponent[0]); }
                None
            }

            /// Set a key. Returns false for an unknown key.
            pub fn set(&mut self, key: &str, value: f64) -> bool {
                $( if key == stringify!($name) { self.$name = value; return true; } )*
                if key == "shade_exponent_sm" { self.shade_exponent[0] = value; return true; }
                false
            }
        }
    };
}

scalar_params! {
    // growth: height
    phmod_factor = PHMOD_FACTOR, 0.6, 1.0, Sourced;
    gmod_floor = GMOD_FLOOR, 0.3, 0.8, Sourced;
    potbag_factor = POTBAG_FACTOR, 0.5, 1.0, Sourced;
    seedling_ht_ft = SEEDLING_HT_FT, 0.05, 0.5, Placeholder;
    seedling_dbh_in = SEEDLING_DBH_IN, 0.2, 1.0, Placeholder;
    seedling_release_ht_ft = SEEDLING_RELEASE_HT_FT, 0.25, 1.0, Placeholder;
    seedling_slow_ft_per_yr = SEEDLING_SLOW_FT_PER_YR, 0.05, 0.3, Placeholder;
    ht_light_fade_ft = HT_LIGHT_FADE_FT, 5.0, 60.0, Placeholder;
    // mortality: self-thinning and density
    self_thin_rate_per_year = SELF_THIN_RATE_PER_YEAR, 0.05, 0.8, Placeholder;
    self_thin_full_dbh_in = SELF_THIN_FULL_DBH_IN, 0.25, 1.5, Placeholder;
    self_thin_zero_dbh_in = SELF_THIN_ZERO_DBH_IN, 2.0, 8.0, Placeholder;
    dd_onset_rd = DD_ONSET_RD, 0.3, 0.9, Placeholder;
    // vigor, crown and light
    vigor_gain_per_year = VIGOR_GAIN_PER_YEAR, 0.05, 0.4, Placeholder;
    vigor_l_crit = VIGOR_L_CRIT, 0.2, 0.5, Placeholder;
    vigor_crown_limit = VIGOR_CROWN_LIMIT, 0.4, 0.8, Placeholder;
    cr_loss_per_year = CR_LOSS_PER_YEAR, 0.3, 3.0, Placeholder;
    cr_min_pct = CR_MIN_PCT, 2.0, 15.0, Placeholder;
    disease_rate_per_year = DISEASE_RATE_PER_YEAR, 0.02, 0.4, Placeholder;
    background_outright_per_year = BACKGROUND_OUTRIGHT_PER_YEAR, 0.0, 0.02, Placeholder;
    light_death_per_year = LIGHT_DEATH_PER_YEAR, 0.05, 0.6, Placeholder;
    light_req_per_crown_ft = LIGHT_REQ_PER_CROWN_FT, 0.0, 0.02, Placeholder;
    age_tol_start_yr = AGE_TOL_START_YR, 30.0, 120.0, Placeholder;
    age_tol_per_year = AGE_TOL_PER_YEAR, 0.0, 0.2, Placeholder;
    foliage_mort_per_year = FOLIAGE_MORT_PER_YEAR, 0.0, 0.2, Placeholder;
    foliage_cr_crit = FOLIAGE_CR_CRIT, 15.0, 45.0, Placeholder;
    cw_light_gain = CW_LIGHT_GAIN, 0.2, 1.5, Placeholder;
    cw_mult_min = CW_MULT_MIN, 0.3, 0.9, Placeholder;
    cw_mult_max = CW_MULT_MAX, 1.2, 2.5, Placeholder;
    // establishment
    seed_rain_per_acre_yr = SEED_RAIN_PER_ACRE_YR, 300.0, 3000.0, Placeholder;
    seed_local_weight = SEED_LOCAL_WEIGHT, 0.2, 0.9, Placeholder;
    germ_half_light = GERM_HALF_LIGHT, 0.002, 0.1, Placeholder;
    germ_max = GERM_MAX, 0.3, 1.0, Placeholder;
    seedling_survival = SEEDLING_SURVIVAL, 0.1, 1.0, Placeholder;
    establish_min_light = ESTABLISH_MIN_LIGHT, 0.4, 0.95, Placeholder;
}

static ACTIVE: OnceLock<Params> = OnceLock::new();

/// The parameters in use. Defaults unless `install` was called first.
pub fn active() -> &'static Params {
    ACTIVE.get_or_init(Params::default)
}

/// Install a parameter set for this process. Fails if the set is already in use.
pub fn install(p: Params) -> Result<(), String> {
    ACTIVE.set(p).map_err(|_| "parameters already in use".to_string())
}

/// Parse `key = value` lines into a set starting from the defaults. Unknown keys are errors.
pub fn parse(text: &str) -> Result<Params, String> {
    let mut p = Params::default();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let (k, v) = line
            .split_once('=')
            .ok_or_else(|| format!("line {}: expected key = value", n + 1))?;
        let key = k.trim();
        let val: f64 = v
            .trim()
            .parse()
            .map_err(|_| format!("line {}: bad number for {}", n + 1, key))?;
        if !p.set(key, val) {
            return Err(format!("line {}: unknown parameter {}", n + 1, key));
        }
    }
    Ok(p)
}

/// Text of a parameter set, one `key = value` line per tunable (round-trips through `parse`).
pub fn to_text(p: &Params) -> String {
    let mut out = String::new();
    for (k, _, _, _) in TUNABLE {
        out.push_str(&format!("{} = {}\n", k, p.get(k).unwrap_or(f64::NAN)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_round_trip() {
        let p = Params::default();
        let q = parse(&to_text(&p)).expect("parse");
        for (k, _, _, _) in TUNABLE {
            assert_eq!(p.get(k), q.get(k), "{k}");
        }
    }

    #[test]
    fn unknown_key_is_an_error() {
        assert!(parse("no_such_key = 1").is_err());
    }
}
