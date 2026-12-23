//! Native replay of every fixture row through the `call` function of the WebAssembly crate.
//!
//! Stdout has one `R` line per row, tab separated: `R`, the type (`f64` or `f32`), the function
//! number, the case, the arguments and the results as 16 hex digits of `to_bits` (joined by
//! commas, `-` for none), the status and the name of the detail field (`-` for none). The last
//! line is `END <count>`. A row that gives the wrong kind of result, or a `BadCall`, is a failure:
//! a message on stderr and exit code 1. The Node replay `wasm/tests/replay.mjs` reads this output.

use core::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;

use ricemath_steam::Float;
use ricemath_steam_wasm::{FUNCTION_NAMES, Fault, call};

/// The layout of a fixture file.
#[derive(Clone, Copy)]
enum Shape {
    /// `function a1 a2 error ...` with a column line or a header.
    Table,
    /// Like `Table`, but only the rows of functions that the module has.
    Known,
    /// `function t error ...`.
    Short,
    /// `function <TAB> case;case` with comma separated numbers.
    Wet,
}

/// A fixture file of `tests/data/` with its `_f32` twin.
macro_rules! pair {
    ($n:literal, $s:expr) => {
        [
            (
                $n,
                include_str!(concat!("../../tests/data/", $n, ".tsv")),
                $s,
            ),
            (
                concat!($n, "_f32"),
                include_str!(concat!("../../tests/data/", $n, "_f32.tsv")),
                $s,
            ),
        ]
    };
}

const VALUES: [(&str, &str, Shape); 2] = [
    (
        "values",
        include_str!("../../tests/fixtures/values.tsv"),
        Shape::Table,
    ),
    (
        "values_f32",
        include_str!("../../tests/fixtures/values_f32.tsv"),
        Shape::Table,
    ),
];
const CRITICAL: [(&str, &str, Shape); 1] = [(
    "conductivity_critical",
    include_str!("../../tests/data/conductivity_critical.tsv"),
    Shape::Known,
)];
const DATA: [[(&str, &str, Shape); 2]; 9] = [
    pair!("region2_metastable", Shape::Table),
    pair!("region3_pt", Shape::Table),
    pair!("region5_coefficients", Shape::Table),
    pair!("region5_inverse", Shape::Table),
    pair!("saturation_region3", Shape::Short),
    pair!("saturation_slope", Shape::Table),
    pair!("state_ph", Shape::Table),
    pair!("thermal_coefficients", Shape::Table),
    pair!("wet_steam", Shape::Wet),
];

/// One call: the function name, the arguments and the expected error (`None` for a value).
struct Row {
    label: String,
    function: String,
    args: Vec<f64>,
    error: Option<String>,
}

fn num(text: &str) -> Result<f64, String> {
    text.parse()
        .map_err(|e| format!("bad number {text:?}: {e}"))
}

fn base(key: &str) -> String {
    key.split('.').next().unwrap_or(key).to_string()
}

fn table(name: &str, text: &str, short: bool) -> Result<Vec<Row>, String> {
    let mut rows = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.starts_with('#') || line.starts_with("function\t") {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let at = format!("{name}:{}", i + 1);
        let (columns, error) = if short { (1..2, 2) } else { (1..3, 3) };
        let (Some(key), Some(error), Some(args)) = (f.first(), f.get(error), f.get(columns)) else {
            return Err(format!("{at}: bad row"));
        };
        let mut values = Vec::new();
        for v in args.iter().filter(|v| **v != "-") {
            values.push(num(v)?);
        }
        rows.push(Row {
            label: at,
            function: base(key),
            args: values,
            error: (*error != "-").then(|| (*error).to_string()),
        });
    }
    Ok(rows)
}

fn wet(name: &str, text: &str) -> Result<Vec<Row>, String> {
    let mut rows = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.starts_with('#') {
            continue;
        }
        let (function, cases) = line
            .split_once('\t')
            .ok_or_else(|| format!("{name}:{}: bad row", i + 1))?;
        for (j, case) in cases.split(';').enumerate() {
            let c: Vec<&str> = case.split(',').collect();
            let label = format!("{name}:{}.{j}", i + 1);
            let mut make = |label: String, args: Vec<f64>, error: Option<String>| {
                rows.push(Row {
                    label,
                    function: function.to_string(),
                    args,
                    error,
                });
            };
            if let [p, y, error] = c.as_slice() {
                make(label, vec![num(p)?, num(y)?], Some((*error).to_string()));
                continue;
            }
            let p = num(c.first().ok_or("empty case")?)?;
            if function == "wet_properties_px" {
                make(label, vec![p, num(c.get(1).ok_or("no x")?)?], None);
                continue;
            }
            for (k, chunk) in c.get(2..).unwrap_or_default().chunks_exact(4).enumerate() {
                let y = num(chunk.first().ok_or("empty chunk")?)?;
                make(format!("{label}.{k}"), vec![p, y], None);
            }
        }
    }
    Ok(rows)
}

