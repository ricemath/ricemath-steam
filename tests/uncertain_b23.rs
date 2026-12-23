//! Tests of the uncertain B23 functions.
use ricemath_steam::b23::{
    b23_pressure, b23_pressure_propagate, b23_pressure_u, b23_temperature,
    b23_temperature_propagate, b23_temperature_u,
};
use ricemath_steam::uncertain::{Measured, UncertainError};

#[test]
fn value_bits_equal_plain_and_exact_gives_zero() {
    for t in [623.15_f64, 700.0, 863.15] {
        let r = b23_pressure_u(Measured::exact(t)).unwrap();
        assert_eq!(r.value.to_bits(), b23_pressure(t).unwrap().to_bits());
        assert_eq!(r.std_dev, 0.0);
    }
    for p in [16.529_164_3_f64, 30.0, 100.0] {
        let r = b23_temperature_u(Measured::exact(p)).unwrap();
        assert_eq!(r.value.to_bits(), b23_temperature(p).unwrap().to_bits());
        assert_eq!(r.std_dev, 0.0);
    }
}

#[test]
fn slope_matches_central_difference() {
    let g = b23_pressure_propagate(&[700.0_f64], &[0.0], None)
        .unwrap()
        .gradient[0];
    let h = 1e-4;
    let d = (b23_pressure(700.0 + h).unwrap() - b23_pressure(700.0 - h).unwrap()) / (2.0 * h);
    assert!((g - d).abs() < 1e-8);
    let g = b23_temperature_propagate(&[30.0_f64], &[0.0], None)
        .unwrap()
        .gradient[0];
    let d = (b23_temperature(30.0 + h).unwrap() - b23_temperature(30.0 - h).unwrap()) / (2.0 * h);
    assert!((g - d).abs() < 1e-7);
}

#[test]
fn near_limit_and_errors() {
    let r = b23_pressure_u(Measured::new(624.0_f64, 1.0).unwrap()).unwrap();
    assert_eq!(r.warning.unwrap().input, "t");
    assert!(b23_pressure_u(Measured::new(600.0_f64, 1.0).unwrap()).is_err());
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    assert!(matches!(
        b23_pressure_propagate(&[700.0_f64], &[1.0], Some(&[[2.0]])),
        Err(UncertainError::BadCorrelation { .. })
    ));
}
