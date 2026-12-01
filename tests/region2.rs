//! Region 2 replay tests (routes O, T and P) and thermodynamic properties.
mod common;

use ricemath_steam::region2::region2;
use ricemath_steam::{Error, Float};

fn replay_one<T: Float + common::Value>() -> (usize, usize, usize) {
    common::replay::<T, _, _>("region2", |a| region2(a[0], a[1])).counts()
}

/// Given f64 fixtures, when replayed, then all values and errors pass routes O, T and P.
#[test]
fn replay_f64() {
    assert_eq!(replay_one::<f64>(), (1416, 104, 18));
}

/// Given f32 fixtures, when replayed, then all values and errors pass routes O, T and P.
#[test]
fn replay_f32() {
    assert_eq!(replay_one::<f32>(), (1416, 104, 6));
}

/// Given five vapor states, when evaluated, then h = u + 1000 p v and cp > cv > 0.
#[test]
fn thermodynamic_identities() {
    for (p, t) in [
        (0.000_001_f64, 273.15),
        (0.1, 400.0),
        (3.0, 700.0),
        (30.0, 900.0),
        (100.0, 1073.15),
    ] {
        let s = region2(p, t).unwrap();
        let energy = s.u + 1000.0 * s.p * s.v;
        assert!((s.h - energy).abs() <= 1e-12 * s.h.abs(), "{p} {t}");
        assert!(s.cp > s.cv && s.cv > 0.0, "{p} {t}");
    }
}

/// Given exact inputs in both types, when evaluated, then f32 rounds the f64 h and w.
#[test]
fn f32_is_the_rounded_f64() {
    let a = region2(30.0_f32, 700.0).unwrap();
    let b = region2(30.0_f64, 700.0).unwrap();
    assert_eq!(a.h.to_bits(), <f32 as Float>::from_f64(b.h).to_bits());
    assert_eq!(a.w.to_bits(), <f32 as Float>::from_f64(b.w).to_bits());
}

/// Given invalid inputs, when checked, then the first argument's error is returned.
#[test]
fn input_checks() {
    assert!(matches!(
        region2(f64::NAN, f64::NAN),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        region2(0.0_f64, 400.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        region2(100.5_f64, f64::NAN),
        Err(Error::OutOfRange { name: "p", .. })
    ));
    assert!(matches!(
        region2(0.1_f64, 1073.2),
        Err(Error::OutOfRange { name: "t", .. })
    ));
}

/// Given f32 range bounds, when evaluated at vapor states, then all inclusive bounds pass.
#[test]
fn f32_range_bounds() {
    assert!(region2(0.000_001_f32, <f32 as Float>::from_f64(273.15)).is_ok());
    assert!(region2(100.0_f32, <f32 as Float>::from_f64(1073.15)).is_ok());
}

/// Given fixed pressure, when temperature rises from 400 to 1000 K, then enthalpy rises.
#[test]
fn enthalpy_rises_with_temperature() {
    let mut previous = region2(0.1_f64, 400.0).unwrap().h;
    for t in [500.0, 600.0, 700.0, 800.0, 900.0, 1000.0] {
        let h = region2(0.1_f64, t).unwrap().h;
        assert!(h > previous, "{t}");
        previous = h;
    }
}
