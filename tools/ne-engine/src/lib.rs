//! Parallel NE stand growth engine. Port of `docs/notes/python-simulator-retired.md` (reference) and
//! `docs/notes/python-simulator-retired.md`. Constants are copied from `docs/notes/python-simulator-retired.md`; each
//! value's status is recorded there. Light layer and mortality are not implemented (off).
//!
//! Units: DBH in, height ft, basal area ft2 (per tree) and ft2/ac (per stand), ABAG ft2/yr.

pub mod batch;
pub mod constants;
pub mod generator;
pub mod growth;
pub mod light;
pub mod params;
pub mod placeholders;
pub mod sphere;
pub mod wasm;

/// One stem.
#[derive(Clone, Debug)]
pub struct Tree {
    /// Stable id within the stand (index at generation); survives mortality.
    pub id: usize,
    /// Index into `constants::SPECIES`.
    pub species: usize,
    pub dbh: f64,
    pub height: f64,
    /// Crown ratio, percent; `None` where the species has no crown-ratio coefficients.
    pub cr: Option<f64>,
    /// Crown width, ft; `None` where the species has no crown-width row.
    pub fcw: Option<f64>,
    /// Position in the stand's block, ft (block side = sqrt(43560 * ACRES)); stand origin added
    /// by the batch runner. Used for rendering only; growth does not depend on position.
    pub x: f64,
    pub y: f64,
    /// Vigor, 0 (dead) to 1 (healthy). Falls in shade; below VIGOR_DECLINE the tree is declining.
    pub vigor: f64,
    /// First year the tree stood (0 for trees at generation; the establishment year for seedlings).
    pub born: u32,
}

/// Stand summary per acre.
#[derive(Clone, Copy, Debug)]
pub struct Summary {
    pub year: u32,
    pub tpa: f64,
    pub ba: f64,
    pub saw_ba: f64,
    pub qmd: f64,
    pub mean_ht: f64,
    /// Trees per acre with DBH of 5 in and up (the FIA tally basis).
    pub tpa5: f64,
    /// Mean height of trees with DBH of 5 in and up, ft (0 if none).
    pub mean_ht5: f64,
    /// Basal area per acre and quadratic mean diameter of trees 5 in and up (the FIA basis).
    pub ba5: f64,
    pub qmd5: f64,
}
