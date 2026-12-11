//! Registry format and parameter-file loader (T04).
//!
//! Registry: a CSV with the columns `name, unit, category, kind, value, lo, hi,
//! scale, species, source, page, status, note` (any order; all required).
//! `category` is 1..=6. `scale` is `linear` or `log`. `lo ≤ value ≤ hi`.
//!
//! Parameter file: `name = value` lines. `#` starts a comment. Blank lines are
//! allowed. The loader rejects unknown keys, duplicates, non-finite values and
//! values outside `[lo, hi]`. Keys that are not written take the registry value.
//!
//! Pending rows: a `fixed` row with status `ph` or `placeholder` (or `[ph]`)
//! may leave `value`, `lo` and `hi` blank. Such a row is valid in the registry
//! but unresolved: it is left out of the resolved parameter set, a parameter
//! file may not set it, and [`Params::get`] reports it as
//! [`ParamError::Unresolved`]. Every other row needs finite numbers.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Required registry columns, in canonical order.
pub const REGISTRY_COLUMNS: [&str; 13] = [
    "name", "unit", "category", "kind", "value", "lo", "hi", "scale", "species", "source", "page",
    "status", "note",
];

/// Parameter scale for sampling and reporting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scale {
    Linear,
    Log,
}

/// One registry row.
#[derive(Clone, Debug, PartialEq)]
pub struct RegistryRow {
    pub name: String,
    pub unit: String,
    /// Category 1..=6.
    pub category: u8,
    pub kind: String,
    /// Default (prior or fixed) value, in `unit`. `None` for a pending row.
    pub value: Option<f64>,
    /// Lower domain bound, in `unit`. `None` only for a pending row.
    pub lo: Option<f64>,
    /// Upper domain bound, in `unit`. `None` only for a pending row.
    pub hi: Option<f64>,
    pub scale: Scale,
    /// Species applicability (`all` or a species code).
    pub species: String,
    pub source: String,
    pub page: String,
    /// Calibration status, e.g. `sourced` or `[ph]` for a placeholder.
    pub status: String,
    pub note: String,
}

impl RegistryRow {
    /// True for a pending row: no value yet, so it cannot be resolved.
    pub fn is_pending(&self) -> bool {
        self.value.is_none()
    }

    /// The domain `[lo, hi]`, when both bounds are set (always true for a resolved row).
    pub fn domain(&self) -> Option<(f64, f64)> {
        match (self.lo, self.hi) {
            (Some(lo), Some(hi)) => Some((lo, hi)),
            _ => None,
        }
    }
}

/// True when a status allows a blank value on a fixed row: `ph`, `placeholder`,
/// or the bracketed form `[ph]`.
fn is_pending_status(status: &str) -> bool {
    let s = status.trim().trim_start_matches('[').trim_end_matches(']');
    s == "ph" || s == "placeholder"
}

/// A parsed registry. Names are unique.
#[derive(Clone, Debug, PartialEq)]
pub struct Registry {
    rows: BTreeMap<String, RegistryRow>,
    version: u64,
}

