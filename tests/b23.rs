//! B23 fixture replay, inverse and monotonic properties, and input checks.
mod common;

use ricemath_steam::b23::{b23_pressure, b23_temperature};
use ricemath_steam::{Error, Float};

fn replay_both<T: Float + common::Value>() -> [(usize, usize, usize); 2] {
    [
        common::replay::<T, _, _>("b23_pressure", |a| b23_pressure(a[0])).counts(),
        common::replay::<T, _, _>("b23_temperature", |a| b23_temperature(a[0])).counts(),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_both::<f64>(), [(14, 7, 1), (14, 7, 1)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_both::<f32>(), [(14, 7, 0), (14, 7, 0)]);
}

/// Route P: the inverse recovers the temperature despite rounded coefficients.
#[test]
fn round_trip() {
    for t in [623.15_f64, 700.0, 800.0, 863.15] {
        let p = b23_pressure(t).unwrap();
        // Rounded coefficients put endpoint pressures just outside the inverse domain.
        let back = b23_temperature(p.clamp(16.529_164_3, 100.0)).unwrap();
        assert!((back - t).abs() <= 1e-9 * t, "{t}: {back}");
    }
}

fn properties<T: Float>() {
    for pair in [623.15, 700.0, 800.0, 863.15].windows(2) {
        let a = b23_pressure(T::from_f64(pair[0])).unwrap();
        let b = b23_pressure(T::from_f64(pair[1])).unwrap();
        assert!(a < b);
    }
    for pair in [16.529_164_3, 30.0, 60.0, 100.0].windows(2) {
        let a = b23_temperature(T::from_f64(pair[0])).unwrap();
        let b = b23_temperature(T::from_f64(pair[1])).unwrap();
        assert!(a < b);
    }
}

#[test]
fn both_rise() {
    properties::<f64>();
    properties::<f32>();
}

fn check_inputs<T: Float>() {
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 0.0] {
        assert!(matches!(
            b23_pressure(T::from_f64(v)),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(matches!(
            b23_temperature(T::from_f64(v)),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
    for t in [623.14, 863.16] {
        assert!(matches!(
            b23_pressure(T::from_f64(t)),
            Err(Error::OutOfRange { name: "t", .. })
        ));
    }
    for p in [16.52, 100.01] {
        assert!(matches!(
            b23_temperature(T::from_f64(p)),
            Err(Error::OutOfRange { name: "p", .. })
        ));
    }
    for t in [623.15, 863.15] {
        assert!(b23_pressure(T::from_f64(t)).is_ok());
    }
    for p in [16.529_164_3, 100.0] {
        assert!(b23_temperature(T::from_f64(p)).is_ok());
    }
}

#[test]
fn input_checks() {
    check_inputs::<f64>();
    check_inputs::<f32>();
}
