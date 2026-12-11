//! Allocation and allometry (T22). SPEC §6, with §12 items 1 and 5.
//!
//! Every function here is pure. Coefficients from a source table are passed in
//! as structs. Values marked `[ph]` are placeholders until they are sourced
//! (see the questions in the T22 report).
//!
//! Units: lengths in m (DBH in cm, as in the state structs), carbon in g C,
//! leaf area in m², extinction in m⁻¹. Crown-width equations are written in
//! FVS units (inches, feet, percent) and converted here.

use crate::species::Species;
use crate::state::CrownCells;

/// Metres per foot (exact).
pub const M_PER_FT: f64 = 0.3048;
/// Centimetres per inch (exact).
pub const CM_PER_IN: f64 = 2.54;
/// DBH below which the crown-width equation is scaled by DBH / 5 in (FVS-NE).
pub const CW_SCALE_DBH_IN: f64 = 5.0;

/// Height:diameter response for one species (SPEC §6).
///
/// `H:D = clamp(open_hd + shade_gain · shade, lo, hi)`, with `H` in m and `D`
/// in m (so H:D is dimensionless). `shade` is `1 − relative light`, in `[0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HdSpec {
    /// H:D in full light.
    pub open_hd: f64,
    /// Added H:D at full shade. Positive: shaded trees grow taller and thinner.
    pub shade_gain: f64,
    /// Lower structural bound on H:D.
    pub lo: f64,
    /// Upper structural bound on H:D.
    pub hi: f64,
}

/// Height:diameter tables for conifers and hardwoods, read from the registry
/// (`hd_open_hd`, `hd_shade_gain`, `hd_lo`, `hd_hi_conifer`, `hd_hi_hardwood`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HdTable {
    pub conifer: HdSpec,
    pub hardwood: HdSpec,
}

impl HdTable {
    /// The built-in values, used when the registry does not set them.
    pub fn default_table() -> HdTable {
        HdTable {
            conifer: HdSpec { open_hd: 60.0, shade_gain: 20.0, lo: 40.0, hi: 110.0 },
            hardwood: HdSpec { open_hd: 60.0, shade_gain: 20.0, lo: 40.0, hi: 90.0 },
        }
    }

    /// Both tables from the parameter set. Each table is validated.
    pub fn from_params(p: &crate::params::Params) -> Result<HdTable, String> {
        let d = HdTable::default_table();
        let open = p.value_or("hd_open_hd", d.conifer.open_hd)?;
        let gain = p.value_or("hd_shade_gain", d.conifer.shade_gain)?;
        let lo = p.value_or("hd_lo", d.conifer.lo)?;
        let t = HdTable {
            conifer: HdSpec { open_hd: open, shade_gain: gain, lo, hi: p.value_or("hd_hi_conifer", d.conifer.hi)? },
            hardwood: HdSpec { open_hd: open, shade_gain: gain, lo, hi: p.value_or("hd_hi_hardwood", d.hardwood.hi)? },
        };
        t.conifer.validate().map_err(|e| format!("conifer H:D: {e}"))?;
        t.hardwood.validate().map_err(|e| format!("hardwood H:D: {e}"))?;
        Ok(t)
    }

    /// The table for one species.
    pub fn spec(&self, species: Species) -> HdSpec {
        if species.is_conifer() { self.conifer } else { self.hardwood }
    }
}

impl HdSpec {
    /// Placeholder table. Every number here is `[ph]`: the sourced structural
    /// ratio per species (SPEC §6) is not yet in the registry. Hardwoods and
    /// conifers differ only in the upper bound.
    pub fn for_species(species: Species) -> HdSpec {
        HdTable::default_table().spec(species)
    }

    /// True when the bounds are ordered and the open-light value lies inside them.
    pub fn validate(&self) -> Result<(), String> {
        let finite = [self.open_hd, self.shade_gain, self.lo, self.hi].iter().all(|v| v.is_finite());
        if !finite {
            return Err("H:D parameters must be finite".into());
        }
        if !(self.lo > 0.0 && self.lo <= self.hi) {
            return Err("H:D bounds must satisfy 0 < lo ≤ hi".into());
        }
        if !(self.lo..=self.hi).contains(&self.open_hd) {
            return Err("open-light H:D must lie inside [lo, hi]".into());
        }
        if self.shade_gain < 0.0 {
            return Err("shade gain must be ≥ 0 (shade raises H:D, SPEC §6)".into());
        }
        Ok(())
    }
}

