//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O, T and P are written in the header of
//! each fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is given as a closure of the numeric arguments of the row, in the
//! order of the signature (`a[0]` is `a1`). It returns a value of the type or a [`State`]:
//! the key `region1` replays the rows of every key `region1.<field>` and compares that field
//! of the state. Example: `|a| region1(a[0], a[1])`.
//!
//! Every item here is reachable from [`replay`], so a test file that calls it uses them all
//! (no dead code in any test crate).

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_steam::{Error, Float, State};

/// One data row of a fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    /// The fixture key: a function name, or `function.field` for a field of a state.
    pub(crate) key: String,
    /// The arguments `a1`, `a2` that are not `-`, as `f64` (exact values of the type).
    pub(crate) args: Vec<f64>,
    /// `None`, or the expected error: `NoValue`, `InvalidInput:<name>` or `OutOfRange:<name>`.
    pub(crate) error: Option<String>,
    /// Route O: the oracle value (rounded to `f64`).
    pub(crate) o: f64,
    /// The scale of the bound.
    pub(crate) scale: f64,
    /// The tolerance factor of the bound.
    pub(crate) k: f64,
    /// Route T: the verification value of the release as printed, and half a unit of its last
    /// digit.
    pub(crate) t: Option<(f64, f64)>,
    /// Route P: `up`, `down` or `-`.
    pub(crate) mono: String,
    /// The group of the monotonic check.
    pub(crate) group: String,
}

fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// The name of the fixture file of the type `T`.
pub(crate) fn file_of<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    }
}

/// Reads every data row of the fixture file of the type `T` (the `#` lines are the header).
pub(crate) fn rows<T: Float>() -> Vec<Row> {
    let name = file_of::<T>();
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\ta1\ta2\terror\to\tscale\tk\tt\ttp\tmono\tgroup";
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 11, "{name}: bad row {l:?}");
            let value = f[3] == "-";
            Row {
                key: f[0].to_string(),
                args: f[1..3].iter().filter_map(|v| opt(v)).collect(),
                error: (!value).then(|| f[3].to_string()),
                o: if value { num(f[4]) } else { f64::NAN },
                scale: if value { num(f[5]) } else { f64::NAN },
                k: if value { num(f[6]) } else { f64::NAN },
                t: opt(f[7]).zip(opt(f[8])),
                mono: f[9].to_string(),
                group: f[10].to_string(),
            }
        })
        .collect()
}

/// A result of a function under test: a value of the type, or a state with named fields.
pub(crate) trait Value {
    /// The field `name` as `f64` (`""` for a value).
    fn field(&self, name: &str) -> f64;
}

impl Value for f64 {
    fn field(&self, name: &str) -> f64 {
        assert_eq!(name, "", "a value has no field {name}");
        *self
    }
}

impl Value for f32 {
    fn field(&self, name: &str) -> f64 {
        assert_eq!(name, "", "a value has no field {name}");
        f64::from(*self)
    }
}

impl<T: Float> Value for State<T> {
    fn field(&self, name: &str) -> f64 {
        let v = match name {
            "p" => self.p,
            "t" => self.t,
            "rho" => self.rho,
            "v" => self.v,
            "u" => self.u,
            "h" => self.h,
            "s" => self.s,
            "cp" => self.cp,
            "cv" => self.cv,
            "w" => self.w,
            _ => panic!("a state has no field {name:?}"),
        };
        v.to_f64()
    }
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Report {
    /// The rows of the function (all its keys).
    pub(crate) rows: usize,
    /// The rows that must give an error.
    pub(crate) error_rows: usize,
    /// The rows with a route T value.
    pub(crate) t_rows: usize,
}

impl Report {
    /// `(rows, error_rows, t_rows)`: the counts that a test compares with the fixture.
    pub(crate) fn counts(self) -> (usize, usize, usize) {
        (self.rows, self.error_rows, self.t_rows)
    }
}

/// `err <= bound`, false for NaN: the form of every bound check of the helper.
fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

fn error_matches<V>(want: &str, got: &Result<V, Error>) -> bool {
    if let Some(name) = want.strip_prefix("InvalidInput:") {
        matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name)
    } else if let Some(name) = want.strip_prefix("OutOfRange:") {
        matches!(got, Err(Error::OutOfRange { name: n, .. }) if *n == name)
    } else {
        matches!(got, Err(Error::NoValue { .. }))
    }
}

/// The field of `key` for the replay of `function`: `Some("")` when the key is the function,
/// `Some(field)` when it is `function.field`, else `None`.
fn field_of<'a>(key: &'a str, function: &str) -> Option<&'a str> {
    if key == function {
        return Some("");
    }
    key.strip_prefix(function)?.strip_prefix('.')
}

/// Replays every row of `function` (and of its keys `function.field`) through `f(args)`, in
/// the type `T`.
///
/// - Column `error`: the result must be that error (`InvalidInput` or `OutOfRange` with the
///   argument name, or `NoValue`).
/// - Route O, other rows: `|y - o| <= k * eps * scale` (a row with scale 0 must give
///   exactly `o`).
/// - Route T: `|y - t| <= k * eps * scale + tp` where the row has a `t`.
/// - Route P, column `mono` (`up` or `down`): over the rows of one `group` in the order of
///   the file, no step against the direction larger than `2 * k * eps * scale` (the larger
///   bound of the two rows).
pub(crate) fn replay<T: Float, V: Value, F: Fn(&[T]) -> Result<V, Error>>(
    function: &str,
    f: F,
) -> Report {
    let file = file_of::<T>();
    let eps = T::EPSILON.to_f64();
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut last: HashMap<String, (f64, f64)> = HashMap::new();
    for r in rows::<T>() {
        let Some(field) = field_of(&r.key, function) else {
            continue;
        };
        report.rows += 1;
        let at = format!("{file} {}{:?}", r.key, r.args);
        let a: Vec<T> = r.args.iter().map(|&v| T::from_f64(v)).collect();
        let got = f(&a);
        if let Some(want) = &r.error {
            report.error_rows += 1;
            if !error_matches(want, &got) {
                let shown = got.as_ref().map(|v| v.field(field));
                failures.push(format!("{at}: expected {want}, got {shown:?}"));
            }
            continue;
        }
        let y = match got {
            Ok(v) => v.field(field),
            Err(err) => {
                failures.push(format!("{at}: expected {:e}, got the error {err:?}", r.o));
                continue;
            }
        };
        let bound = r.k * eps * r.scale;
        if !within((y - r.o).abs(), bound) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {:e}, error {:e}, bound {bound:e}",
                r.o,
                (y - r.o).abs()
            ));
        }
        if let Some((t, tp)) = r.t {
            report.t_rows += 1;
            if !within((y - t).abs(), bound + tp) {
                failures.push(format!("{at}: route T: got {y:e}, release {t:e} +- {tp:e}"));
            }
        }
        if r.mono != "-" {
            if let Some(&(py, pb)) = last.get(&r.group) {
                let step = if r.mono == "up" { y - py } else { py - y };
                if !within(-step, 2.0 * bound.max(pb)) {
                    failures.push(format!("{at}: route P: not {}: {py:e} then {y:e}", r.mono));
                }
            }
            last.insert(r.group.clone(), (y, bound));
        }
    }
    assert!(report.rows > 0, "{file}: no rows of {function}");
    assert!(
        failures.is_empty(),
        "{file} {function}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}
