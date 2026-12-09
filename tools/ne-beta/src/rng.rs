//! Counter-based random streams (T06), built on SplitMix64.
//!
//! `u01(seed, stream, year, entity, draw)` is a pure function of its arguments.
//! Each (stream, year, entity, draw) gets its own value, so adding a tree does
//! not change any other tree's draws (SPEC §2.4). No state is carried between
//! calls.

/// Independent random streams. The tag is fixed; never renumber an existing stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u64)]
pub enum Stream {
    /// Mortality draws (per tree, per year).
    Mortality = 1,
    /// Seed arrival draws (per seedling site, per year).
    SeedArrival = 2,
    /// Mast-year draws (per year, entity = 0).
    Mast = 3,
    /// Seed placement (per seed, per year).
    Placement = 4,
    /// Sun direction jitter (per stratum, per year).
    SunJitter = 5,
    /// Sky rotation azimuth (per year, entity = 0).
    SkyRotation = 6,
    /// Seedling survival (per seedling, entity = seedling id). Added in WAVE3 (approved).
    SeedlingSurvival = 7,
    /// Handover (per seedling). Reserved in WAVE3 (approved). Handover draws no random numbers today.
    Handover = 8,
}

const GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// SplitMix64 mixing step: advance by the golden gamma, then finalise.
pub fn splitmix64(state: u64) -> u64 {
    let mut z = state.wrapping_add(GAMMA);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// 64-bit draw for one (seed, stream, year, entity, draw) counter.
pub fn u64_draw(seed: u64, stream: Stream, year: i32, entity: u64, draw: u64) -> u64 {
    let mut h = splitmix64(seed);
    h = splitmix64(h ^ stream as u64);
    h = splitmix64(h ^ (year as i64 as u64));
    h = splitmix64(h ^ entity);
    splitmix64(h ^ draw)
}

/// Uniform draw in `[0, 1)` with 53 random bits.
pub fn u01(seed: u64, stream: Stream, year: i32, entity: u64, draw: u64) -> f64 {
    (u64_draw(seed, stream, year, entity, draw) >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// χ² statistic of `n` draws over `bins` equal bins.
    fn chi_square(values: impl Iterator<Item = f64>, bins: usize, n: usize) -> f64 {
        let mut counts = vec![0usize; bins];
        for v in values {
            assert!((0.0..1.0).contains(&v), "draw {v} outside [0, 1)");
            counts[(v * bins as f64) as usize] += 1;
        }
        let expected = n as f64 / bins as f64;
        counts
            .iter()
            .map(|&c| {
                let d = c as f64 - expected;
                d * d / expected
            })
            .sum()
    }

    #[test]
    fn uniform_chi_square_over_entities() {
        // 10 bins, 9 degrees of freedom. Critical value at p = 0.001 is 27.88.
        let n = 100_000usize;
        let stat = chi_square(
            (0..n as u64).map(|e| u01(20_261_208, Stream::Mortality, 7, e, 0)),
            10,
            n,
        );
        assert!(stat < 27.88, "chi-square {stat} too large");
    }

    #[test]
    fn uniform_chi_square_over_draw_index_and_years() {
        let n = 100_000usize;
        let stat = chi_square(
            (0..n as u64).map(|d| u01(1, Stream::SunJitter, (d % 50) as i32, 3, d)),
            10,
            n,
        );
        assert!(stat < 27.88, "chi-square {stat} too large");
    }

    #[test]
    fn adding_a_tree_leaves_other_draws_unchanged() {
        let ids3 = [11u64, 12, 13];
        let ids4 = [11u64, 12, 13, 14];
        let draws = |ids: &[u64]| -> Vec<f64> {
            ids.iter()
                .flat_map(|&e| (0..5).map(move |d| u01(99, Stream::Mortality, 3, e, d)))
                .collect()
        };
        let before = draws(&ids3);
        let after = draws(&ids4);
        assert_eq!(&after[..before.len()], &before[..]);
    }

    #[test]
    fn every_counter_component_changes_the_draw() {
        let base = u64_draw(5, Stream::Mortality, 2, 9, 0);
        assert_ne!(base, u64_draw(6, Stream::Mortality, 2, 9, 0));
        assert_ne!(base, u64_draw(5, Stream::SeedArrival, 2, 9, 0));
        assert_ne!(base, u64_draw(5, Stream::Mortality, 3, 9, 0));
        assert_ne!(base, u64_draw(5, Stream::Mortality, 2, 10, 0));
        assert_ne!(base, u64_draw(5, Stream::Mortality, 2, 9, 1));
    }

    #[test]
    fn same_counter_same_draw() {
        assert_eq!(
            u01(7, Stream::Placement, 4, 1, 2),
            u01(7, Stream::Placement, 4, 1, 2)
        );
    }
}
