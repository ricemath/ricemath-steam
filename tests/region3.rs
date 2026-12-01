//! Replay and property tests of region 3 (routes O, T and P).

mod common;

use ricemath_steam::region3::region3;
use ricemath_steam::{Error, Float};

fn replay_one<T: Float + common::Value>() -> (usize, usize, usize) {
    common::replay::<T, _, _>("region3", |a| region3(a[0], a[1])).counts()
}

/// Given the f64 fixtures, when every row is replayed, then routes O, T and P pass.
#[test]
fn replay_f64() {
    assert_eq!(replay_one::<f64>(), (784, 96, 18));
}

/// Given the f32 fixtures, when every row is replayed, then routes O, T and P pass.
#[test]
fn replay_f32() {
    assert_eq!(replay_one::<f32>(), (784, 96, 18));
}

/// Given the release points, when evaluated, then the route P identities hold.
///
/// `h = u + 1000 p v` within a relative `1e-12`, `cp > cv > 0`, `rho` and `t` are the
/// arguments, and `v * rho` is 1 within `1e-15`.
#[test]
fn thermodynamic_identities() {
    for (rho, t) in [(500.0_f64, 650.0), (200.0, 650.0), (500.0, 750.0)] {
        let s = region3(rho, t).unwrap();
        let energy = s.u + 1000.0 * s.p * s.v;
        assert!(
            (s.h - energy).abs() <= 1e-12 * s.h.abs(),
            "{rho} {t}: h {} energy {energy}",
            s.h
        );
        assert!(s.cp > s.cv && s.cv > 0.0, "{rho} {t}");
        assert_eq!(s.rho.to_bits(), rho.to_bits(), "{rho} {t}");
        assert_eq!(s.t.to_bits(), t.to_bits(), "{rho} {t}");
        assert!((s.v * s.rho - 1.0).abs() <= 1e-15, "{rho} {t}");
    }
}

/// Given `t = 700` K, when density steps through 100, 300, 500 and 700, then pressure rises.
#[test]
fn pressure_rises_with_density() {
    let mut previous = f64::NEG_INFINITY;
    for rho in [100.0_f64, 300.0, 500.0, 700.0] {
        let p = region3(rho, 700.0).unwrap().p;
        assert!(p > previous, "{rho}");
        previous = p;
    }
}

/// Given a zero density or a temperature of 900 K, when checked, then the named error is returned.
#[test]
fn input_checks() {
    assert!(matches!(
        region3(0.0_f64, 700.0),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        region3(500.0_f64, 900.0),
        Err(Error::OutOfRange { name: "t", .. })
    ));
}

/// Given the same inputs, when evaluated as `f32`, then `p` and `w` are the rounded `f64` results.
#[test]
fn f32_is_the_rounded_f64() {
    let narrow = region3(500.0_f32, 650.0).unwrap();
    let wide = region3(500.0_f64, 650.0).unwrap();
    assert_eq!(
        narrow.p.to_bits(),
        <f32 as Float>::from_f64(wide.p).to_bits()
    );
    assert_eq!(
        narrow.w.to_bits(),
        <f32 as Float>::from_f64(wide.w).to_bits()
    );
}

/// Given the `f32` images of the temperature bounds, when density is positive, then both are inside.
#[test]
fn f32_range_bounds() {
    let lo = <f32 as Float>::from_f64(623.15);
    let hi = <f32 as Float>::from_f64(863.15);
    assert!(region3(500.0_f32, lo).is_ok());
    assert!(region3(500.0_f32, hi).is_ok());
}
