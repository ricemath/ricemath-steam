use ricemath_steam::region4::{saturation_pressure_slope, saturation_temperature_slope, vaporization_enthalpy};
use ricemath_steam::Error;

fn replay<T: Copy + Into<f64>>(data: &str, run: impl Fn(f64) -> Result<T, Error>) {
    for line in data.lines().filter(|l| !l.starts_with('#') && !l.starts_with("function\t")) {
        let f: Vec<_> = line.split('\t').collect();
        let x: f64 = f[1].parse().unwrap();
        if f[3] != "-" { assert!(run(x).is_err(), "{line}"); continue; }
        let expected: f64 = f[4].parse().unwrap();
        let k: f64 = f[6].parse().unwrap();
        let actual: f64 = run(x).unwrap().into();
        assert!((actual-expected).abs() <= k*f64::EPSILON*expected.abs().max(1.0), "{line}: {actual}");
    }
}

#[test]
fn f64_data() {
    replay(include_str!("data/saturation_slope.tsv"), |x| match x {
        _ => saturation_pressure_slope(x),
    });
}

#[test]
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
