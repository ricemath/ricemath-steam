//! Replay and route P tests of the industrial IAPWS 2008 viscosity.
mod common;

use ricemath_steam::viscosity::viscosity;
use ricemath_steam::{Error, Float};

fn replay<T: Float + common::Value>() -> (usize, usize, usize) {
    common::replay::<T, _, _>("viscosity", |a| viscosity(a[0], a[1])).counts()
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(), (95, 11, 11));
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(), (95, 11, 0));
}

fn dilute_gas_rises<T: Float>() {
    let mut previous = 0.0;
    for t in [
        300.0, 400.0, 500.0, 600.0, 700.0, 800.0, 900.0, 1000.0, 1100.0,
    ] {
        let mu = viscosity(T::from_f64(0.0), T::from_f64(t))
            .unwrap()
            .to_f64();
        assert!(mu > previous, "{t}: {mu} <= {previous}");
        previous = mu;
    }
}

#[test]
fn dilute_gas_increases_with_temperature() {
    dilute_gas_rises::<f64>();
    dilute_gas_rises::<f32>();
}

fn positive_grid<T: Float>() {
    for rho in [0.0, 1.0, 500.0, 1000.0] {
        for t in [300.0, 600.0, 900.0] {
            let mu = viscosity(T::from_f64(rho), T::from_f64(t))
                .unwrap()
                .to_f64();
            assert!(mu > 0.0 && mu.is_finite(), "{rho}, {t}: {mu}");
        }
    }
}

#[test]
fn grid_is_positive_and_finite() {
    positive_grid::<f64>();
    positive_grid::<f32>();
}

fn check_inputs<T: Float>() {
    let v = T::from_f64;
    assert!(viscosity(v(0.0), v(300.0)).is_ok());
    assert!(matches!(
        viscosity(v(-1.0), v(300.0)),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        viscosity(v(0.0), v(1200.0)),
        Err(Error::OutOfRange { name: "t", .. })
    ));
    // The first argument wins when both arguments are invalid.
    assert!(matches!(
        viscosity(v(-1.0), v(f64::NAN)),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    for t in [273.15, 1173.15] {
        assert!(viscosity(v(0.0), v(t)).is_ok());
    }
}

#[test]
fn input_checks_and_rounded_bounds() {
    check_inputs::<f64>();
    check_inputs::<f32>();
}
