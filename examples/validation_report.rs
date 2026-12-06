//! Replay every fixture key and write a deterministic JSON validation report.

#[expect(
    clippy::panic,
    clippy::indexing_slicing,
    reason = "the test helper is written for tests and panics on a failed row"
)]
#[path = "../tests/common/mod.rs"]
mod common;

use core::fmt::Write as _;
use std::{env, fs, io};

use common::Value;
use ricemath_steam::{
    Error, Float, Region, b23_pressure, b23_temperature, region_of, region1, region2, region3,
    region5, saturated_liquid, saturated_vapor, saturation_pressure, saturation_temperature,
    state_pt, surface_tension, thermal_conductivity_background, viscosity,
};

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
        "region3" => Some(region3(first, second)),
        "region5" => Some(region5(first, second)),
        "state_pt" => Some(state_pt(first, second)),
        "saturated_liquid" => Some(saturated_liquid(first)),
        "saturated_vapor" => Some(saturated_vapor(first)),
        _ => None,
    };
    if let Some(state) = state {
        return state.map(|s| T::from_f64(s.field(field)));
    }
    match function {
        "saturation_pressure" => saturation_pressure(first),
        "saturation_temperature" => saturation_temperature(first),
        "b23_pressure" => b23_pressure(first),
        "b23_temperature" => b23_temperature(first),
        "surface_tension" => surface_tension(first),
        "viscosity" => viscosity(first, second),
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

fn entry<T: Float + Value>(
    key: &str,
    rows: &[common::Row],
) -> Result<String, Box<dyn core::error::Error>> {
    let report = common::replay::<T, _, _>(key, |a| evaluate(key, a));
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
    let (rows, error_rows, t_rows) = report.counts();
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
    let double = common::rows::<f64>();
    let single = common::rows::<f32>();
    let mut keys = Vec::new();
    for row in &double {
        if !keys.contains(&row.key.as_str()) {
            keys.push(row.key.as_str());
        }
    }
    assert_eq!(keys.len(), 64, "fixture key count");
    let mut output = String::from("[\n");
    let mut separator = "";
    for key in keys {
        for line in [entry::<f64>(key, &double)?, entry::<f32>(key, &single)?] {
            write!(output, "{separator}{line}")?;
            separator = ",\n";
        }
    }
    output.push_str("\n]\n");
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
    use super::{parse_rows, report, validate};

    /// Given malformed fixture input, when parsed, then it returns an error without panicking.
    #[test]
    fn malformed_fixtures_return_errors() {
        for text in ["", "wrong columns", "function\ta1\ta2\terror\to\tscale\tk\tt\ttp\tmono\tgroup\nshort"] {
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

    /// Given all fixtures, when rendered twice, then 128 ordered entries have identical bytes.
    #[test]
    fn complete_and_deterministic() {
        let first = report().unwrap();
        assert_eq!(first, report().unwrap());
        let entries: Vec<_> = first.lines().filter(|s| s.starts_with("  {")).collect();
        assert_eq!(entries.len(), 128);
        for pair in entries.chunks_exact(2) {
            assert!(pair[0].contains("\"type\":\"f64\""));
            assert!(pair[1].contains("\"type\":\"f32\""));
            assert_eq!(pair[0].split(',').next(), pair[1].split(',').next());
        }
    }
}
