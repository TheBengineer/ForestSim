//! Stand generator: port of the retired Python generator (allocation, height, crown ratio and width).
//! Positions are not generated here; they only matter for the prism check, which stays in Python.

use crate::constants::*;
use crate::Tree;

pub fn ba_per_tree(dbh: f64) -> f64 {
    BA_PER_IN2 * dbh * dbh
}

/// Reverse-J class BA shares (sum to 1), q per 2-in class.
pub fn class_ba_shares() -> [f64; 10] {
    let mut ba = [0.0f64; 10];
    let mut total = 0.0;
    for (k, d) in CLASS_MIDPOINTS.iter().enumerate() {
        let stems = Q_FACTOR.powi(-(k as i32));
        ba[k] = stems * ba_per_tree(*d);
        total += ba[k];
    }
    for b in ba.iter_mut() {
        *b /= total;
    }
    ba
}

/// Height-diameter (FVS-NE Table 4.1.1) for species index `s`.
pub fn height_ft(s: usize, dbh: f64) -> f64 {
    match SPECIES[s].ht {
        HtEq::CurtisArney { p2, p3, p4 } => 4.5 + p2 * (-p3 * dbh.powf(p4)).exp(),
        HtEq::Wykoff { b1, b2 } => 4.5 + (b1 + b2 / (dbh + 1.0)).exp(),
    }
}

/// Crown ratio, percent (FVS-NE eq. 4.3.1.1). BA and DBH units inferred (ft2/ac, in).
pub fn crown_ratio_pct(s: usize, dbh: f64, stand_ba: f64) -> Option<f64> {
    let (b1, b2, b3, b4) = SPECIES[s].cr?;
    let cr = 10.0 * (b1 / (1.0 + b2 * stand_ba) + b3 * (1.0 - (b4 * dbh).exp()));
    Some(cr.clamp(0.0, 100.0))
}

/// Forest-grown crown width, ft (source 01 form). Hopkins index passed in.
pub fn crown_width_ft(s: usize, dbh: f64, cr_pct: f64, hi: f64) -> Option<f64> {
    let (a1, a2, a3, a4, a5) = SPECIES[s].cw?;
    if dbh > 5.0 {
        Some(a1 + a2 * dbh + a3 * dbh * dbh + a4 * cr_pct + a5 * hi)
    } else {
        let at5 = a1 + a2 * 5.0 + a3 * 25.0 + a4 * cr_pct + a5 * hi;
        Some(at5 * (dbh / 5.0))
    }
}

/// Python `round()` semantics: round half to even.
fn py_round(x: f64) -> f64 {
    x.round_ties_even()
}

/// Whole-tree allocation per (species, class), largest-remainder rounding over the block.
/// Returns (species index, class index, count). Mirrors `allocate()` in the Python generator.
pub fn allocate(ba_target: f64, mix: &[f64; N_SPECIES]) -> Vec<(usize, usize, u64)> {
    let shares = class_ba_shares();
    let mut cells: Vec<(usize, usize, f64)> = Vec::with_capacity(64);
    for s in 0..N_SPECIES {
        for k in 0..10 {
            let raw = ba_target * ACRES * mix[s] * shares[k] / ba_per_tree(CLASS_MIDPOINTS[k]);
            cells.push((s, k, raw));
        }
    }
    let total = py_round(cells.iter().map(|c| c.2).sum::<f64>()) as i64;
    let mut floors: Vec<i64> = cells.iter().map(|c| c.2.floor() as i64).collect();
    let short = total - floors.iter().sum::<i64>();
    let mut order: Vec<usize> = (0..cells.len()).collect();
    // stable sort by remainder, descending (matches Python sorted(..., reverse=True))
    order.sort_by(|&a, &b| {
        let ra = cells[a].2 - cells[a].2.floor();
        let rb = cells[b].2 - cells[b].2.floor();
        rb.partial_cmp(&ra).unwrap()
    });
    for &i in order.iter().take(short.max(0) as usize) {
        floors[i] += 1;
    }
    cells
        .iter()
        .enumerate()
        .filter_map(|(i, &(s, k, _))| {
            let n = floors[i];
            if n > 0 { Some((s, k, n as u64)) } else { None }
        })
        .collect()
}

/// Small deterministic RNG (splitmix64) for tree positions; no external crates.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_add(0x9E37_79B9_7F4A_7C15))
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Uniform in [0, 1).
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Side of the stand block, ft (one acre per ACRES unit).
pub fn block_side_ft() -> f64 {
    (43_560.0 * ACRES).sqrt()
}

/// Generate the initial stand: one `Tree` per stem in the block, with positions drawn from `seed`
/// and offset by `origin` (ft). Positions use a different RNG stream from the Python generator,
/// so they do not match its positions; counts, DBH and heights do match.
pub fn generate_seeded(ba_target: f64, mix: &[f64; N_SPECIES], seed: u64, origin: (f64, f64)) -> Vec<Tree> {
    let mut trees = Vec::new();
    // Order by (species code, class), as the Python generator does (sorted(counts.items())).
    // Tie-breaking in the top-40 RELHT selection depends on this order.
    let mut cells = allocate(ba_target, mix);
    cells.sort_by(|a, b| (SPECIES[a.0].code, a.1).cmp(&(SPECIES[b.0].code, b.1)));
    let side = block_side_ft();
    let mut rng = Rng::new(seed);
    for (s, k, n) in cells {
        let d = CLASS_MIDPOINTS[k];
        let h = height_ft(s, d);
        let cr = crown_ratio_pct(s, d, ba_target);
        let fcw = cr.and_then(|c| crown_width_ft(s, d, c, HOPKINS_INDEX));
        for _ in 0..n {
            let x = origin.0 + rng.unit() * side;
            let y = origin.1 + rng.unit() * side;
            let id = trees.len();
            trees.push(Tree { id, species: s, dbh: d, height: h, cr, fcw, x, y, vigor: 1.0, born: 0 });
        }
    }
    trees
}

/// Generate the default stand (seed 0, origin 0,0). Growth results do not depend on positions.
pub fn generate(ba_target: f64, mix: &[f64; N_SPECIES]) -> Vec<Tree> {
    generate_seeded(ba_target, mix, 0, (0.0, 0.0))
}
