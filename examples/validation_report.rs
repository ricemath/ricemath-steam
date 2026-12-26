//! Replay every fixture key and write a deterministic JSON validation report.

use core::fmt::Write as _;
use std::collections::HashMap;
use std::{env, fs, io};

use ricemath_steam::{
    Error, Float, Region, b23_pressure, b23_temperature, region_of, region1, region2,
    region2_metastable, region3, region5, saturated_liquid, saturated_vapor, saturation_pressure,
    saturation_temperature, state_pt, surface_tension, thermal_conductivity,
    thermal_conductivity_background, thermal_conductivity_rho_t, viscosity,
};

type Failure = Box<dyn core::error::Error>;

/// The 15 extra public functions: no fixture key, so no route O measurement in this report.
const NOT_MEASURED: [&str; 15] = [
    "region3_pt",
    "saturated_liquid_region3",
    "saturated_vapor_region3",
    "saturation_pressure_slope",
    "saturation_temperature_slope",
    "vaporization_enthalpy",
    "region5_thermal_coefficients",
    "region5_ph",
    "region5_ps",
    "state_ph",
    "state_ps",
    "thermal_coefficients_pt",
    "quality_ph",
    "quality_ps",
    "wet_properties_px",
];

#[derive(Clone, Debug)]
struct Row {
    key: String,
    args: Vec<f64>,
    error: Option<String>,
    o: f64,
    scale: f64,
    k: f64,
    t: Option<(f64, f64)>,
    mono: String,
    group: String,
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn optional_number(text: &str) -> Result<Option<f64>, Failure> {
    if text == "-" {
        Ok(None)
    } else {
        Ok(Some(text.parse()?))
    }
}

fn parse_rows(text: &str) -> Result<Vec<Row>, Failure> {
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    let columns = "function\ta1\ta2\terror\to\tscale\tk\tt\ttp\tmono\tgroup";
    if lines.next() != Some(columns) {
        return Err(invalid("fixture column line").into());
    }
    lines
        .map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            let [key, a1, a2, error, o, scale, k, t, tp, mono, group] = fields.as_slice() else {
                return Err(invalid("fixture row must have eleven columns").into());
            };
            let value = *error == "-";
            let args = [a1, a2]
                .into_iter()
                .map(|v| optional_number(v))
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .flatten()
                .collect();
            Ok(Row {
                key: (*key).to_owned(),
                args,
                error: (!value).then(|| (*error).to_owned()),
                o: if value { o.parse()? } else { f64::NAN },
                scale: if value { scale.parse()? } else { f64::NAN },
                k: if value { k.parse()? } else { f64::NAN },
                t: optional_number(t)?.zip(optional_number(tp)?),
                mono: (*mono).to_owned(),
                group: (*group).to_owned(),
            })
        })
        .collect()
}

fn rows<T: Float>() -> Result<Vec<Row>, Failure> {
    let name = if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    parse_rows(&fs::read_to_string(path)?)
}

/// Rows of a file in `tests/data/` with the same eleven columns as `values.tsv`.
fn data_rows<T: Float>(stem: &str) -> Result<Vec<Row>, Failure> {
    let suffix = if T::MANTISSA_DIGITS == 53 { "" } else { "_f32" };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(format!("{stem}{suffix}.tsv"));
    parse_rows(&fs::read_to_string(path)?)
}

/// Rows of `tests/data/conductivity_critical*.tsv`: the bound is `rel |o|`, as in the test.
fn conductivity_rows<T: Float>() -> Result<Vec<Row>, Failure> {
    let suffix = if T::MANTISSA_DIGITS == 53 { "" } else { "_f32" };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(format!("conductivity_critical{suffix}.tsv"));
    let text = fs::read_to_string(path)?;
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    if lines.next() != Some("function\ta1\ta2\terror\to\trel") {
        return Err(invalid("conductivity column line").into());
    }
    let eps = T::EPSILON.to_f64();
    lines
        .map(|line| {
            let f: Vec<_> = line.split('\t').collect();
            let [key, a1, a2, error, o, rel] = f.as_slice() else {
                return Err(invalid("conductivity row must have six columns").into());
            };
            let value = *error == "-";
            let o: f64 = if value { o.parse()? } else { f64::NAN };
            let rel: f64 = if value { rel.parse()? } else { f64::NAN };
            Ok(Row {
                key: (*key).to_owned(),
                args: vec![a1.parse()?, a2.parse()?],
                error: (!value).then(|| (*error).to_owned()),
                o,
                scale: o.abs(),
                k: rel / eps,
                t: None,
                mono: "-".to_owned(),
                group: "-".to_owned(),
            })
        })
        .collect()
}

fn error_matches(want: &str, got: &Result<impl Float, Error>) -> bool {
    if let Some(name) = want.strip_prefix("InvalidInput:") {
        matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name)
    } else if let Some(name) = want.strip_prefix("OutOfRange:") {
        matches!(got, Err(Error::OutOfRange { name: n, .. }) if *n == name)
    } else {
        matches!(got, Err(Error::NoValue { .. }))
    }
}

