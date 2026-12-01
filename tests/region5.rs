//! Region 5 replay tests (routes O, T and P) and thermodynamic properties.
mod common;

use ricemath_steam::region5::region5;
use ricemath_steam::{Error, Float};

fn replay_one<T: Float + common::Value>() -> (usize, usize, usize) {
    common::replay::<T, _, _>("region5", |a| region5(a[0], a[1])).counts()
}

/// Given either float type, when all fixture rows replay, then all routes pass.
#[test]
fn replay_f64() {
    assert_eq!(replay_one::<f64>(), (584, 104, 18));
}

#[test]
fn replay_f32() {
    assert_eq!(replay_one::<f32>(), (584, 104, 18));
}

/// Given five range points, when evaluated, then energy and stability identities hold.
#[test]
fn thermodynamic_identities() {
    for (p, t) in [
        (1e-6_f64, 1073.15),
        (0.5, 1500.0),
        (30.0, 2000.0),
        (50.0, 1073.15),
        (50.0, 2273.15),
    ] {
        let s = region5(p, t).unwrap();
        let energy = s.u + 1000.0 * s.p * s.v;
        assert!((s.h - energy).abs() <= 1e-12 * energy.abs(), "{p} {t}");
        assert!(s.cp > s.cv && s.cv > 0.0, "{p} {t}");
        assert!((s.rho * s.v - 1.0).abs() <= 1e-15, "{p} {t}");
    }
}

/// Given identical inputs, when evaluated in f32, then h and w are rounded f64 results.
#[test]
fn f32_is_the_rounded_f64() {
    let a = region5(30.0_f32, 1500.0).unwrap();
    let b = region5(30.0_f64, 1500.0).unwrap();
    assert_eq!(a.h.to_bits(), <f32 as Float>::from_f64(b.h).to_bits());
    assert_eq!(a.w.to_bits(), <f32 as Float>::from_f64(b.w).to_bits());
}

/// Given invalid arguments, when checked, then the first argument's error is returned.
#[test]
fn input_checks() {
    assert!(matches!(
        region5(f64::NAN, f64::NAN),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        region5(51.0_f64, f64::NAN),
        Err(Error::OutOfRange { name: "p", .. })
    ));
    for t in [1073.0, 2273.16] {
        assert!(matches!(
            region5(1.0_f64, t),
            Err(Error::OutOfRange { name: "t", .. })
        ));
    }
    for p in [0.0_f64, -1.0, f64::INFINITY] {
        assert!(matches!(
            region5(p, 1500.0),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
    assert!(matches!(
        region5(1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "t", .. })
    ));
}

/// Given rounded f32 range bounds, when evaluated, then both temperatures are accepted.
#[test]
fn f32_range_bounds() {
    for t in [1073.15_f32, 2273.15] {
        assert!(region5(50.0_f32, t).is_ok());
        assert!(region5(1e-6_f32, t).is_ok());
    }
}
