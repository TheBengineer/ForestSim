//! Light layer checks: geometry, seasons, and the growth effect. Placeholder constants apply.

use ne_engine::light::relative_light;
use ne_engine::Tree;

fn tree(id: usize, species: usize, x: f64, y: f64, dbh: f64, height: f64) -> Tree {
    Tree { id, species, dbh, height, cr: None, fcw: None, x, y }
}

#[test]
fn isolated_tree_gets_full_light() {
    let trees = vec![tree(0, 0, 100.0, 100.0, 10.0, 60.0)];
    let l = relative_light(&trees);
    assert!((l[0].leaf_on - 1.0).abs() < 1e-12);
    assert!((l[0].growth - 1.0).abs() < 1e-12);
}

#[test]
fn tree_under_an_overlapping_taller_tree_is_shaded() {
    // Sugar maple (deciduous, index 0). Taller red maple (index 3) directly above, overlapping.
    let trees = vec![
        tree(0, 0, 100.0, 100.0, 6.0, 40.0),
        tree(1, 3, 102.0, 100.0, 14.0, 70.0),
    ];
    let l = relative_light(&trees);
    assert!(l[0].leaf_on < 1.0, "shaded tree must lose light: {}", l[0].leaf_on);
    assert!(l[0].leaf_on > 0.0);
    // the taller tree is not shaded by the shorter one
    assert!((l[1].leaf_on - 1.0).abs() < 1e-12);
}

#[test]
fn deciduous_shade_disappears_in_leaf_off_months() {
    let trees = vec![
        tree(0, 0, 100.0, 100.0, 6.0, 40.0),   // deciduous target
        tree(1, 3, 102.0, 100.0, 14.0, 70.0),  // deciduous shader
    ];
    let l = relative_light(&trees);
    assert!((l[0].leaf_off - 1.0).abs() < 1e-12, "deciduous shade should not cast in leaf-off");
}

#[test]
fn evergreen_shade_persists_in_leaf_off_months() {
    let trees = vec![
        tree(0, 0, 100.0, 100.0, 6.0, 40.0),   // deciduous target
        tree(1, 5, 102.0, 100.0, 14.0, 70.0),  // hemlock (evergreen) shader
    ];
    let l = relative_light(&trees);
    assert!(l[0].leaf_off < 1.0, "evergreen shade must persist: {}", l[0].leaf_off);
}

#[test]
fn light_on_slows_shaded_growth() {
    use ne_engine::growth::{run_full, Options};
    // two-tree stand: a shaded sugar maple under a tall red maple, plus an open tree
    let base = vec![
        tree(0, 0, 100.0, 100.0, 6.0, 40.0),
        tree(1, 3, 102.0, 100.0, 14.0, 70.0),
        tree(2, 0, 400.0, 400.0, 6.0, 40.0),
    ];
    let mut off = base.clone();
    let mut on = base.clone();
    run_full(&mut off, 60.0, 10, Options { mortality: false, light: false, seed: 0 }, |_, _, _| {});
    run_full(&mut on, 60.0, 10, Options { mortality: false, light: true, seed: 0 }, |_, _, _| {});
    // shaded tree grows less with light on; open tree is unchanged (light 1)
    assert!(on[0].dbh < off[0].dbh, "shaded tree: on {} vs off {}", on[0].dbh, off[0].dbh);
    assert!((on[2].dbh - off[2].dbh).abs() < 1e-9, "open tree should be unaffected");
}
