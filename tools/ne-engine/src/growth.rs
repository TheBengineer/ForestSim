//! Growth cycle: port of the retired Python reference (diameter, height, crown ratio), plus optional flat
//! and density-dependent mortality and seedling establishment (placeholders). Each tree depends
//! only on stand-level reductions (BA, BAL, RELHT top-40 mean), computed once per cycle, so trees
//! update independently.

use crate::constants::*;
use crate::generator::{crown_ratio_pct, crown_width_ft, ba_per_tree};
use crate::generator::Rng;
use crate::generator::block_side_ft;
use crate::light::{growth_multiplier, relative_light, CrownLight, LightMode};
use crate::{Summary, Tree};

/// Run options. Mortality, density mortality and establishment are off by default; MWT and the
/// density and establishment values are placeholders (see constants).
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Flat per-species mortality (FVS-NE form, placeholder MWT). Superseded by `densdep`.
    pub mortality: bool,
    /// Density-dependent mortality from relative density (SDI / SDI_MAX), plus background.
    pub densdep: bool,
    /// Seedling establishment each cycle from seed rain, germinated by forest-floor light.
    pub establish: bool,
    /// Block origin, ft; new seedlings are placed inside the block.
    pub origin: (f64, f64),
    /// Light layer: scales diameter growth by the species' shade multiplier (placeholder curve).
    pub light: LightMode,
    /// Torus wrap at the block edges (for light distances).
    pub wrap: bool,
    /// Shade-driven vigor, decline and death (see `vigor_cycle`). Replaces `densdep` and `mortality`.
    pub vigor: bool,
    /// Seed for mortality and placement draws; the batch runner passes the stand id.
    pub seed: u64,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            mortality: false,
            densdep: false,
            establish: false,
            origin: (0.0, 0.0),
            light: LightMode::Off,
            wrap: false,
            vigor: false,
            seed: 0,
        }
    }
}

/// Stand density index (Reineke), per acre: TPA * (QMD / 10 in)^SDI_EXPONENT. Zero if empty.
pub fn stand_sdi(trees: &[Tree]) -> f64 {
    let n = trees.len() as f64 / ACRES;
    if n <= 0.0 {
        return 0.0;
    }
    let qmd = (stand_ba_per_acre(trees) / (n * BA_PER_IN2)).sqrt();
    n * (qmd / SDI_REF_DBH_IN).powf(SDI_EXPONENT)
}

/// Annual mortality probability for the whole stand at a given SDI. Background everywhere, plus
/// a term that rises linearly from zero at crate::params::active().dd_onset_rd to DD_RATE_PER_YEAR at full density.
pub fn density_annual_mortality(sdi: f64) -> f64 {
    let rd = sdi / SDI_MAX;
    let extra = if rd > crate::params::active().dd_onset_rd {
        DD_RATE_PER_YEAR * ((rd - crate::params::active().dd_onset_rd) / (1.0 - crate::params::active().dd_onset_rd)).min(1.0)
    } else {
        0.0
    };
    (BACKGROUND_MORT_PER_YEAR + extra).clamp(0.0, 1.0)
}

/// Remove trees over a cycle at the density-dependent rate. Each tree has the same chance;
/// thinning is not yet biased to small trees (a known limitation).
pub fn density_mortality_cycle(trees: &mut Vec<Tree>, years: u32, rng: &mut Rng) {
    let p_yr = density_annual_mortality(stand_sdi(trees));
    let p_cycle = 1.0 - (1.0 - p_yr).powi(years as i32);
    trees.retain(|_| rng.unit() >= p_cycle);
}

/// Forest-floor light as a fraction of full sun, from crown cover: exp(-k * crown area / block
/// area), with crown area the circle of each tree's crown width. Heat is not modelled apart from
/// this light proxy. Returns 1.0 with no trees.
pub fn floor_light(trees: &[Tree]) -> f64 {
    let side = block_side_ft();
    let crown_area: f64 = trees
        .iter()
        .map(|t| {
            let width = t.fcw.unwrap_or(t.dbh * FALLBACK_CROWN_WIDTH_PER_DBH);
            let r = width / 2.0;
            std::f64::consts::PI * r * r
        })
        .sum();
    (-K_DECIDUOUS * crown_area / (side * side)).exp()
}

/// Germinated fraction of seeds at a forest-floor light level (saturating curve).
pub fn germination_fraction(light: f64) -> f64 {
    crate::params::active().germ_max * light / (light + crate::params::active().germ_half_light)
}