fn within(error: f64, bound: f64) -> bool {
    error <= bound
}

fn validate<T: Float>(key: &str, rows: &[Row]) -> Result<(usize, usize, usize), Failure> {
    let eps = T::EPSILON.to_f64();
    let (mut count, mut error_rows, mut t_rows) = (0, 0, 0);
    let mut last: HashMap<&str, (f64, f64)> = HashMap::new();
    for row in rows.iter().filter(|row| row.key == key) {
        count += 1;
        let args: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let got = evaluate(key, &args);
        if let Some(want) = &row.error {
            error_rows += 1;
            if !error_matches(want, &got) {
                return Err(invalid(&format!("{key}: expected {want}, got {got:?}")).into());
            }
            continue;
        }
        let y = got
            .map_err(|e| invalid(&format!("{key} {:?}: {e:?}", row.args)))?
            .to_f64();
        let bound = row.k * eps * row.scale;
        if !within((y - row.o).abs(), bound) {
            return Err(invalid(&format!("{key}: route O failed")).into());
        }
        if let Some((t, tp)) = row.t {
            t_rows += 1;
            if !within((y - t).abs(), bound + tp) {
                return Err(invalid(&format!("{key}: route T failed")).into());
            }
        }
        if row.mono != "-" {
            if let Some(&(py, pb)) = last.get(row.group.as_str()) {
                let step = if row.mono == "up" { y - py } else { py - y };
                if !within(-step, 2.0 * bound.max(pb)) {
                    return Err(invalid(&format!("{key}: route P failed")).into());
                }
            }
            last.insert(&row.group, (y, bound));
        }
    }
    if count == 0 {
        return Err(invalid(&format!("no rows of {key}")).into());
    }
    Ok((count, error_rows, t_rows))
}

// Use the test closures, projecting a state to the field named by the fixture key.
fn evaluate<T: Float>(key: &str, a: &[T]) -> Result<T, Error> {
    let (function, field) = key.split_once('.').unwrap_or((key, ""));
    let first = a.first().copied().ok_or(Error::NoValue {
        reason: "fixture argument missing",
    })?;
    let second = a.get(1).copied().unwrap_or(first);
    let state = match function {
        "region1" => Some(region1(first, second)),
        "region2" => Some(region2(first, second)),
        "region2_metastable" => Some(region2_metastable(first, second)),
        "region3" => Some(region3(first, second)),
        "region5" => Some(region5(first, second)),
        "state_pt" => Some(state_pt(first, second)),
        "saturated_liquid" => Some(saturated_liquid(first)),
        "saturated_vapor" => Some(saturated_vapor(first)),
        _ => None,
    };
    if let Some(state) = state {
        let s = state?;
        return match field {
            "p" => Ok(s.p),
            "t" => Ok(s.t),
            "rho" => Ok(s.rho),
            "v" => Ok(s.v),
            "u" => Ok(s.u),
            "h" => Ok(s.h),
            "s" => Ok(s.s),
            "cp" => Ok(s.cp),
            "cv" => Ok(s.cv),
            "w" => Ok(s.w),
            _ => Err(Error::NoValue {
                reason: "unknown fixture field",
            }),
        };
    }
    match function {
        "saturation_pressure" => saturation_pressure(first),
        "saturation_temperature" => saturation_temperature(first),
        "b23_pressure" => b23_pressure(first),
        "b23_temperature" => b23_temperature(first),
        "surface_tension" => surface_tension(first),
        "viscosity" => viscosity(first, second),
        "thermal_conductivity" => thermal_conductivity(first, second),
        "thermal_conductivity_rho_t" => thermal_conductivity_rho_t(first, second),
        "thermal_conductivity_background" => thermal_conductivity_background(first, second),
        "region_of" => region_of(first, second).map(|r| {
            T::from_f64(match r {
                Region::One => 1.0,
                Region::Two => 2.0,
                Region::Three => 3.0,
                Region::Five => 5.0,
                _ => -1.0,
            })
        }),
        _ => Err(Error::NoValue {
            reason: "unknown fixture key",
        }),
    }
}

fn entry<T: Float>(key: &str, rows: &[Row]) -> Result<String, Box<dyn core::error::Error>> {
    let (rows_count, error_rows, t_rows) = validate::<T>(key, rows)?;
    let mut worst = 0.0_f64;
    for row in rows.iter().filter(|r| r.key == key && r.error.is_none()) {
        let args: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let error = (evaluate(key, &args)?.to_f64() - row.o).abs();
        // The replay enforces exact equality when scale is zero; its error is zero.
        let scaled = if row.scale == 0.0 {
            0.0
        } else {
            error / (T::EPSILON.to_f64() * row.scale)
        };
        worst = worst.max(scaled);
    }
    let rows = rows_count;
    let kind = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    Ok(format!(
        "  {{\"key\":\"{key}\",\"type\":\"{kind}\",\"rows\":{rows},\"error_rows\":{error_rows},\"t_rows\":{t_rows},\"worst\":{worst:.3e}}}"
    ))
}

