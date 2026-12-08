//! Density-dependent mortality and seedling establishment (placeholder values; see constants).

use ne_engine::batch::{grid, run_batch};
use ne_engine::constants::*;
use ne_engine::generator::{generate_seeded, Rng};
use ne_engine::growth::{
    density_annual_mortality, density_mortality_cycle, floor_light, run_full, stand_sdi, Options,
};
use ne_engine::Tree;

/// `n_per_acre` trees of one DBH and height, spread over the 10-acre block.
fn uniform_stand(n_per_acre: f64, dbh: f64) -> Vec<Tree> {
    let n = (n_per_acre * ACRES).round() as usize;
    (0..n)
        .map(|id| Tree { id, species: 0, dbh, height: 30.0, cr: None, fcw: None, x: 0.0, y: 0.0, vigor: 1.0, born: 0 })
        .collect()
}

#[test]
fn sdi_of_uniform_stand_matches_reineke_form() {
    // 400 trees/ac at 10 in: SDI = 400 * (10/10)^1.605 = 400
    let t = uniform_stand(400.0, 10.0);
    assert!((stand_sdi(&t) - 400.0).abs() < 1e-6, "sdi {}", stand_sdi(&t));
    assert_eq!(stand_sdi(&[]), 0.0);
}

#[test]
fn density_mortality_is_background_below_onset_and_rises_above() {
    let below = density_annual_mortality(DD_ONSET_RD * SDI_MAX * 0.9);
    assert!((below - BACKGROUND_MORT_PER_YEAR).abs() < 1e-12, "below onset {below}");
    let mut last = below;
    for k in 1..=10 {
        let sdi = SDI_MAX * (0.55 + 0.045 * k as f64);
        let p = density_annual_mortality(sdi);
        assert!(p >= last - 1e-12, "not monotone at sdi {sdi}");
        last = p;
    }
    let full = density_annual_mortality(SDI_MAX);
    assert!((full - (BACKGROUND_MORT_PER_YEAR + DD_RATE_PER_YEAR)).abs() < 1e-9, "full {full}");
}

#[test]
fn dense_stand_thins_more_than_open_stand_over_a_decade() {
    // Full density (SDI = SDI_MAX): survivors over 10 years should follow ~ (1-p)^10.
    let mut dense = uniform_stand(400.0, 10.0);
    let n0 = dense.len() as f64;
    density_mortality_cycle(&mut dense, 10, &mut Rng::new(7));
    let surv_dense = dense.len() as f64 / n0;
    let expected = (1.0 - (BACKGROUND_MORT_PER_YEAR + DD_RATE_PER_YEAR)).powi(10);
    assert!((surv_dense - expected).abs() < 0.03, "dense survival {surv_dense} vs {expected}");

    // Open stand (SDI about a quarter of SDI_MAX): background only, so survival is near 98%.
    let mut open = uniform_stand(100.0, 10.0);
    let n1 = open.len() as f64;
    density_mortality_cycle(&mut open, 10, &mut Rng::new(7));
    let surv_open = open.len() as f64 / n1;
    assert!(surv_open > 0.95, "open survival {surv_open}");
}

#[test]
fn floor_light_is_full_sun_with_no_trees_and_drops_with_cover() {
    assert_eq!(floor_light(&[]), 1.0);
    let sparse = floor_light(&uniform_stand(20.0, 8.0));
    let dense = floor_light(&uniform_stand(400.0, 8.0));
    assert!(sparse > dense, "sparse {sparse} dense {dense}");
    assert!(dense > 0.0 && sparse <= 1.0);
}

#[test]
fn pasture_fills_with_seedlings_and_ids_stay_unique() {
    let opts = Options { establish: true, densdep: true, ..Options::default() };
    let mut trees: Vec<Tree> = Vec::new();
    let rows = run_full(&mut trees, SITE_INDEX_BASE, 60, opts, |_, _, _, _| {});
    assert!(!trees.is_empty(), "pasture should be colonised in 60 years");
    assert!(rows.iter().all(|r| r.tpa.is_finite() && r.ba.is_finite() && r.mean_ht.is_finite()));
    assert_eq!(rows[0].tpa, 0.0);
    let mut ids: Vec<usize> = trees.iter().map(|t| t.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), trees.len(), "tree ids must be unique within the stand");
    // seedlings enter at the placeholder size and every tree has a crown ratio in range
    assert!(trees.iter().all(|t| t.cr.map_or(true, |c| (10.0..=100.0).contains(&c))));
}

#[test]
fn establishment_adds_trees_to_an_existing_stand_with_unique_ids() {
    let base = generate_seeded(65.0, &MIX_DEFAULT, 3, (0.0, 0.0));
    let n0 = base.len();
    let max0 = base.iter().map(|t| t.id).max().unwrap();
    let mut trees = base;
    let opts = Options { establish: true, ..Options::default() };
    run_full(&mut trees, SITE_INDEX_BASE, 20, opts, |_, _, _, _| {});
    assert!(trees.len() > n0, "establishment should add seedlings");
    let mut ids: Vec<usize> = trees.iter().map(|t| t.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), trees.len());
    assert!(trees.iter().any(|t| t.id > max0));
}

#[test]
fn batch_pasture_runs_are_deterministic_across_threads() {
    let mut specs = grid(4);
    for s in specs.iter_mut() {
        s.ba_target = 0.0;
        s.densdep = true;
        s.establish = true;
    }
    let one = run_batch(&specs, 40, 1, true);
    let three = run_batch(&specs, 40, 3, true);
    let a: Vec<usize> = one.iter().map(|r| r.trees.len()).collect();
    let b: Vec<usize> = three.iter().map(|r| r.trees.len()).collect();
    assert_eq!(a, b);
    for (r1, r3) in one.iter().zip(three.iter()) {
        for (t1, t3) in r1.trees.iter().zip(r3.trees.iter()) {
            assert_eq!((t1.tree_id, t1.year), (t3.tree_id, t3.year));
            assert!((t1.x - t3.x).abs() < 1e-12 && (t1.dbh - t3.dbh).abs() < 1e-12);
        }
    }
}

#[test]
fn seed_comes_from_every_species_nearby_not_only_the_stand() {
    use ne_engine::growth::seed_shares;
    // A pure sugar maple stand (species 0) still gets every other species' seed from the
    // surroundings: each share is at least the even neighbour share.
    let pure_sm = uniform_stand(100.0, 10.0);
    let shares = seed_shares(&pure_sm);
    assert!((shares.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    for s in 1..8 {
        assert!(shares[s] >= SEED_NEIGHBOUR_SHARE * (1.0 - SEED_LOCAL_WEIGHT) - 1e-12, "species {s}");
    }
    assert!(shares[0] > shares[1], "own species weighted higher");
}

#[test]
fn pasture_is_seeded_by_all_eight_species_in_one_cycle() {
    let opts = Options { establish: true, ..Options::default() };
    let mut trees: Vec<Tree> = Vec::new();
    run_full(&mut trees, SITE_INDEX_BASE, 10, opts, |_, _, _, _| {});
    let mut present = [false; N_SPECIES];
    for t in &trees {
        present[t.species] = true;
    }
    assert!(present.iter().all(|&p| p), "species present after one cycle: {present:?}");
}