impl Registry {
    /// Parse and validate registry CSV text. Blank value, lo and hi are allowed
    /// only on pending rows (`fixed` with status `ph` or `placeholder`).
    pub fn parse(text: &str) -> Result<Registry, String> {
        let mut lines = text.lines().enumerate().filter(|(_, l)| {
            let t = l.trim();
            !t.is_empty() && !t.starts_with('#')
        });
        let (_, header_line) = lines.next().ok_or("registry is empty")?;
        let header = split_csv(header_line);
        let col = |name: &str| -> Result<usize, String> {
            header
                .iter()
                .position(|h| h.trim() == name)
                .ok_or_else(|| format!("registry is missing column '{name}'"))
        };
        let idx: Vec<usize> = REGISTRY_COLUMNS
            .iter()
            .map(|c| col(c))
            .collect::<Result<_, _>>()?;

        let mut rows = BTreeMap::new();
        for (lineno, line) in lines {
            let f = split_csv(line);
            let get = |k: usize| -> Result<String, String> {
                f.get(idx[k])
                    .map(|s| s.trim().to_string())
                    .ok_or_else(|| format!("line {}: too few fields", lineno + 1))
            };
            // A blank field is `None`; a non-blank field must be a finite number.
            let num = |k: usize| -> Result<Option<f64>, String> {
                let s = get(k)?;
                if s.is_empty() {
                    return Ok(None);
                }
                s.parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite())
                    .map(Some)
                    .ok_or_else(|| format!("line {}: '{}' is not a finite number", lineno + 1, s))
            };
            let name = get(0)?;
            let category: u8 = get(2)?
                .parse()
                .map_err(|_| format!("line {}: category must be an integer", lineno + 1))?;
            if !(1..=6).contains(&category) {
                return Err(format!("line {}: category must be 1..=6", lineno + 1));
            }
            let scale = match get(7)?.as_str() {
                "linear" => Scale::Linear,
                "log" => Scale::Log,
                other => return Err(format!("line {}: scale must be linear or log, got '{other}'", lineno + 1)),
            };
            let kind = get(3)?;
            let status = get(11)?;
            let value = num(4)?;
            let lo = num(5)?;
            let hi = num(6)?;
            let pending = kind == "fixed" && is_pending_status(&status);
            if name.is_empty() {
                return Err(format!("line {}: empty name", lineno + 1));
            }
            if value.is_none() && !pending {
                return Err(format!(
                    "{name}: blank value allowed only for fixed rows with status ph or placeholder"
                ));
            }
            if value.is_some() && (lo.is_none() || hi.is_none()) {
                return Err(format!("{name}: lo and hi are required when value is set"));
            }
            if !pending && (lo.is_none() || hi.is_none()) {
                return Err(format!("{name}: lo and hi are required"));
            }
            let row = RegistryRow {
                name: name.clone(),
                unit: get(1)?,
                category,
                kind,
                value,
                lo,
                hi,
                scale,
                species: get(8)?,
                source: get(9)?,
                page: get(10)?,
                status,
                note: get(12)?,
            };
            if let (Some(lo), Some(hi)) = (row.lo, row.hi) {
                if lo > hi {
                    return Err(format!("{name}: lo exceeds hi"));
                }
                if scale == Scale::Log && lo <= 0.0 {
                    return Err(format!("{name}: log-scale parameter needs lo > 0"));
                }
                if let Some(v) = row.value {
                    if v < lo || v > hi {
                        return Err(format!("{name}: default value outside [lo, hi]"));
                    }
                }
            } else if scale == Scale::Log {
                return Err(format!("{name}: log-scale parameter needs lo > 0"));
            }
            if rows.insert(name.clone(), row).is_some() {
                return Err(format!("duplicate registry name '{name}'"));
            }
        }
        Ok(Registry {
            rows,
            version: crate::output::fnv1a64(text.as_bytes()),
        })
    }

    /// Registry version: FNV-1a-64 of the registry file bytes.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Look up a row by name.
    pub fn get(&self, name: &str) -> Option<&RegistryRow> {
        self.rows.get(name)
    }

    /// All rows, sorted by name.
    pub fn rows(&self) -> impl Iterator<Item = &RegistryRow> {
        self.rows.values()
    }

    /// Number of rows.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// True when the registry has no rows.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Errors from the parameter loader.
#[derive(Clone, Debug, PartialEq)]
pub enum ParamError {
    /// A line that is not `name = value`. Holds the 1-based line number.
    Syntax(usize),
    /// A key that is not in the registry. Holds the line for a parameter file,
    /// or `None` when the name was looked up with [`Params::get`].
    UnknownKey(Option<usize>, String),
    /// A key set twice. Holds line and name.
    Duplicate(usize, String),
    /// A value that is not a finite number. Holds line and name.
    NotFinite(usize, String),
    /// A value outside its registry domain.
    OutOfDomain { name: String, value: f64, lo: f64, hi: f64 },
    /// A pending registry row (no value yet). A parameter file may not set it,
    /// and [`Params::get`] refuses to return a value for it.
    Unresolved(String),
}