/// Height:diameter ratio at a given shade index, clamped to the species bounds.
/// `shade` outside `[0, 1]` is clamped first.
pub fn hd_ratio(spec: &HdSpec, shade: f64) -> f64 {
    assert!(shade.is_finite(), "shade index must be finite");
    let s = shade.clamp(0.0, 1.0);
    (spec.open_hd + spec.shade_gain * s).clamp(spec.lo, spec.hi)
}

/// Shade index from relative light: `1 − rel`, with `rel` clamped to `[0, 1]`.
/// `rel` is the crown's lagged light over open-sky light.
pub fn shade_from_relative_light(rel: f64) -> f64 {
    assert!(rel.is_finite(), "relative light must be finite");
    1.0 - rel.clamp(0.0, 1.0)
}

/// Total height, m, from DBH (cm) and H:D.
pub fn height_from_dbh_m(dbh_cm: f64, hd: f64) -> f64 {
    assert!(dbh_cm.is_finite() && dbh_cm >= 0.0, "DBH must be finite and ≥ 0");
    hd * dbh_cm / 100.0
}

/// Split of one year's net primary production, g C.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarbonSplit {
    /// Carbon to stem (wood) growth, g C.
    pub stem_g_c: f64,
    /// Carbon to foliage, g C.
    pub leaf_g_c: f64,
    /// Carbon to fine roots, g C.
    pub root_g_c: f64,
}

/// Split NPP into stem, leaves and roots (SPEC §6, §4).
///
/// `stem_fraction` (f_s, fitted) goes to the stem. The remainder goes to
/// foliage and roots in the root:leaf mass ratio `root_to_leaf` (ρ_R, SPEC §4):
/// leaves get `rest / (1 + ρ_R)` and roots get `rest · ρ_R / (1 + ρ_R)`.
/// The three parts sum to `npp_g_c`. Negative NPP is not allocated here; the
/// caller handles carbon debt.
pub fn split_npp(npp_g_c: f64, stem_fraction: f64, root_to_leaf: f64) -> CarbonSplit {
    assert!(npp_g_c.is_finite() && npp_g_c >= 0.0, "NPP to allocate must be finite and ≥ 0");
    assert!((0.0..=1.0).contains(&stem_fraction), "stem fraction must lie in [0, 1]");
    assert!(root_to_leaf.is_finite() && root_to_leaf >= 0.0, "root:leaf ratio must be finite and ≥ 0");
    let stem = npp_g_c * stem_fraction;
    let rest = npp_g_c - stem;
    let leaf = rest / (1.0 + root_to_leaf);
    let root = rest - leaf;
    CarbonSplit { stem_g_c: stem, leaf_g_c: leaf, root_g_c: root }
}

/// Crown-width equation coefficients (FVS-NE source 01, Bechtold). Forest-grown form:
/// `FCW_ft = a1 + a2·DBH_in + a3·DBH_in² + a4·CR_pct + a5·HI`, and for
/// `DBH_in < 5` the value at 5 in is scaled by `DBH_in / 5`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrownWidthCoeffs {
    /// Intercept, ft.
    pub a1: f64,
    /// Slope on DBH, ft in⁻¹.
    pub a2: f64,
    /// Quadratic term on DBH, ft in⁻².
    pub a3: f64,
    /// Slope on crown ratio, ft per percent.
    pub a4: f64,
    /// Slope on the Hopkins index, ft per unit.
    pub a5: f64,
}

