//! Crown-envelope light model: geometry, ray chords, shadows and wrap.

use ne_engine::light::{relative_light, LightMode};
use ne_engine::sphere::{envelope, ray_ellipsoid_chord, relative_light_sphere, Bvh, Envelope, Shade};
use ne_engine::Tree;

fn tree(id: usize, species: usize, x: f64, y: f64, dbh: f64, height: f64, cr: Option<f64>, fcw: Option<f64>) -> Tree {
    Tree { id, species, dbh, height, cr, fcw, x, y, vigor: 1.0, born: 0 }
}

#[test]
fn chord_through_unit_sphere_is_its_diameter() {
    let e = Envelope { x: 0.0, y: 0.0, zc: 0.0, r: 2.0, hz: 2.0 };
    let c = ray_ellipsoid_chord([-10.0, 0.0, 0.0], [1.0, 0.0, 0.0], &e);
    assert!((c - 4.0).abs() < 1e-9, "chord {c}");
    // a ray that misses
    assert_eq!(ray_ellipsoid_chord([-10.0, 5.0, 0.0], [1.0, 0.0, 0.0], &e), 0.0);
    // a ray starting inside exits at the far side only
    let c_in = ray_ellipsoid_chord([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], &e);
    assert!((c_in - 2.0).abs() < 1e-9, "inside chord {c_in}");
}

#[test]
fn crown_ratio_sets_crown_base_pasture_vs_forest() {
    // same height (60 ft), same DBH; pasture oak-like crown ratio 80%, forest 35%
    let pasture = tree(0, 3, 0.0, 0.0, 16.0, 60.0, Some(80.0), Some(40.0));
    let forest = tree(1, 3, 0.0, 0.0, 16.0, 60.0, Some(35.0), Some(40.0));
    let p = envelope(&pasture, None);
    let f = envelope(&forest, None);
    let h = 60.0 * 0.3048;
    let p_base = p.zc - p.hz;
    let f_base = f.zc - f.hz;
    assert!((p_base - 0.2 * h).abs() < 1e-9, "pasture base {p_base}");
    assert!((f_base - 0.65 * h).abs() < 1e-9, "forest base {f_base}");
    // the forest crown sits higher on the bole: the lower trunk is bare
    assert!(f_base > p_base);
}

#[test]
fn isolated_tree_gets_full_light_in_sphere_mode() {
    let trees = vec![tree(0, 0, 100.0, 100.0, 10.0, 60.0, Some(50.0), Some(18.0))];
    let l = relative_light_sphere(&trees, None);
    assert!((l[0].growth - 1.0).abs() < 1e-12, "{}", l[0].growth);
}

#[test]
fn ray_towards_a_crown_is_blocked() {
    // receiver ellipsoid at origin, shader ellipsoid placed on a ray pointing up and south
    let recv = Envelope { x: 0.0, y: 0.0, zc: 5.0, r: 2.0, hz: 2.0 };
    let shader = Envelope { x: 0.0, y: -6.0, zc: 13.0, r: 3.0, hz: 3.0 };
    let shades = vec![
        Shade { owner: 0, own: true, env: recv, k_m: 0.1, evergreen: false },
        Shade { owner: 1, own: true, env: shader, k_m: 0.1, evergreen: false },
    ];
    let bvh = Bvh::build(shades);
    let d = [0.0, -std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2];
    let (tau, tau_ev) = bvh.optical_depth([0.0, 0.0, 5.0], d, 0);
    assert!(tau > 0.0, "ray should be blocked");
    assert_eq!(tau_ev, 0.0, "non-evergreen shader must not count in leaf-off tau");
    // the same ray in the opposite direction is not blocked
    let (tau_up_north, _) = bvh.optical_depth([0.0, 0.0, 5.0], [0.0, 0.707, 0.707], 0);
    assert_eq!(tau_up_north, 0.0);
}

#[test]
fn wrap_lets_tree_across_block_edge_shade_its_neighbour() {
    let side_m = 200.0;
    let to_ft = |m: f64| m / 0.3048;
    let tall = tree(0, 3, to_ft(side_m - 1.0), to_ft(100.0), 14.0, 70.0, Some(50.0), Some(30.0));
    let short = tree(1, 0, to_ft(1.0), to_ft(100.0), 6.0, 40.0, Some(50.0), Some(14.0));
    let trees = vec![tall, short];
    let open = relative_light_sphere(&trees, None);
    let torus = relative_light_sphere(&trees, Some(side_m));
    assert!((open[1].growth - 1.0).abs() < 1e-12, "no wrap: far apart");
    assert!(torus[1].growth < 1.0, "wrap: the copy across the edge shades: {}", torus[1].growth);
}

#[test]
fn sphere_mode_is_selectable_in_the_light_dispatch() {
    let trees = vec![tree(0, 0, 100.0, 100.0, 10.0, 60.0, Some(50.0), Some(18.0))];
    let a = relative_light(&trees, LightMode::Sphere, None);
    assert!((a[0].growth - 1.0).abs() < 1e-12);
}