impl fmt::Display for ParamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParamError::Syntax(l) => write!(f, "line {l}: expected 'name = value'"),
            ParamError::UnknownKey(Some(l), n) => write!(f, "line {l}: unknown key '{n}'"),
            ParamError::UnknownKey(None, n) => write!(f, "unknown key '{n}'"),
            ParamError::Duplicate(l, n) => write!(f, "line {l}: '{n}' set more than once"),
            ParamError::NotFinite(l, n) => write!(f, "line {l}: '{n}' is not a finite number"),
            ParamError::OutOfDomain { name, value, lo, hi } => {
                write!(f, "'{name}' = {value} is outside [{lo}, {hi}]")
            }
            ParamError::Unresolved(n) => {
                write!(f, "'{n}' is pending in the registry (no value yet) and cannot be set or used")
            }
        }
    }
}

impl std::error::Error for ParamError {}

/// Resolved parameter set: every resolved registry name maps to a value.
/// Pending rows are not in the set; they are remembered so that lookups
/// can say why they have no value.
///
/// The set also records every registry name that the engine reads through
/// [`Params::get`] (and so through [`Params::value_or`]). Reading the set for
/// output (`iter`, `to_text`, `hash_hex`) is not a read. The record is used to
/// refuse a `--set` name that the selected light model never reads.
#[derive(Clone, Debug)]
pub struct Params {
    values: BTreeMap<String, f64>,
    pending: BTreeSet<String>,
    reads: RefCell<BTreeSet<String>>,
}

/// Equality is over the parameter values only; the read record is not part of it.
impl PartialEq for Params {
    fn eq(&self, other: &Params) -> bool {
        self.values == other.values && self.pending == other.pending
    }
}

impl Params {
    /// Parse a parameter file against a registry.
    pub fn parse(text: &str, registry: &Registry) -> Result<Params, ParamError> {
        let mut values: BTreeMap<String, f64> = BTreeMap::new();
        let mut pending = BTreeSet::new();
        for row in registry.rows() {
            match row.value {
                Some(v) => {
                    values.insert(row.name.clone(), v);
                }
                None => {
                    pending.insert(row.name.clone());
                }
            }
        }
        let mut seen = BTreeSet::new();
        for (i, raw) in text.lines().enumerate() {
            let lineno = i + 1;
            let line = match raw.find('#') {
                Some(p) => &raw[..p],
                None => raw,
            }
            .trim();
            if line.is_empty() {
                continue;
            }
            let (k, v) = line.split_once('=').ok_or(ParamError::Syntax(lineno))?;
            let name = k.trim();
            if name.is_empty() {
                return Err(ParamError::Syntax(lineno));
            }
            let row = registry
                .get(name)
                .ok_or_else(|| ParamError::UnknownKey(Some(lineno), name.to_string()))?;
            if row.is_pending() {
                return Err(ParamError::Unresolved(name.to_string()));
            }
            if !seen.insert(name.to_string()) {
                return Err(ParamError::Duplicate(lineno, name.to_string()));
            }
            let value: f64 = v
                .trim()
                .parse()
                .map_err(|_| ParamError::Syntax(lineno))?;
            if !value.is_finite() {
                return Err(ParamError::NotFinite(lineno, name.to_string()));
            }
            if let Some((lo, hi)) = row.domain() {
                if value < lo || value > hi {
                    return Err(ParamError::OutOfDomain { name: name.to_string(), value, lo, hi });
                }
            }
            values.insert(name.to_string(), value);
        }
        Ok(Params { values, pending, reads: RefCell::new(BTreeSet::new()) })
    }

