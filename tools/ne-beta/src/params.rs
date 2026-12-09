//! Registry format and parameter-file loader (T04).
//!
//! Registry: a CSV with the columns `name, unit, category, kind, value, lo, hi,
//! scale, species, source, page, status, note` (any order; all required).
//! `category` is 1..=6. `scale` is `linear` or `log`. `lo ≤ value ≤ hi`.
//!
//! Parameter file: `name = value` lines. `#` starts a comment. Blank lines are
//! allowed. The loader rejects unknown keys, duplicates, non-finite values and
//! values outside `[lo, hi]`. Keys that are not written take the registry value.

use std::collections::BTreeMap;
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
    /// Default (prior or fixed) value, in `unit`.
    pub value: f64,
    /// Lower domain bound, in `unit`.
    pub lo: f64,
    /// Upper domain bound, in `unit`.
    pub hi: f64,
    pub scale: Scale,
    /// Species applicability (`all` or a species code).
    pub species: String,
    pub source: String,
    pub page: String,
    /// Calibration status, e.g. `sourced` or `[ph]` for a placeholder.
    pub status: String,
    pub note: String,
}

/// A parsed registry. Names are unique.
#[derive(Clone, Debug, PartialEq)]
pub struct Registry {
    rows: BTreeMap<String, RegistryRow>,
    version: u64,
}

impl Registry {
    /// Parse and validate registry CSV text.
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
            let num = |k: usize| -> Result<f64, String> {
                let s = get(k)?;
                s.parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite())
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
            let row = RegistryRow {
                name: name.clone(),
                unit: get(1)?,
                category,
                kind: get(3)?,
                value: num(4)?,
                lo: num(5)?,
                hi: num(6)?,
                scale,
                species: get(8)?,
                source: get(9)?,
                page: get(10)?,
                status: get(11)?,
                note: get(12)?,
            };
            if name.is_empty() {
                return Err(format!("line {}: empty name", lineno + 1));
            }
            if row.lo > row.hi {
                return Err(format!("{name}: lo exceeds hi"));
            }
            if row.value < row.lo || row.value > row.hi {
                return Err(format!("{name}: default value outside [lo, hi]"));
            }
            if scale == Scale::Log && row.lo <= 0.0 {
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
    /// A key that is not in the registry. Holds line and name.
    UnknownKey(usize, String),
    /// A key set twice. Holds line and name.
    Duplicate(usize, String),
    /// A value that is not a finite number. Holds line and name.
    NotFinite(usize, String),
    /// A value outside its registry domain.
    OutOfDomain { name: String, value: f64, lo: f64, hi: f64 },
}

impl fmt::Display for ParamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParamError::Syntax(l) => write!(f, "line {l}: expected 'name = value'"),
            ParamError::UnknownKey(l, n) => write!(f, "line {l}: unknown key '{n}'"),
            ParamError::Duplicate(l, n) => write!(f, "line {l}: '{n}' set more than once"),
            ParamError::NotFinite(l, n) => write!(f, "line {l}: '{n}' is not a finite number"),
            ParamError::OutOfDomain { name, value, lo, hi } => {
                write!(f, "'{name}' = {value} is outside [{lo}, {hi}]")
            }
        }
    }
}

impl std::error::Error for ParamError {}

/// Resolved parameter set: every registry name maps to a value.
#[derive(Clone, Debug, PartialEq)]
pub struct Params {
    values: BTreeMap<String, f64>,
}

impl Params {
    /// Parse a parameter file against a registry.
    pub fn parse(text: &str, registry: &Registry) -> Result<Params, ParamError> {
        let mut values: BTreeMap<String, f64> = registry
            .rows()
            .map(|r| (r.name.clone(), r.value))
            .collect();
        let mut seen = std::collections::BTreeSet::new();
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
                .ok_or_else(|| ParamError::UnknownKey(lineno, name.to_string()))?;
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
            if value < row.lo || value > row.hi {
                return Err(ParamError::OutOfDomain {
                    name: name.to_string(),
                    value,
                    lo: row.lo,
                    hi: row.hi,
                });
            }
            values.insert(name.to_string(), value);
        }
        Ok(Params { values })
    }

    /// Value of a parameter, if it is in the registry.
    pub fn get(&self, name: &str) -> Option<f64> {
        self.values.get(name).copied()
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
    fn example_registry_parses_three_rows() {
        let r = registry();
        assert_eq!(r.len(), 3);
        assert_eq!(r.get("fertility").unwrap().scale, Scale::Linear);
        assert_eq!(r.get("seed_input").unwrap().scale, Scale::Log);
    }

    #[test]
    fn unknown_key_is_rejected() {
        let err = Params::parse("fertilty = 1.0\n", &registry()).unwrap_err();
        assert!(matches!(err, ParamError::UnknownKey(1, ref n) if n == "fertilty"));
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
        assert_eq!(p.get("fertility"), Some(0.8));
        assert_eq!(p.get("diffuse_share"), Some(0.3)); // registry default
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