/// Share of seed supply per species. Each species gets `crate::params::active().seed_local_weight` times its basal-area
/// share in the stand, plus an even share of the surroundings, so every species in the stand
/// or within dispersal reach seeds the stand. Sums to 1.
pub fn seed_shares(trees: &[Tree]) -> [f64; N_SPECIES] {
    let mut local_ba = [0.0f64; N_SPECIES];
    for t in trees {
        local_ba[t.species] += ba_per_tree(t.dbh);
    }
    let total: f64 = local_ba.iter().sum();
    let mut shares = [0.0f64; N_SPECIES];
    for s in 0..SPECIES.len() {
        let local = if total > 0.0 { local_ba[s] / total } else { 0.0 };
        shares[s] = crate::params::active().seed_local_weight * local + (1.0 - crate::params::active().seed_local_weight) * SEED_NEIGHBOUR_SHARE;
    }
    shares
}

/// Add seedlings for one cycle of `years`. Expected counts per species (seed rain * years *
/// block acres * seed share * germination * survival), rounded to whole trees. New ids continue
/// from the largest id in the stand, so ids stay unique within a stand (dead ids are not reused).
/// Relative light at a point on the ground from the crowns above it: each crown whose disc covers
/// the point attenuates by exp(-K * crown depth in metres). A flat-disc approximation, for seedlings.
pub fn point_light(x: f64, y: f64, trees: &[Tree]) -> f64 {
    let mut transmit = 1.0;
    for t in trees {
        let (Some(cr), Some(fcw)) = (t.cr, t.fcw) else { continue };
        let r = fcw / 2.0;
        let dx = x - t.x;
        let dy = y - t.y;
        if dx * dx + dy * dy > r * r {
            continue;
        }
        let depth_m = t.height * 0.3048 * cr / 100.0;
        let k = if EVERGREEN[t.species] { K_PER_M_EVERGREEN } else { K_PER_M_DECIDUOUS };
        transmit *= (-k * depth_m).exp();
    }
    transmit
}

pub fn establish_cycle(trees: &mut Vec<Tree>, years: u32, origin: (f64, f64), rng: &mut Rng, year0: u32) {
    let g = germination_fraction(floor_light(trees));
    let shares = seed_shares(trees);
    let stand_ba = stand_ba_per_acre(trees);
    let side = block_side_ft();
    let mut next_id = trees.iter().map(|t| t.id + 1).max().unwrap_or(0);
    let parents = trees.len();
    for s in 0..SPECIES.len() {
        let expected = crate::params::active().seed_rain_per_acre_yr
            * years as f64
            * ACRES
            * shares[s]
            * g
            * crate::params::active().seedling_survival;
        for _ in 0..expected.round() as usize {
            let x = origin.0 + rng.unit() * side;
            let y = origin.1 + rng.unit() * side;
            // germinated seedlings below the light floor die before they are saved
            if point_light(x, y, &trees[..parents]) < crate::params::active().establish_min_light {
                continue;
            }
            let cr = crown_ratio_pct(s, crate::params::active().seedling_dbh_in, stand_ba)
                .map(|c| c.clamp(10.0, 100.0));
            let fcw = cr.and_then(|c| crown_width_ft(s, crate::params::active().seedling_dbh_in, c, HOPKINS_INDEX));
            // a seedling stands from a year within the cycle, so the log shows it from then on
            let born = (year0 + 1 + (rng.unit() * years as f64) as u32).min(year0 + years);
            trees.push(Tree {
                id: next_id,
                species: s,
                dbh: crate::params::active().seedling_dbh_in,
                height: crate::params::active().seedling_ht_ft,
                cr,
                fcw,
                x,
                y,
                vigor: 1.0,
                born,
            });
            next_id += 1;
        }
    }
}

/// Annual mortality probability for one tree: MR(RELHT) * (1 - MWT) * scale, clamped to [0, 1].
pub fn annual_mortality(species: usize, relht: f64) -> f64 {
    let (a, b, c) = MORT_MR;
    let mr = a + b * relht + c * relht * relht * relht;
    (mr * (1.0 - MWT_PLACEHOLDER[species]) * MORT_SCALE).clamp(0.0, 1.0)
}