    /// Value of a parameter. `UnknownKey` for a name not in the registry;
    /// `Unresolved` for a pending registry row.
    pub fn get(&self, name: &str) -> Result<f64, ParamError> {
        if let Some(v) = self.values.get(name) {
            self.note_read(name);
            return Ok(*v);
        }
        if self.pending.contains(name) {
            self.note_read(name);
            return Err(ParamError::Unresolved(name.to_string()));
        }
        Err(ParamError::UnknownKey(None, name.to_string()))
    }

    fn note_read(&self, name: &str) {
        self.reads.borrow_mut().insert(name.to_string());
    }

    /// True when the engine has read this registry name through [`Params::get`] or
    /// [`Params::value_or`] since the set was parsed (or cloned). A name that is not
    /// in the registry is never read.
    pub fn was_read(&self, name: &str) -> bool {
        self.reads.borrow().contains(name)
    }

    /// Value of a parameter, or `default` when the name is not in the registry.
    /// A pending registry row is an error, not a silent default.
    pub fn value_or(&self, name: &str, default: f64) -> Result<f64, String> {
        match self.get(name) {
            Ok(v) => Ok(v),
            Err(ParamError::UnknownKey(..)) => Ok(default),
            Err(e) => Err(e.to_string()),
        }
    }

    /// All resolved values, sorted by name.
    pub fn iter(&self) -> impl Iterator<Item = (&str, f64)> {
        self.values.iter().map(|(k, v)| (k.as_str(), *v))
    }

    /// Canonical text: one `name = value` line per registry name, sorted,
    /// values with Rust's shortest round-trip `f64` format. Used for hashing.
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        for (k, v) in &self.values {
            s.push_str(&format!("{k} = {v}\n"));
        }
        s
    }

    /// FNV-1a-64 hash of [`Params::to_text`], as 16 lowercase hex digits.
    pub fn hash_hex(&self) -> String {
        crate::output::fnv_hex(crate::output::fnv1a64(self.to_text().as_bytes()))
    }
}

