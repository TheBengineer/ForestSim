//! The summer light: direct sun at a fixed altitude, with the stand as a torus so that a crown
//! at one edge shades the floor at the other.

use ne_engine::light::{relative_light, LightMode};
use ne_engine::{generator, Tree};

fn tree(id: usize, x: f64, y: f64, height: f64, dbh: f64, fcw: f64) -> Tree {
    Tree { id, species: 0, dbh, height, cr: Some(60.0), fcw: Some(fcw), x, y, vigor: 1.0, born: 0 }
}

#[test]
fn a_tree_at_one_edge_shades_the_floor_at_the_other_only_when_wrapped() {
    let side_ft = generator::block_side_ft();
    let side_m = side_ft * 0.3048;
    // a tall crown near the north edge, a small tree near the south edge: the sun (from the
    // south, 60 degrees up) casts the tall crown's shadow north, across the edge, onto the small one
    let tall = tree(0, 60.0, side_ft - 2.0, 80.0, 20.0, 30.0);
    let small = tree(1, 60.0, 40.0, 10.0, 4.0, 6.0);
    let trees = vec![tall, small];
    let wrapped = relative_light(&trees, LightMode::Summer, Some(side_m));
    let open = relative_light(&trees, LightMode::Summer, None);
    assert!(wrapped[1].growth < 0.95, "wrapped floor light {} should be shaded across the edge", wrapped[1].growth);
    assert!((open[1].growth - 1.0).abs() < 1e-9, "unwrapped floor light {} should not see the far edge", open[1].growth);
}

#[test]
fn the_summer_sun_is_about_sixty_degrees_up() {
    let s = ne_engine::light::summer_samples();
    assert_eq!(s.len(), 3);
    for sample in &s {
        assert!((sample.alt_rad.to_degrees() - 60.0).abs() < 1e-9);
    }
}