/// Remove trees that die during a cycle of `years`. Deterministic for a given RNG state.
pub fn mortality_cycle(trees: &mut Vec<Tree>, years: u32, rng: &mut Rng) {
    let relhts = relht_per_tree(trees);
    let mut keep = Vec::with_capacity(trees.len());
    for (t, relht) in trees.drain(..).zip(relhts) {
        let p_yr = annual_mortality(t.species, relht);
        let p_cycle = 1.0 - (1.0 - p_yr).powi(years as i32);
        if rng.unit() >= p_cycle {
            keep.push(t);
        }
    }
    *trees = keep;
}

pub fn stand_ba_per_acre(trees: &[Tree]) -> f64 {
    trees.iter().map(|t| ba_per_tree(t.dbh)).sum::<f64>() / ACRES
}

/// Basal area per acre of trees with DBH > own DBH + offset, for each tree.
pub fn bal_per_tree(trees: &[Tree]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..trees.len()).collect();
    order.sort_by(|&a, &b| trees[a].dbh.partial_cmp(&trees[b].dbh).unwrap());
    let dbhs: Vec<f64> = order.iter().map(|&i| trees[i].dbh).collect();
    let mut suffix = vec![0.0f64; order.len() + 1];
    for j in (0..order.len()).rev() {
        suffix[j] = suffix[j + 1] + ba_per_tree(dbhs[j]);
    }
    let mut out = vec![0.0f64; trees.len()];
    for &i in order.iter() {
        let thresh = trees[i].dbh + BAL_CLASS_OFFSET_IN;
        // bisect_right: first index with dbh > thresh
        let j = dbhs.partition_point(|&x| x <= thresh);
        out[i] = suffix[j] / ACRES;
    }
    out
}

/// RELHT = height / mean height of the 40 largest trees per acre (40 * ACRES in the block).
pub fn relht_per_tree(trees: &[Tree]) -> Vec<f64> {
    let n_top = trees.len().min((40.0 * ACRES) as usize);
    let mut idx: Vec<usize> = (0..trees.len()).collect();
    idx.sort_by(|&a, &b| trees[b].dbh.partial_cmp(&trees[a].dbh).unwrap());
    let mean_top: f64 =
        idx[..n_top].iter().map(|&i| trees[i].height).sum::<f64>() / n_top as f64;
    trees.iter().map(|t| t.height / mean_top).collect()
}

pub fn potbag(s: usize, dbh: f64, si: f64) -> f64 {
    let (b1, b2, _) = SPECIES[s].dg;
    b1 * si * (1.0 - (-b2 * dbh).exp()) * crate::params::active().potbag_factor
}

pub fn gmod(s: usize, bal: f64) -> f64 {
    let (_, _, b3) = SPECIES[s].dg;
    crate::params::active().gmod_floor.max((-b3 * bal).exp())
}

/// Carmean height curve, HT = b1 * SI^b2 * (1 - exp(b3 A))^(b4 SI^b5), b6 = 0.
pub fn carmean_ht(s: usize, age: f64, si: f64) -> f64 {
    let (b1, b2, b3, b4, b5) = SPECIES[s].hg;
    let base = b1 * si.powf(b2);
    let expo = b4 * si.powf(b5);
    let frac = 1.0 - (b3 * age).exp();
    if frac <= 0.0 {
        return 0.0;
    }
    base * frac.powf(expo)
}