/// Crown radius, m, from the FVS-NE forest-grown crown-width equation.
///
/// `dbh_cm` and the crown ratio comes from `height_m` and `crown_base_m`
/// (`CR = 100 · (H − H_cb) / H`). `hopkins` is the Hopkins index. The width
/// (a diameter) is halved to a radius and clamped at 0.
pub fn crown_radius_m(
    coeffs: &CrownWidthCoeffs,
    dbh_cm: f64,
    height_m: f64,
    crown_base_m: f64,
    hopkins: f64,
) -> f64 {
    assert!(height_m > 0.0 && height_m.is_finite(), "height must be finite and > 0");
    assert!(crown_base_m.is_finite() && (0.0..=height_m).contains(&crown_base_m), "crown base must lie in [0, H]");
    assert!(dbh_cm.is_finite() && dbh_cm >= 0.0, "DBH must be finite and ≥ 0");
    let cr_pct = 100.0 * (height_m - crown_base_m) / height_m;
    let c = coeffs;
    let dbh_in = dbh_cm / CM_PER_IN;
    let fcw_ft = if dbh_in > CW_SCALE_DBH_IN {
        c.a1 + c.a2 * dbh_in + c.a3 * dbh_in * dbh_in + c.a4 * cr_pct + c.a5 * hopkins
    } else {
        let at5 = c.a1 + c.a2 * CW_SCALE_DBH_IN + c.a3 * CW_SCALE_DBH_IN * CW_SCALE_DBH_IN
            + c.a4 * cr_pct + c.a5 * hopkins;
        at5 * (dbh_in / CW_SCALE_DBH_IN)
    };
    (fcw_ft.max(0.0)) * M_PER_FT / 2.0
}

/// Extinction per cell, m⁻¹: `k = 0.5 · Ω · LAD` (SPEC §12 item 1).
/// `clumping` is Ω, dimensionless, in `[0, 1]`. `lad` is leaf-area density, m² m⁻³.
pub fn extinction_per_m(clumping: f64, lad_m2_m3: f64) -> f64 {
    extinction_g(0.5, clumping, lad_m2_m3)
}

/// Extinction per cell, m⁻¹: `k = G · Ω · LAD`, with the leaf-projection factor `G`
/// (registry `leaf_projection_g`, 0.5 by default). `clumping` is Ω in `[0, 1]`.
pub fn extinction_g(g: f64, clumping: f64, lad_m2_m3: f64) -> f64 {
    assert!((0.0..=1.0).contains(&clumping), "clumping Ω must lie in [0, 1]");
    assert!(lad_m2_m3.is_finite() && lad_m2_m3 >= 0.0, "LAD must be finite and ≥ 0");
    g * clumping * lad_m2_m3
}

/// Total leaf area of one crown, m², summed over its cells. Validates the cell grid first.
pub fn crown_leaf_area_m2(cells: &CrownCells) -> Result<f64, String> {
    cells.validate()?;
    Ok(cells.leaf_area_total_m2())
}