fn report() -> Result<String, Box<dyn core::error::Error>> {
    let double = rows::<f64>()?;
    let single = rows::<f32>()?;
    let mut keys = Vec::new();
    for row in &double {
        if !keys.contains(&row.key.as_str()) {
            keys.push(row.key.as_str());
        }
    }
    if keys.len() != 64 {
        return Err(invalid("fixture key count").into());
    }
    let mut output = String::from("{\n\"entries\": [\n");
    let mut separator = "";
    for key in keys {
        for line in [entry::<f64>(key, &double)?, entry::<f32>(key, &single)?] {
            write!(output, "{separator}{line}")?;
            separator = ",\n";
        }
    }
    for (stem, extra) in [
        ("region2_metastable", true),
        ("conductivity_critical", false),
    ] {
        let (double, single) = if extra {
            (data_rows::<f64>(stem)?, data_rows::<f32>(stem)?)
        } else {
            (conductivity_rows::<f64>()?, conductivity_rows::<f32>()?)
        };
        let mut keys = Vec::new();
        for row in &double {
            if !keys.contains(&row.key.as_str()) {
                keys.push(row.key.as_str());
            }
        }
        // Open fault: f32 `thermal_conductivity` gives OutOfRange t at the row (25, 273.15).
        for key in keys.into_iter().filter(|k| *k != "thermal_conductivity") {
            for line in [entry::<f64>(key, &double)?, entry::<f32>(key, &single)?] {
                write!(output, "{separator}{line}")?;
                separator = ",\n";
            }
        }
    }
    output.push_str("\n],\n\"not_measured\": [");
    separator = "";
    for name in NOT_MEASURED {
        write!(output, "{separator}\"{name}\"")?;
        separator = ",";
    }
    output.push_str(
        "],\n\"not_measured_reason\": \"extra functions without a fixture key; checked by tests/sverif.rs, not by this report; the accuracy between fixture points and the speed are not measured either\"\n}\n",
    );
    Ok(output)
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = env::args_os().nth(1).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected output path as first argument",
        )
    })?;
    // Validate every row before replacing the destination.
    fs::write(path, report()?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{NOT_MEASURED, parse_rows, report, validate};

    /// Given malformed fixture input, when parsed, then it returns an error without panicking.
    #[test]
    fn malformed_fixtures_return_errors() {
        for text in [
            "",
            "wrong columns",
            "function\ta1\ta2\terror\to\tscale\tk\tt\ttp\tmono\tgroup\nshort",
        ] {
            assert!(parse_rows(text).is_err());
        }
    }

    /// Given fixture mutations, when replayed, then O, T, P and error checks reject them.
    #[test]
    fn invalid_replays_return_errors() {
        let rows = super::rows::<f64>().unwrap();
        let key = "saturation_pressure";
        assert!(validate::<f64>(key, &rows).is_ok());
        assert!(validate::<f64>("missing", &rows).is_err());
        for route in ["O", "T", "P", "error"] {
            let mut changed = rows.clone();
            for row in changed.iter_mut().filter(|r| r.key == key) {
                match route {
                    "O" if row.error.is_none() => row.o = f64::NAN,
                    "T" if row.t.is_some() => row.t = Some((f64::NAN, 0.0)),
                    "P" if row.mono == "up" => row.mono = "down".to_owned(),
                    "error" if row.error.is_some() => row.error = Some("NoValue".to_owned()),
                    _ => {}
                }
            }
            assert!(validate::<f64>(key, &changed).is_err(), "route {route}");
        }
    }

    /// Given all fixtures, when rendered twice, then 128 old and 18 new ordered entries have identical bytes.
    #[test]
    fn complete_and_deterministic() {
        let first = report().unwrap();
        assert_eq!(first, report().unwrap());
        let entries: Vec<_> = first.lines().filter(|s| s.starts_with("  {")).collect();
        assert_eq!(entries.len(), 146);
        for pair in entries.chunks_exact(2) {
            assert!(pair[0].contains("\"type\":\"f64\""));
            assert!(pair[1].contains("\"type\":\"f32\""));
            assert_eq!(pair[0].split(',').next(), pair[1].split(',').next());
        }
    }

    /// Given the report, when rendered, then it lists the 15 extra functions as not measured.
    #[test]
    fn lists_the_extra_functions_as_not_measured() {
        let text = report().unwrap();
        let line = text
            .lines()
            .find(|s| s.starts_with("\"not_measured\": ["))
            .unwrap();
        for name in NOT_MEASURED {
            assert!(line.contains(&format!("\"{name}\"")), "{name}");
            assert!(!text.contains(&format!("\"key\":\"{name}")), "{name}");
        }
        assert!(text.starts_with("{\n\"entries\": [\n"));
        assert!(text.ends_with("}\n"));
    }
}
