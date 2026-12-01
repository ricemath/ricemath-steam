//! Replay and independent property checks for the surface tension of water.
mod common;

use ricemath_steam::surface::surface_tension;
use ricemath_steam::{Error, Float};

#[test]
fn replay_f64() {
    assert_eq!(
        common::replay::<f64, _, _>("surface_tension", |a| surface_tension(a[0])).counts(),
        (19, 7, 2)
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        common::replay::<f32, _, _>("surface_tension", |a| surface_tension(a[0])).counts(),
        (19, 7, 0)
    );
}

#[test]
fn critical_temperature_is_positive_zero() -> Result<(), Error> {
    assert_eq!(surface_tension(647.096_f64)?.to_bits(), 0.0_f64.to_bits());
    assert_eq!(surface_tension(647.096_f32)?.to_bits(), 0.0_f32.to_bits());
    Ok(())
}

fn properties<T: Float>() -> Result<(), Error> {
    let mut previous = surface_tension(T::from_f64(273.15))?.to_f64();
    for i in 1..=374 {
        let t = 273.15 + (647.0 - 273.15) * f64::from(i) / 374.0;
        let sigma = surface_tension(T::from_f64(t))?.to_f64();
        assert!(sigma > 0.0 && sigma < previous, "t={t}, sigma={sigma}");
        previous = sigma;
    }
    let boiling = surface_tension(T::from_f64(373.15))?.to_f64();
    assert!((boiling - 0.058_91).abs() <= 5e-6);
    Ok(())
}

#[test]
fn decreasing_and_boiling_value_f64() -> Result<(), Error> {
    properties::<f64>()
}

#[test]
fn decreasing_and_boiling_value_f32() -> Result<(), Error> {
    properties::<f32>()
}

fn invalid_inputs<T: Float>() {
    for t in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, -0.0, 0.0] {
        assert!(matches!(
            surface_tension(T::from_f64(t)),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
    for t in [1.0, 273.0, 647.1] {
        assert!(matches!(
            surface_tension(T::from_f64(t)),
            Err(Error::OutOfRange { name: "t", .. })
        ));
    }
}

#[test]
fn input_checks_name_t() {
    invalid_inputs::<f64>();
    invalid_inputs::<f32>();
    for t in [
        f64::from_bits(273.15_f64.to_bits() - 1),
        f64::from_bits(647.096_f64.to_bits() + 1),
        f64::from(f32::from_bits(273.15_f32.to_bits() - 1)),
        f64::from(f32::from_bits(647.096_f32.to_bits() + 1)),
    ] {
        assert!(matches!(
            surface_tension(t),
            Err(Error::OutOfRange { name: "t", .. })
        ));
    }
    for t in [
        f32::from_bits(273.15_f32.to_bits() - 1),
        f32::from_bits(647.096_f32.to_bits() + 1),
    ] {
        assert!(matches!(
            surface_tension(t),
            Err(Error::OutOfRange { name: "t", .. })
        ));
    }
}
