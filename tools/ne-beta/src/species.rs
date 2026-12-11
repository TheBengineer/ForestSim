//! Species list and crown-cell shape (T02).
//!
//! The v1 species are those of PLAN_V4 §5. Crown cell shape follows SPEC_BETA
//! §12 item 2: deciduous crowns 3 shells × 4 slices, hemlock 1 × 4.

/// A v1 species. Stable code strings are used in the registry and in output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Species {
    SugarMaple,
    AmericanBeech,
    YellowBirch,
    RedMaple,
    WhiteAsh,
    RedOak,
    EasternHemlock,
    WhitePine,
}

impl Species {
    /// All v1 species, in a fixed order.
    pub const ALL: [Species; 8] = [
        Species::SugarMaple,
        Species::AmericanBeech,
        Species::YellowBirch,
        Species::RedMaple,
        Species::WhiteAsh,
        Species::RedOak,
        Species::EasternHemlock,
        Species::WhitePine,
    ];

    /// Stable lowercase code used in registry, parameter and output files.
    pub fn code(self) -> &'static str {
        match self {
            Species::SugarMaple => "sugar_maple",
            Species::AmericanBeech => "american_beech",
            Species::YellowBirch => "yellow_birch",
            Species::RedMaple => "red_maple",
            Species::WhiteAsh => "white_ash",
            Species::RedOak => "red_oak",
            Species::EasternHemlock => "eastern_hemlock",
            Species::WhitePine => "white_pine",
        }
    }

    /// Parse a code produced by [`Species::code`].
    pub fn from_code(code: &str) -> Option<Species> {
        Species::ALL.iter().copied().find(|s| s.code() == code)
    }

    /// True for the opaque-crowned conifers (hemlock, white pine).
    pub fn is_conifer(self) -> bool {
        matches!(self, Species::EasternHemlock | Species::WhitePine)
    }

    /// Sawtimber DBH threshold, cm (FIA: hardwoods 11.0 in, softwoods 9.0 in).
    pub fn saw_dbh_min_cm(self) -> f64 {
        if self.is_conifer() {
            22.86
        } else {
            27.94
        }
    }

    /// Crown cell shape as `(n_shell, n_slice)`.
    ///
    /// Hemlock is 1 × 4. All other species are 3 × 4. White pine uses the
    /// deciduous default; this choice is recorded as an open question.
    pub fn crown_shape(self) -> (u8, u8) {
        self.crown_shape_with(3, 4)
    }

    /// Crown cell grid `(shells, slices)` with `shell` shells and `slice` height slices
    /// for a broadleaf crown (registry `crown_cells_shell`, `crown_cells_slice`). An
    /// eastern hemlock is a cone, which has one shell whatever `shell` is.
    pub fn crown_shape_with(self, shell: u8, slice: u8) -> (u8, u8) {
        match self {
            Species::EasternHemlock => (1, slice),
            _ => (shell, slice),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip() {
        for s in Species::ALL {
            assert_eq!(Species::from_code(s.code()), Some(s));
        }
        assert_eq!(Species::from_code("not_a_species"), None);
    }

    #[test]
    fn hemlock_has_one_shell() {
        assert_eq!(Species::EasternHemlock.crown_shape(), (1, 4));
        assert_eq!(Species::SugarMaple.crown_shape(), (3, 4));
    }
}
