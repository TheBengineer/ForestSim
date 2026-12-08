//! Light layer checks: geometry, seasons, and the growth effect. Placeholder constants apply.

use ne_engine::light::{relative_light, LightMode};
use ne_engine::Tree;

fn tree(id: usize, species: usize, x: f64, y: f64, dbh: f64, height: f64) -> Tree {
    Tree { id, species, dbh, height, cr: None, fcw: None, x, y, vigor: 1.0, born: 0 }
}

#[test]
fn isolated_tree_gets_full_light() {
    let trees = vec![tree(0, 0, 100.0, 100.0, 10.0, 60.0)];
    let l = relative_light(&trees, LightMode::Flat, None);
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
    let l = relative_light(&trees, LightMode::Flat, None);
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
    let l = relative_light(&trees, LightMode::Flat, None);
    assert!((l[0].leaf_off - 1.0).abs() < 1e-12, "deciduous shade should not cast in leaf-off");
}

#[test]
fn evergreen_shade_persists_in_leaf_off_months() {
    let trees = vec![
        tree(0, 0, 100.0, 100.0, 6.0, 40.0),   // deciduous target
        tree(1, 5, 102.0, 100.0, 14.0, 70.0),  // hemlock (evergreen) shader
    ];
    let l = relative_light(&trees, LightMode::Flat, None);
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
    run_full(&mut off, 60.0, 10, Options { light: LightMode::Off, ..Options::default() }, |_, _, _, _| {});
    run_full(&mut on, 60.0, 10, Options { light: LightMode::Flat, ..Options::default() }, |_, _, _, _| {});
    // shaded tree grows less with light on; open tree is unchanged (light 1)
    assert!(on[0].dbh < off[0].dbh, "shaded tree: on {} vs off {}", on[0].dbh, off[0].dbh);
    assert!((on[2].dbh - off[2].dbh).abs() < 1e-9, "open tree should be unaffected");
}

// ---- sun mode and wrap ----
use ne_engine::light::{shadow_overlap, sun_samples, SunSample};

#[test]
fn sun_altitude_matches_solstice_values_at_45n() {
    let s = sun_samples();
    // cot(altitude): December noon ~21.7 deg -> cot ~2.5; June noon ~68 deg -> cot ~0.4
    let dec_noon = s.iter().filter(|x| x.month == 12).map(|x| x.cot_alt).fold(f64::INFINITY, f64::min);
    let jun_noon = s.iter().filter(|x| x.month == 6).map(|x| x.cot_alt).fold(f64::INFINITY, f64::min);
    assert!((dec_noon - 2.5).abs() < 0.15, "December noon cot {dec_noon}");
    assert!((jun_noon - 0.4).abs() < 0.05, "June noon cot {jun_noon}");
}

#[test]
fn shadow_falls_away_from_the_sun() {
    // receiver at origin, crown radius 2.5 m, mid height 10 m; shader 30 m higher, 26 m south.
    // Sun in the south at 45 deg: the shadow lands 30 m north, on the receiver.
    let south = SunSample { toward_sun: (0.0, -1.0), cot_alt: 1.0, alt_rad: std::f64::consts::FRAC_PI_4, month: 6 };
    let north = SunSample { toward_sun: (0.0, 1.0), cot_alt: 1.0, alt_rad: std::f64::consts::FRAC_PI_4, month: 6 };
    let shader = (0.0, -26.0, 40.0, 3.0);
    let ov_south = shadow_overlap((0.0, 0.0, 2.5), shader, 10.0, &south, None);
    let ov_north = shadow_overlap((0.0, 0.0, 2.5), shader, 10.0, &north, None);
    assert!(ov_south > 0.0, "sun from the south should shade the receiver");
    assert!(ov_north == 0.0, "sun from the north should not: shadow falls south");
}

#[test]
fn wrap_makes_opposite_edges_neighbours() {
    let l_m = 200.0;
    let to_ft = |m: f64| m / 0.3048;
    let a = Tree { id: 0, species: 0, dbh: 6.0, height: 40.0, cr: None, fcw: None, vigor: 1.0, born: 0,
                   x: to_ft(1.0), y: to_ft(100.0) };
    let b = Tree { id: 1, species: 3, dbh: 14.0, height: 70.0, cr: None, fcw: None, vigor: 1.0, born: 0,
                   x: to_ft(l_m - 1.0), y: to_ft(100.0) };
    let trees = vec![a, b];
    let open = relative_light(&trees, LightMode::Flat, None);
    let torus = relative_light(&trees, LightMode::Flat, Some(l_m));
    assert!((open[0].leaf_on - 1.0).abs() < 1e-12, "no wrap: edges are far apart");
    assert!(torus[0].leaf_on < 1.0, "wrap: the opposite-edge tree shades");
}

#[test]
fn sun_mode_lone_tree_full_light_and_shade_from_a_taller_neighbour() {
    let lone = vec![tree(0, 0, 100.0, 100.0, 6.0, 40.0)];
    let l = relative_light(&lone, LightMode::Sun, None);
    assert!((l[0].growth - 1.0).abs() < 1e-12);
    // taller neighbour placed to the south, overlapping in plan
    let pair = vec![
        tree(0, 0, 100.0, 100.0, 6.0, 40.0),
        tree(1, 3, 100.0, 96.0, 14.0, 70.0),
    ];
    let p = relative_light(&pair, LightMode::Sun, None);
    assert!(p[0].growth < 1.0, "shaded deciduous tree in sun mode: {}", p[0].growth);
    assert!((p[1].growth - 1.0).abs() < 1e-12);
}