/// Invert the Carmean curve by bisection (HT increases with age), as in the Python reference.
pub fn age_from_height(s: usize, ht: f64, si: f64) -> f64 {
    // lower bound 0: a seedling under 1 ft is younger than a year on the curve
    let (mut lo, mut hi) = (0.0f64, 400.0f64);
    if carmean_ht(s, hi, si) < ht {
        return hi;
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if carmean_ht(s, mid, si) < ht {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Advance the stand by one cycle of `years`. Mutates `trees` in place.
pub fn cycle_growth(trees: &mut Vec<Tree>, si: f64, years: u32, mult: Option<&[f64]>) {
    let ba_stand = stand_ba_per_acre(trees);
    let bals = bal_per_tree(trees);
    let relhts = relht_per_tree(trees);
    let yrs = years as f64;
    for (i, t) in trees.iter_mut().enumerate() {
        let s = t.species;
        // diameter growth follows the sun the crown gets (the light multiplier), not BAL
        let g = mult.map_or(1.0, |m| m[i]);
        // height: potential 10-year change in the curve, scaled by PHMOD
        let age0 = age_from_height(s, t.height, si);
        let pot_h = carmean_ht(s, age0 + yrs, si) - carmean_ht(s, age0, si);
        let g_bal = gmod(s, bals[i]);
        // young trees: the light on the crown counts as well as BAL (see crate::params::active().ht_light_fade_ft)
        let g_height = match mult {
            Some(m) => {
                let w = (1.0 - t.height / crate::params::active().ht_light_fade_ft).clamp(0.0, 1.0);
                g_bal.max(w * m[i].clamp(0.0, 1.0))
            }
            None => g_bal,
        };
        let phmod = (1.0 - (1.0 - g_height) * (1.0 - relhts[i])) * crate::params::active().phmod_factor;
        if t.height < crate::params::active().seedling_release_ht_ft {
            t.height += crate::params::active().seedling_slow_ft_per_yr * yrs;
        } else {
            t.height += pot_h * phmod;
        }
        // diameter: annual basal-area growth (ft2/yr), BAL and stand BA fixed for the cycle
        let mut ba = ba_per_tree(t.dbh);
        for _ in 0..years {
            let dbh = (ba / BA_PER_IN2).sqrt();
            ba += potbag(s, dbh, si) * g;
        }
        t.dbh = (ba / BA_PER_IN2).sqrt();
        // crown ratio and width, change capped per year
        if let Some(old) = t.cr {
            if let Some(new) = crown_ratio_pct(s, t.dbh, ba_stand) {
                let cap = CR_CHANGE_CAP_PER_YEAR * yrs;
                let cr = old + (new - old).clamp(-cap, cap);
                t.cr = Some(cr);
                t.fcw = crown_width_ft(s, t.dbh, cr, HOPKINS_INDEX);
            }
        }
    }
}

pub fn summary(trees: &[Tree], year: u32) -> Summary {
    let n = trees.len() as f64 / ACRES;
    let ba = stand_ba_per_acre(trees);
    let saw = trees
        .iter()
        .filter(|t| t.dbh > SAWTIMBER_MIN_DBH)
        .map(|t| ba_per_tree(t.dbh))
        .sum::<f64>()
        / ACRES;
    let qmd = if n > 0.0 { (ba / (n * BA_PER_IN2)).sqrt() } else { 0.0 };
    let mean_ht = if trees.is_empty() {
        0.0
    } else {
        trees.iter().map(|t| t.height).sum::<f64>() / trees.len() as f64
    };
    let tpa5 = trees.iter().filter(|t| t.dbh >= 5.0).count() as f64 / ACRES;
    let big: Vec<f64> = trees.iter().filter(|t| t.dbh >= 5.0).map(|t| t.height).collect();
    let mean_ht5 = if big.is_empty() { 0.0 } else { big.iter().sum::<f64>() / big.len() as f64 };
    let ba5: f64 = trees.iter().filter(|t| t.dbh >= 5.0).map(|t| ba_per_tree(t.dbh)).sum::<f64>() / ACRES;
    let qmd5 = if tpa5 > 0.0 { (ba5 / (tpa5 * BA_PER_IN2)).sqrt() } else { 0.0 };
    Summary { year, tpa: n, ba, saw_ba: saw, qmd, mean_ht, tpa5, mean_ht5, ba5, qmd5 }
}

/// Run `years` in steps of `SIM_STEP_YEARS`, returning a summary at year 0 and each CYCLE_YEARS mark.
pub fn run(trees: &mut Vec<Tree>, si: f64, years: u32) -> Vec<Summary> {
    run_with_callback(trees, si, years, |_, _, _, _| {})
}

/// As `run`, and calls `on_cycle(year, trees)` at year 0 and at the end of every cycle, so a
/// caller can log tree state. Tree state is the cycle-end state; growth is not interpolated.
pub fn run_with_callback<F: FnMut(u32, &[Tree], &[CrownLight], &[Snag])>(
    trees: &mut Vec<Tree>,
    si: f64,
    years: u32,
    on_cycle: F,
) -> Vec<Summary> {
    run_full(trees, si, years, Options::default(), on_cycle)
}

/// Full run: each cycle, light (if on) at cycle start scales diameter growth; growth; then
/// mortality (if on). Calls `on_cycle(year, trees, light)` at year 0 and each cycle end, with light
/// recomputed at that state (empty when the light layer is off).
/// A stand being grown one step at a time. `run_full` is a loop over it; the browser build calls
/// `step` a few years at a time so it can show each logging point as it is reached.
pub struct Sim {
    pub trees: Vec<Tree>,
    pub snags: Vec<Snag>,
    /// Years simulated so far.
    pub year: u32,
    si: f64,
    opts: Options,
    wrap_len: Option<f64>,
    rng: Rng,
}

impl Sim {
    pub fn new(trees: Vec<Tree>, si: f64, opts: Options) -> Self {
        let wrap_len = if opts.wrap { Some(block_side_ft() * 0.3048) } else { None };
        let rng = Rng::new(opts.seed ^ 0x5DEE_CE66_D1CE_4E5B);
        Sim { trees, snags: Vec::new(), year: 0, si, opts, wrap_len, rng }
    }

    /// Relative light for the current trees (the light layer the growth and shade rules use).
    pub fn light(&self) -> Vec<CrownLight> {
        relative_light(&self.trees, self.opts.light, self.wrap_len)
    }

    /// Advance one simulation step (SIM_STEP_YEARS, or less at the end) toward `total` years.
    /// Returns false once the stand is at `total`.
    pub fn step(&mut self, total: u32) -> bool {
        if self.year >= total {
            return false;
        }
        let step = SIM_STEP_YEARS.min(total - self.year);
        let lights = self.light();
        let mult: Option<Vec<f64>> = if lights.is_empty() {
            None
        } else {
            Some(
                lights
                    .iter()
                    .zip(self.trees.iter())
                    .map(|(l, t)| growth_multiplier(t.species, l.growth))
                    .collect(),
            )
        };
        cycle_growth(&mut self.trees, self.si, step, mult.as_deref());
        let year_end = self.year + step;
        if self.opts.vigor {
            vigor_cycle(&mut self.trees, &mut self.snags, &lights, step, year_end, &mut self.rng);
        } else if self.opts.densdep {
            density_mortality_cycle(&mut self.trees, step, &mut self.rng);
        } else if self.opts.mortality {
            mortality_cycle(&mut self.trees, step, &mut self.rng);
        }
        if self.opts.establish {
            establish_cycle(&mut self.trees, step, self.opts.origin, &mut self.rng, self.year);
        }
        self.year = year_end;
        true
    }
}

pub fn run_full<F: FnMut(u32, &[Tree], &[CrownLight], &[Snag])>(
    trees: &mut Vec<Tree>,
    si: f64,
    years: u32,
    opts: Options,
    mut on_cycle: F,
) -> Vec<Summary> {
    let mut rows = vec![summary(trees, 0)];
    let mut sim = Sim::new(std::mem::take(trees), si, opts);
    on_cycle(0, &sim.trees, &sim.light(), &sim.snags);
    while sim.step(years) {
        // output at each logging interval (CYCLE_YEARS) and at the end of the run
        if sim.year % CYCLE_YEARS == 0 || sim.year == years {
            rows.push(summary(&sim.trees, sim.year));
            on_cycle(sim.year, &sim.trees, &sim.light(), &sim.snags);
        }
    }
    *trees = sim.trees;
    rows
}

/// A standing dead tree. It has no crown; `died` is the cycle-end year it was found dead.
#[derive(Clone, Debug)]
pub struct Snag {
    pub tree: Tree,
    pub died: u32,
}

/// One cycle of shade-driven vigor, decline and death, ending at `year`. `lights` are the
/// cycle-start light values, aligned with `trees` (empty or missing means full light).
///
/// Vigor moves with growth light: it rises above crate::params::active().vigor_l_crit and falls below it. A tree below
/// crate::params::active().vigor_crown_limit loses crown ratio, and crown width follows. Below VIGOR_DECLINE, disease
/// kills at a rate that rises as vigor falls; any tree can die outright. Dead trees leave the
/// live list and stand as snags for one cycle, then fall. Nothing is removed in one step.
/// Annual mortality chance from shade, by species' shade class, interpolated over relative light.
pub fn shade_mortality_per_year(species: usize, light: f64, age: f64) -> f64 {
    let row = &SHADE_MORT_PCT[SHADE_CLASS[species]];
    let x = light.clamp(0.0, 1.0) * 10.0;
    let i = (x.floor() as usize).min(9);
    let f = x - i as f64;
    (row[i] * (1.0 - f) + row[i + 1] * f) / 100.0 * age_tolerance_factor(age)
}

/// Multiplier on shade and disease mortality for a tree's age: 1 up to crate::params::active().age_tol_start_yr, then
/// rising by crate::params::active().age_tol_per_year a year. Older trees tolerate shade less and weaken faster.
pub fn age_tolerance_factor(age: f64) -> f64 {
    1.0 + crate::params::active().age_tol_per_year * (age - crate::params::active().age_tol_start_yr).max(0.0)
}

pub fn vigor_cycle(
    trees: &mut Vec<Tree>,
    snags: &mut Vec<Snag>,
    lights: &[CrownLight],
    years: u32,
    year: u32,
    rng: &mut Rng,
) {
    let yrs = years as f64;
    let mut dead = vec![false; trees.len()];
    // self-thinning: above the onset of density stress, small trees die first (see SELF_THIN_*)
    let rd = stand_sdi(trees) / SDI_MAX;
    let thin_rate = if rd > crate::params::active().dd_onset_rd {
        crate::params::active().self_thin_rate_per_year * ((rd - crate::params::active().dd_onset_rd) / (1.0 - crate::params::active().dd_onset_rd)).min(1.0)
    } else {
        0.0
    };
    for (i, t) in trees.iter_mut().enumerate() {
        let light = lights.get(i).map_or(1.0, |c| c.growth);
        t.vigor = (t.vigor + crate::params::active().vigor_gain_per_year * (light - crate::params::active().vigor_l_crit) * yrs).clamp(0.0, 1.0);
        if t.vigor < crate::params::active().vigor_crown_limit {
            if let Some(cr) = t.cr {
                let loss = crate::params::active().cr_loss_per_year * yrs * (crate::params::active().vigor_crown_limit - t.vigor) / crate::params::active().vigor_crown_limit;
                let new = (cr - loss).max(crate::params::active().cr_min_pct);
                t.cr = Some(new);
                t.fcw = crown_width_ft(t.species, t.dbh, new, HOPKINS_INDEX);
            }
        }
        // crown width follows the light: spreads in sun, shrinks in shade
        if let Some(cr) = t.cr {
            if let Some(base) = crown_width_ft(t.species, t.dbh, cr, HOPKINS_INDEX) {
                let f = (1.0 + crate::params::active().cw_light_gain * (light - 0.5)).clamp(crate::params::active().cw_mult_min, crate::params::active().cw_mult_max);
                t.fcw = Some(base * f);
            }
        }
        let age = (year as f64 - t.born as f64).max(0.0);
        let disease = if t.vigor < VIGOR_DECLINE {
            crate::params::active().disease_rate_per_year * (VIGOR_DECLINE - t.vigor) / VIGOR_DECLINE * age_tolerance_factor(age)
        } else {
            0.0
        };
        let foliage = match t.cr {
            Some(cr) if cr < crate::params::active().foliage_cr_crit => {
                crate::params::active().foliage_mort_per_year * (crate::params::active().foliage_cr_crit - cr) / crate::params::active().foliage_cr_crit * (t.dbh / FOLIAGE_DBH_REF_IN).min(2.0)
            }
            _ => 0.0,
        };
        // light requirement rises with crown width; below it, the tree dies at a rate set by the shortfall
        let req = SHADE_REQ_BASE[SHADE_CLASS[t.species]] + crate::params::active().light_req_per_crown_ft * t.fcw.unwrap_or(0.0);
        let light_death = if light < req { crate::params::active().light_death_per_year * (req - light) / req } else { 0.0 };
        let thin_w = ((crate::params::active().self_thin_zero_dbh_in - t.dbh) / (crate::params::active().self_thin_zero_dbh_in - crate::params::active().self_thin_full_dbh_in)).clamp(0.0, 1.0);
        let p_yr = (disease + foliage + light_death + crate::params::active().background_outright_per_year + shade_mortality_per_year(t.species, light, age) + thin_rate * thin_w).clamp(0.0, 1.0);
        let p_cycle = 1.0 - (1.0 - p_yr).powi(years as i32);
        dead[i] = t.vigor <= 0.0 || rng.unit() < p_cycle;
    }
    let mut keep = Vec::with_capacity(trees.len());
    for (t, d) in trees.drain(..).zip(dead) {
        if d {
            let mut tree = t;
            tree.cr = None;
            tree.fcw = None;
            snags.push(Snag { tree, died: year });
        } else {
            keep.push(t);
        }
    }
    *trees = keep;
    // a snag stands for CYCLE_YEARS after it died, then falls (the log is at logging marks)
    snags.retain(|s| year.saturating_sub(s.died) < CYCLE_YEARS);
}
