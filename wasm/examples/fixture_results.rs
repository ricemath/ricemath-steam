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
    /// `function t error ...`.
    Short,
    /// `function <TAB> case;case` with comma separated numbers.
    Wet,
}

const FILES: [(&str, &str, Shape); 18] = [
    ("values", include_str!("../../tests/fixtures/values.tsv"), Shape::Table),
    ("values_f32", include_str!("../../tests/fixtures/values_f32.tsv"), Shape::Table),
    ("region3_pt", include_str!("../../tests/data/region3_pt.tsv"), Shape::Table),
    ("region3_pt_f32", include_str!("../../tests/data/region3_pt_f32.tsv"), Shape::Table),
    (
        "region5_coefficients",
        include_str!("../../tests/data/region5_coefficients.tsv"),
        Shape::Table,
    ),
    (
        "region5_coefficients_f32",
        include_str!("../../tests/data/region5_coefficients_f32.tsv"),
        Shape::Table,
    ),
    ("region5_inverse", include_str!("../../tests/data/region5_inverse.tsv"), Shape::Table),
    (
        "region5_inverse_f32",
        include_str!("../../tests/data/region5_inverse_f32.tsv"),
        Shape::Table,
    ),
    (
        "saturation_region3",
        include_str!("../../tests/data/saturation_region3.tsv"),
        Shape::Short,
    ),
    (
        "saturation_region3_f32",
        include_str!("../../tests/data/saturation_region3_f32.tsv"),
        Shape::Short,
    ),
    ("saturation_slope", include_str!("../../tests/data/saturation_slope.tsv"), Shape::Table),
    (
        "saturation_slope_f32",
        include_str!("../../tests/data/saturation_slope_f32.tsv"),
        Shape::Table,
    ),
    ("state_ph", include_str!("../../tests/data/state_ph.tsv"), Shape::Table),
    ("state_ph_f32", include_str!("../../tests/data/state_ph_f32.tsv"), Shape::Table),
    (
        "thermal_coefficients",
        include_str!("../../tests/data/thermal_coefficients.tsv"),
        Shape::Table,
    ),
    (
        "thermal_coefficients_f32",
        include_str!("../../tests/data/thermal_coefficients_f32.tsv"),
        Shape::Table,
    ),
    ("wet_steam", include_str!("../../tests/data/wet_steam.tsv"), Shape::Wet),
    ("wet_steam_f32", include_str!("../../tests/data/wet_steam_f32.tsv"), Shape::Wet),
];

/// One call: the function name, the arguments and the expected error (`None` for a value).
struct Row {
    label: String,
    function: String,
    args: Vec<f64>,
    error: Option<String>,
}

fn num(text: &str) -> Result<f64, String> {
    text.parse().map_err(|e| format!("bad number {text:?}: {e}"))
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
        let (Some(key), Some(error), Some(args)) = (f.first(), f.get(error), f.get(columns))
        else {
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
                rows.push(Row { label, function: function.to_string(), args, error });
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
    let parts: Vec<String> = values.iter().map(|v| format!("{:016x}", v.to_bits())).collect();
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
        let got = call::<T>(u32::try_from(number).map_err(|e| e.to_string())?, &r.args, &mut result);
        let (status, field) = match (got, &r.error) {
            (Err(Fault::BadCall(why)), _) => return Err(format!("{at}: bad call: {why}")),
            (Ok(()), None) => (0, String::new()),
            (Ok(()), Some(want)) => return Err(format!("{at}: expected {want}, got a value")),
            (Err(f), None) => return Err(format!("{at}: expected a value, got status {}", f.code())),
            (Err(f), Some(want)) => {
                let d = f.detail();
                let field: String = d
                    .field
                    .iter()
                    .map_while(|c| u8::try_from(*c).ok().filter(|b| *b != 0))
                    .map(char::from)
                    .collect();
                if !expect(want, d.code, &field) {
                    return Err(format!("{at}: expected {want}, got status {} {field}", d.code));
                }
                (d.code, field)
            }
        };
        let field = if field.is_empty() { "-" } else { field.as_str() };
        writeln!(out, "R\t{tag}\t{number}\t{at}\t{}\t{}\t{status}\t{field}", hex(&r.args), hex(&result))
            .map_err(|e| e.to_string())?;
    }
    Ok(rows.len())
}

fn all() -> Result<String, String> {
    let mut out = String::new();
    let mut count = 0;
    for (name, text, shape) in FILES {
        let rows = match shape {
            Shape::Table => table(name, text, false)?,
            Shape::Short => table(name, text, true)?,
            Shape::Wet => wet(name, text)?,
        };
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
    match all() {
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