/// Crown-width coefficients used by the tests: the alpha sugar maple row from
/// `tools/ne-engine/src/generator.rs` (FVS-NE Table 4.4.1, source 01).
pub const SUGAR_MAPLE_CW_CHECK: CrownWidthCoeffs =
    CrownWidthCoeffs { a1: 4.9399, a2: 1.0727, a3: 0.0, a4: 0.1096, a5: 0.0493 };

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_SPECIES: [Species; 8] = Species::ALL;

    #[test]
    fn hd_rises_in_shade_for_every_species() {
        for s in ALL_SPECIES {
            let spec = HdSpec::for_species(s);
            spec.validate().unwrap();
            let shades = [0.0, 0.25, 0.5, 0.75, 1.0];
            let vals: Vec<f64> = shades.iter().map(|&sh| hd_ratio(&spec, sh)).collect();
            for w in vals.windows(2) {
                assert!(w[1] > w[0], "{:?}: H:D must rise with shade, got {:?}", s, vals);
            }
        }
    }

    #[test]
    fn hd_stays_within_bounds_everywhere() {
        for s in ALL_SPECIES {
            let spec = HdSpec::for_species(s);
            for i in -50..=150 {
                let shade = i as f64 / 100.0; // includes out-of-range inputs
                let hd = hd_ratio(&spec, shade);
                assert!(hd >= spec.lo && hd <= spec.hi, "{:?} shade {} gives {}", s, shade, hd);
            }
        }
    }

    #[test]
    fn hd_clamps_at_upper_bound_when_gain_is_large() {
        let spec = HdSpec { open_hd: 60.0, shade_gain: 200.0, lo: 40.0, hi: 90.0 };
        assert_eq!(hd_ratio(&spec, 1.0), 90.0);
        assert_eq!(hd_ratio(&spec, 0.0), 60.0);
    }

    #[test]
    fn invalid_hd_specs_are_rejected() {
        let open_outside = HdSpec { open_hd: 100.0, shade_gain: 10.0, lo: 40.0, hi: 90.0 };
        assert!(open_outside.validate().is_err());
        let negative_gain = HdSpec { open_hd: 60.0, shade_gain: -1.0, lo: 40.0, hi: 90.0 };
        assert!(negative_gain.validate().is_err());
    }

    #[test]
    fn shade_index_and_height_units() {
        assert!((shade_from_relative_light(0.25) - 0.75).abs() < 1e-12);
        assert_eq!(shade_from_relative_light(2.0), 0.0);
        // 20 cm DBH at H:D 60 is 12 m.
        assert!((height_from_dbh_m(20.0, 60.0) - 12.0).abs() < 1e-12);
    }

    #[test]
    fn npp_split_closes_and_respects_fractions() {
        let s = split_npp(1000.0, 0.4, 1.0);
        assert!((s.stem_g_c - 400.0).abs() < 1e-9);
        // Rest 600 splits 1:1 at ρ_R = 1.
        assert!((s.leaf_g_c - 300.0).abs() < 1e-9);
        assert!((s.root_g_c - 300.0).abs() < 1e-9);
        assert!((s.stem_g_c + s.leaf_g_c + s.root_g_c - 1000.0).abs() < 1e-9);

        let zero = split_npp(0.0, 0.4, 0.5);
        assert_eq!((zero.stem_g_c, zero.leaf_g_c, zero.root_g_c), (0.0, 0.0, 0.0));
    }

    #[test]
    fn crown_radius_matches_sugar_maple_equation() {
        // DBH 25.4 cm = 10 in, CR 50 %, HI 0. FCW = 4.9399 + 10.727 + 5.48 ft.
        let h = 20.0;
        let hcb = 10.0; // CR = 50 %
        let r = crown_radius_m(&SUGAR_MAPLE_CW_CHECK, 25.4, h, hcb, 0.0);
        let fcw_ft = 4.9399 + 1.0727 * 10.0 + 0.1096 * 50.0;
        assert!((r - fcw_ft * M_PER_FT / 2.0).abs() < 1e-9, "got {r}");
    }

    #[test]
    fn small_trees_scale_the_width_by_dbh_over_five() {
        let c = SUGAR_MAPLE_CW_CHECK;
        let h = 4.0;
        let hcb = 1.0; // CR = 75 %
        // DBH 1.27 cm = 0.5 in, so the scale factor is 0.5 / 5 = 0.1.
        let r = crown_radius_m(&c, 1.27, h, hcb, 0.0);
        let at5 = c.a1 + c.a2 * 5.0 + c.a3 * 25.0 + c.a4 * 75.0;
        assert!((r - at5 * 0.1 * M_PER_FT / 2.0).abs() < 1e-9, "got {r}");
    }

    #[test]
    fn crown_radius_is_never_negative() {
        let c = CrownWidthCoeffs { a1: -10.0, a2: 0.0, a3: 0.0, a4: 0.0, a5: 0.0 };
        assert_eq!(crown_radius_m(&c, 30.0, 10.0, 2.0, 0.0), 0.0);
    }

    #[test]
    fn extinction_is_half_omega_lad() {
        assert!((extinction_per_m(0.8, 2.0) - 0.8).abs() < 1e-12);
        assert_eq!(extinction_per_m(0.0, 5.0), 0.0);
    }

    #[test]
    fn leaf_area_comes_from_the_cells() {
        let mut cells = CrownCells::for_species(Species::SugarMaple);
        for (i, a) in cells.leaf_area_m2.iter_mut().enumerate() {
            *a = 1.0 + i as f64;
        }
        // 12 cells with areas 1..=12 sum to 78.
        assert!((crown_leaf_area_m2(&cells).unwrap() - 78.0).abs() < 1e-12);

        let mut bad = CrownCells::for_species(Species::EasternHemlock);
        bad.leaf_area_m2.pop();
        assert!(crown_leaf_area_m2(&bad).is_err());
    }
}
