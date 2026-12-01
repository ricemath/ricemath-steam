//! Replay and route P tests of the thermal conductivity without the critical enhancement.
mod common;

use ricemath_steam::conductivity::thermal_conductivity_background;
use ricemath_steam::{Error, Float};

fn replay_one<T: Float + common::Value>() -> (usize, usize, usize) {
    common::replay::<T, _, _>("thermal_conductivity_background", |a| {
        thermal_conductivity_background(a[0], a[1])
    })
    .counts()
}

/// Given the f64 fixtures, when every row is replayed, then routes O, T and P pass.
#[test]
fn replay_f64() {
    assert_eq!(replay_one::<f64>(), (92, 11, 4));
}

/// Given the f32 fixtures, when every row is replayed, then routes O, T and P pass.
#[test]
fn replay_f32() {
    assert_eq!(replay_one::<f32>(), (92, 11, 0));
}

fn dilute_gas_rises<T: Float>() {
    let mut previous: Option<f64> = None;
    for t in [
        300.0, 400.0, 500.0, 600.0, 700.0, 800.0, 900.0, 1000.0, 1100.0,
    ] {
        let y: f64 = thermal_conductivity_background::<T>(T::from_f64(0.0), T::from_f64(t))
            .unwrap()
            .to_f64();
        if let Some(prev) = previous {
            assert!(y > prev, "rho = 0, {t} K: {prev} then {y}");
        }
        previous = Some(y);
    }
}

/// Given rho = 0, when t runs from 300 K to 1100 K, then the conductivity rises.
#[test]
fn dilute_gas_rises_with_temperature() {
    dilute_gas_rises::<f64>();
    dilute_gas_rises::<f32>();
}

fn grid_is_positive<T: Float>() {
    for rho in [0.0, 1.0, 500.0, 1000.0] {
        for t in [273.15, 300.0, 600.0, 900.0, 1173.15] {
            let y: f64 = thermal_conductivity_background::<T>(T::from_f64(rho), T::from_f64(t))
                .unwrap()
                .to_f64();
            assert!(y.is_finite() && y > 0.0, "rho {rho}, t {t}: {y}");
        }
    }
}

/// Given the density and temperature grid, when evaluated, then every value is positive.
#[test]
fn grid_is_positive_and_finite() {
    grid_is_positive::<f64>();
    grid_is_positive::<f32>();
}

fn input_checks_for<T: Float>() {
    assert!(thermal_conductivity_background(T::from_f64(0.0), T::from_f64(300.0)).is_ok());
    assert!(matches!(
        thermal_conductivity_background(T::from_f64(-1.0), T::from_f64(300.0)),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        thermal_conductivity_background(T::from_f64(1.0), T::from_f64(1200.0)),
        Err(Error::OutOfRange { name: "t", .. })
    ));
}

/// Given the input rules, when rho is 0, rho is -1, or t is 1200 K, then the named result holds.
#[test]
fn input_checks() {
    input_checks_for::<f64>();
    input_checks_for::<f32>();
}
