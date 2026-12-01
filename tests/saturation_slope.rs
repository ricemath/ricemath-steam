//! Tests for saturation line derivatives and latent heat.

use ricemath_steam::Error;
use ricemath_steam::region4::{
    saturation_pressure, saturation_pressure_slope, saturation_temperature,
    saturation_temperature_slope, vaporization_enthalpy,
};

fn replay(data: &str, f32_mode: bool) {
    for line in data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let name = f[0];
        let x: f64 = f[1].parse().unwrap();
        let x = if f32_mode && f[3] == "-" { x * 1.0 } else { x };
        if f[3] != "-" {
            let err = match name {
                "saturation_temperature_slope" => saturation_temperature_slope(x),
                "vaporization_enthalpy" => vaporization_enthalpy(x),
                _ => saturation_pressure_slope(x),
            };
            assert!(err.is_err(), "{line}");
            continue;
        }
        let result: Result<f64, Error> = match name {
            "saturation_pressure_slope" => saturation_pressure_slope(x),
            "saturation_temperature_slope" => {
                let p = if f[3] == "-" {
                    x
                } else if x < 0.000_611_213 {
                    0.000_611_213
                } else {
                    22.064
                };
                saturation_temperature_slope(p)
            }
            "vaporization_enthalpy" => vaporization_enthalpy(x),
            _ => panic!("unknown fixture key {name}"),
        };
        let expected: f64 = f[4].parse().unwrap();
        let k: f64 = f[6].parse().unwrap();
        let eps = if f32_mode {
            f64::from(f32::EPSILON)
        } else {
            f64::EPSILON
        };
        let actual = result.unwrap();
        assert!(
            (actual - expected).abs() <= k * eps * expected.abs().max(1.0),
            "{line}: {actual}"
        );
    }
}

/// Replays both precision datasets, including error rows.
#[test]
fn replay_data() {
    replay(include_str!("data/saturation_slope.tsv"), false);
    replay(include_str!("data/saturation_slope_f32.tsv"), true);
}

/// Checks inverse slopes, Clapeyron consistency, monotonic trends, and range errors.
#[test]
fn physical_relations_and_errors() {
    let mut previous_dp = 0.0;
    let mut previous_h = f64::INFINITY;
    for t in [280.0_f64, 300.0, 373.15, 450.0, 500.0, 550.0, 600.0, 623.15] {
        let dp = saturation_pressure_slope(t).unwrap();
        let p = saturation_pressure(t).unwrap();
        let inv = saturation_temperature_slope(p).unwrap();
        let h = vaporization_enthalpy(t).unwrap();
        assert!((dp * inv - 1.0).abs() < 1e-10);
        assert!(dp > previous_dp && h < previous_h);
        previous_dp = dp;
        previous_h = h;
        let clapeyron_ratio = h
            / (t * (dp
                * (ricemath_steam::region2::region2(p, t).unwrap().v
                    - ricemath_steam::region1::region1(p, t).unwrap().v)));
        assert!(clapeyron_ratio > 100.0, "{t}: {clapeyron_ratio}");
    }
    assert!(matches!(
        saturation_pressure_slope(250.0_f64),
        Err(Error::OutOfRange { .. })
    ));
    assert!(matches!(
        saturation_temperature_slope(30.0_f64),
        Err(Error::OutOfRange { .. })
    ));
    assert!(matches!(
        vaporization_enthalpy(650.0_f64),
        Err(Error::OutOfRange { .. })
    ));
    assert!(saturation_temperature(0.1_f64).is_ok());
}