fn hex(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".to_string();
    }
    let parts: Vec<String> = values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect();
    parts.join(",")
}

/// Checks the error of the column (`NoValue`, `InvalidInput:p`, `OutOfRange:t`).
fn expect(want: &str, code: i32, field: &str) -> bool {
    let (kind, name) = want.split_once(':').unwrap_or((want, ""));
    let number = match kind {
        "InvalidInput" => 1,
        "OutOfRange" => 2,
        "NoValue" => 3,
        _ => return false,
    };
    code & 0xff == number && (name.is_empty() || name == field)
}

fn replay<T: Float>(tag: &str, rows: &[Row], out: &mut String) -> Result<usize, String> {
    for r in rows {
        let at = &r.label;
        let number = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == r.function.as_bytes())
            .ok_or_else(|| format!("{at}: unknown function {}", r.function))?;
        let mut result = Vec::new();
        let got = call::<T>(
            u32::try_from(number).map_err(|e| e.to_string())?,
            &r.args,
            &mut result,
        );
        let (status, field) = match (got, &r.error) {
            (Err(Fault::BadCall(why)), _) => return Err(format!("{at}: bad call: {why}")),
            (Ok(()), None) => (0, String::new()),
            (Ok(()), Some(want)) => return Err(format!("{at}: expected {want}, got a value")),
            (Err(f), None) => {
                return Err(format!("{at}: expected a value, got status {}", f.code()));
            }
            (Err(f), Some(want)) => {
                let d = f.detail();
                let field: String = d
                    .field
                    .iter()
                    .map_while(|c| u8::try_from(*c).ok().filter(|b| *b != 0))
                    .map(char::from)
                    .collect();
                if !expect(want, d.code, &field) {
                    return Err(format!(
                        "{at}: expected {want}, got status {} {field}",
                        d.code
                    ));
                }
                (d.code, field)
            }
        };
        let field = if field.is_empty() {
            "-"
        } else {
            field.as_str()
        };
        writeln!(
            out,
            "R\t{tag}\t{number}\t{at}\t{}\t{}\t{status}\t{field}",
            hex(&r.args),
            hex(&result)
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(rows.len())
}

/// Functions that only the WebAssembly module has; the shared file of the other languages leaves them out.
const NEW_ONLY: [&str; 2] = ["region2_metastable", "thermal_conductivity_rho_t"];

fn all(with_new: bool) -> Result<String, String> {
    let mut out = String::new();
    let mut count = 0;
    for (name, text, shape) in VALUES
        .into_iter()
        .chain(CRITICAL)
        .chain(DATA.into_iter().flatten())
    {
        let rows = match shape {
            Shape::Table => table(name, text, false)?,
            Shape::Known => {
                let mut rows = table(name, text, false)?;
                rows.retain(|r| {
                    FUNCTION_NAMES
                        .iter()
                        .any(|n| n.to_bytes() == r.function.as_bytes())
                });
                rows
            }
            Shape::Short => table(name, text, true)?,
            Shape::Wet => wet(name, text)?,
        };
        let mut rows = rows;
        if !with_new {
            rows.retain(|r| !NEW_ONLY.contains(&r.function.as_str()));
        }
        count += if name.ends_with("_f32") {
            replay::<f32>("f32", &rows, &mut out)?
        } else {
            replay::<f64>("f64", &rows, &mut out)?
        };
    }
    writeln!(out, "END {count}").map_err(|e| e.to_string())?;
    Ok(out)
}

fn main() -> ExitCode {
    let with_new = std::env::args().nth(1).as_deref() == Some("--new");
    match all(with_new) {
        Ok(text) => {
            if std::io::stdout().write_all(text.as_bytes()).is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(message) => {
            // A failed write to stderr cannot be reported anywhere else.
            let _ = writeln!(std::io::stderr(), "fixture_results: {message}");
            ExitCode::FAILURE
        }
    }
}
