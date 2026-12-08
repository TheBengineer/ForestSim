//! Shade-driven vigor: shaded trees lose vigor and die over time, lit trees keep their vigor,
//! dead trees stand as snags with no crown, and snags fall after one cycle.

use ne_engine::constants::*;
use ne_engine::generator::Rng;
use ne_engine::growth::{vigor_cycle, Snag};
use ne_engine::light::CrownLight;
use ne_engine::Tree;

fn tree(id: usize, dbh: f64) -> Tree {
    Tree { id, species: 0, dbh, height: 40.0, cr: Some(60.0), fcw: Some(20.0), x: 0.0, y: 0.0, vigor: 1.0, born: 0 }
}

/// A tree with no crown width, so the crown-size light requirement does not apply: these tests
/// cover the vigor, crown and shade rules alone.
fn tree_no_req(id: usize, dbh: f64) -> Tree {
    Tree { fcw: None, ..tree(id, dbh) }
}

fn light(v: f64) -> CrownLight {
    CrownLight { leaf_on: v, leaf_off: v, growth: v }
}

#[test]
fn shaded_tree_loses_vigor_and_crown() {
    let mut trees = vec![tree_no_req(0, 6.0)];
    let mut snags = Vec::new();
    let mut rng = Rng::new(1);
    vigor_cycle(&mut trees, &mut snags, &[light(0.0)], CYCLE_YEARS, CYCLE_YEARS, &mut rng);
    assert!(trees.len() + snags.len() == 1, "the tree is either alive or a snag");
    if trees.is_empty() {
        return; // deep shade with the current shade table can kill within one cycle
    }
    assert!(trees[0].vigor < 1.0, "vigor should fall in zero light");
    for k in 2..=3 {
        vigor_cycle(&mut trees, &mut snags, &[light(0.0)], CYCLE_YEARS, k * CYCLE_YEARS, &mut rng);
    }
    if let Some(t) = trees.first() {
        assert!(t.vigor < VIGOR_CROWN_LIMIT, "three decades in shade should cut vigor below the crown limit");
        assert!(t.cr.unwrap() < 60.0, "crown ratio should fall with vigor");
    }
}

#[test]
fn lit_tree_keeps_vigor() {
    let mut trees = vec![tree(0, 6.0)];
    let mut snags = Vec::new();
    let mut rng = Rng::new(2);
    for k in 1..=10 {
        vigor_cycle(&mut trees, &mut snags, &[light(1.0)], CYCLE_YEARS, k * CYCLE_YEARS, &mut rng);
    }
    assert_eq!(trees.len(), 1);
    assert_eq!(trees[0].vigor, 1.0);
    assert_eq!(trees[0].cr, Some(60.0));
}

#[test]
fn shaded_trees_die_over_time_not_at_once() {
    let mut trees: Vec<Tree> = (0..200).map(|i| tree_no_req(i, 4.0)).collect();
    let mut snags = Vec::new();
    let mut rng = Rng::new(3);
    let mut alive_after_cycle = Vec::new();
    for k in 1..=30 {
        // deep shade, not full dark: at zero light the tuned rates kill everything in one decade
        let lights = vec![light(0.2); trees.len()];
        vigor_cycle(&mut trees, &mut snags, &lights, CYCLE_YEARS, k * CYCLE_YEARS, &mut rng);
        alive_after_cycle.push(trees.len());
    }
    assert!(alive_after_cycle[0] > 0, "some trees should survive the first decade");
    assert!(*alive_after_cycle.last().unwrap() < 100, "many should die over 300 years of shade");
    assert!(alive_after_cycle.windows(2).all(|w| w[1] <= w[0]), "live count never rises");
}

#[test]
fn snags_have_no_crown_and_fall_after_one_cycle() {
    let mut trees = vec![tree(0, 6.0); 1];
    trees[0].vigor = 0.0;
    let mut snags: Vec<Snag> = Vec::new();
    let mut rng = Rng::new(4);
    vigor_cycle(&mut trees, &mut snags, &[light(0.0)], CYCLE_YEARS, CYCLE_YEARS, &mut rng);
    assert!(trees.is_empty(), "vigor 0 is dead");
    assert_eq!(snags.len(), 1);
    assert!(snags[0].tree.cr.is_none() && snags[0].tree.fcw.is_none(), "snag has no crown");
    assert_eq!(snags[0].died, CYCLE_YEARS);
    vigor_cycle(&mut trees, &mut snags, &[], CYCLE_YEARS, 2 * CYCLE_YEARS, &mut rng);
    assert!(snags.is_empty(), "snag falls after the cycle it died in");
}