/// Split one CSV line. Supports double-quoted fields with `""` escapes.
fn split_csv(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_q = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, in_q) {
            ('"', true) if chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            ('"', _) => in_q = !in_q,
            (',', false) => out.push(std::mem::take(&mut cur)),
            (ch, _) => cur.push(ch),
        }
    }
    out.push(cur);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const REG: &str = include_str!("../tests/fixtures/registry_example.csv");

    fn registry() -> Registry {
        Registry::parse(REG).expect("example registry must parse")
    }

    #[test]
    fn example_registry_parses_four_rows() {
        let r = registry();
        assert_eq!(r.len(), 4);
        assert_eq!(r.get("fertility").unwrap().scale, Scale::Linear);
        assert_eq!(r.get("seed_input").unwrap().scale, Scale::Log);
        assert!(r.get("example_pending").unwrap().is_pending());
    }

    #[test]
    fn unknown_key_is_rejected() {
        let err = Params::parse("fertilty = 1.0\n", &registry()).unwrap_err();
        assert!(matches!(err, ParamError::UnknownKey(Some(1), ref n) if n == "fertilty"));
    }

    #[test]
    fn pending_ph_row_parses_but_is_unresolved() {
        let p = Params::parse("", &registry()).expect("pending rows do not block an empty file");
        assert!(matches!(p.get("example_pending"), Err(ParamError::Unresolved(ref n)) if n == "example_pending"));
        assert_eq!(p.get("example_pending").ok(), None);
        assert!(p.iter().all(|(k, _)| k != "example_pending"));
        assert!(!p.to_text().contains("example_pending"));
        assert!(matches!(p.get("no_such_name"), Err(ParamError::UnknownKey(None, _))));
    }

    #[test]
    fn blank_value_rejected_for_tuned_or_sourced_row() {
        // Tuned row (the fixture spells the kind "fitted") with a blank value.
        let tuned = REG.replace("fertility,dimensionless,1,fitted,0.75", "fertility,dimensionless,1,fitted,");
        assert!(tuned.contains("fertility,dimensionless,1,fitted,,"));
        assert!(Registry::parse(&tuned).unwrap_err().contains("fertility"));
        // Fixed row with status sourced and a blank value.
        let sourced = REG.replace("example_pending,dimensionless,1,fixed,,,,linear,all,Example pending row (no value yet),n/a,ph",
                                  "example_pending,dimensionless,1,fixed,,,,linear,all,Example pending row (no value yet),n/a,sourced");
        assert!(Registry::parse(&sourced).unwrap_err().contains("example_pending"));
        // Pending row with a blank bound but a set value.
        let half = REG.replace("example_pending,dimensionless,1,fixed,,,,", "example_pending,dimensionless,1,fixed,0.5,,,");
        assert!(Registry::parse(&half).unwrap_err().contains("example_pending"));
        // The bracketed status form is accepted as pending.
        let bracketed = REG.replace("n/a,ph,Blank", "n/a,[ph],Blank");
        assert!(Registry::parse(&bracketed).is_ok());
    }

    #[test]
    fn params_file_cannot_set_pending_name() {
        let err = Params::parse("example_pending = 0.5\n", &registry()).unwrap_err();
        assert_eq!(err, ParamError::Unresolved("example_pending".into()));
    }

    #[test]
    fn real_registry_parses() {
        const REAL: &str = include_str!("../../tuning/registry.csv");
        let r = Registry::parse(REAL).expect("tools/tuning/registry.csv parses");
        assert_eq!(r.len(), 136);
        let pending: Vec<&str> = r.rows().filter(|row| row.is_pending()).map(|row| row.name.as_str()).collect();
        assert_eq!(
            pending,
            [
                "crown_allometry",
                "crown_transmission_canham",
                "dark_resp_ref",
            ]
        );
        let p = Params::parse("", &r).expect("empty parameter file parses");
        assert_eq!(p.get("leaf_on_doy"), Ok(121.0));
        assert_eq!(p.get("fertility"), Ok(1.0));
    }

    #[test]
    fn out_of_range_value_is_rejected() {
        let err = Params::parse("fertility = 2.5\n", &registry()).unwrap_err();
        assert!(matches!(err, ParamError::OutOfDomain { .. }));
        let err = Params::parse("diffuse_share = nan\n", &registry()).unwrap_err();
        assert!(matches!(err, ParamError::NotFinite(1, _)));
    }

    #[test]
    fn duplicate_and_syntax_errors_report_line() {
        let err = Params::parse("# c\nfertility = 1\nfertility = 0.9\n", &registry()).unwrap_err();
        assert_eq!(err, ParamError::Duplicate(3, "fertility".into()));
        let err = Params::parse("fertility 1\n", &registry()).unwrap_err();
        assert_eq!(err, ParamError::Syntax(1));
    }

    #[test]
    fn round_trip_preserves_values() {
        let r = registry();
        let p = Params::parse("fertility = 0.8 # sourced\nseed_input = 3000\n", &r).unwrap();
        assert_eq!(p.get("fertility"), Ok(0.8));
        assert_eq!(p.get("diffuse_share"), Ok(0.3)); // registry default
        let text = p.to_text();
        let again = Params::parse(&text, &r).unwrap();
        assert_eq!(p, again);
        assert_eq!(p.hash_hex(), again.hash_hex());
    }

    #[test]
    fn registry_rejects_bad_rows() {
        let bad = REG.replace("0.75", "2.0"); // fertility default now above hi
        assert!(Registry::parse(&bad).is_err());
        let missing = REG.replacen("status", "stat", 1);
        assert!(Registry::parse(&missing).unwrap_err().contains("status"));
    }
}
