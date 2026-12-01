//! Tests for saturation line derivatives and latent heat.

use ricemath_steam::region4::{saturation_pressure_slope, saturation_temperature_slope, vaporization_enthalpy};
use ricemath_steam::Error;

/// Replays one fixture function with its declared scaled tolerance.
fn replay(data: &str, name: &str, run: impl Fn(f64) -> Result<f64, Error>) {
    for line in data.lines().filter(|l| !l.starts_with('#') && !l.starts_with("function\t")) {
        let f: Vec<_> = line.split('\t').collect();
        if f[0] != name { continue; }
        let x: f64 = f[1].parse().unwrap();
        let arg = if name == "saturation_temperature_slope" && f[3] == "-" { ricemath_steam::region4::saturation_pressure(x).unwrap() } else { x };
        if f[3] != "-" { assert!(run(arg).is_err(), "{line}"); continue; }
        let expected: f64 = f[4].parse().unwrap();
        let k: f64 = f[6].parse().unwrap();
        let actual = run(arg).unwrap();
        assert!((actual-expected).abs() <= k*f64::EPSILON*expected.abs().max(1.0), "{line}: {actual}");
    }
}

#[test]
/// Replays all functions in f64 data.
fn f64_data() {
    let data = include_str!("data/saturation_slope.tsv");
    for name in ["saturation_pressure_slope", "saturation_temperature_slope", "vaporization_enthalpy"] {
        replay_key(data, name);
    }
}

/// Replays rows for one function name.
fn replay_key(data: &str, name: &str) {
    for line in data.lines().filter(|l| !l.starts_with('#') && !l.starts_with("function\t")) {
        let f: Vec<_> = line.split('\t').collect();
        if f[0] != name { continue; }
        let x: f64 = f[1].parse().unwrap();
        let input = if name == "saturation_temperature_slope" {
            if f[3] != "-" { x }
            else if x >= 273.15 && x <= 647.096 { ricemath_steam::region4::saturation_pressure(x).unwrap() }
            else if x < 273.15 { 0.000_611_213 }
            else { 22.064 }
        } else { x };
        let expected: f64 = if f[3] == "-" { f[4].parse().unwrap() } else { 0.0 };
        let result = match name {
            "saturation_pressure_slope" => saturation_pressure_slope(input),
            "saturation_temperature_slope" => saturation_temperature_slope(input),
            _ => vaporization_enthalpy(input),
        };
        if f[3] != "-" { assert!(result.is_err(), "{line}"); continue; }
        let k: f64 = f[6].parse().unwrap();
        let actual = result.unwrap();
        assert!((actual-expected).abs() <= k*f64::EPSILON*expected.abs().max(1.0), "{line}: {actual}");
    }
}

#[test]
/// Checks inverse slopes, valid latent heat, and range errors.
fn physical_relations_and_errors() {
    for t in [280.0_f64, 300.0, 373.15, 500.0, 600.0, 623.15] {
        let dp = saturation_pressure_slope(t).unwrap();
        let p = ricemath_steam::region4::saturation_pressure(t).unwrap();
        let inv = saturation_temperature_slope(p).unwrap();
        assert!((dp*inv-1.0).abs() < 1e-10);
        assert!(vaporization_enthalpy(t).unwrap() > 0.0);
    }
    assert!(matches!(saturation_pressure_slope(250.0_f64), Err(Error::OutOfRange { .. })));
}
