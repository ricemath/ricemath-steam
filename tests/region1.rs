//! Tests of region 1 of the seed: the replay of every fixture row with the routes O, T and P,
//! and properties of the state.

mod common;

use ricemath_steam::region1::region1;
use ricemath_steam::{Error, Float};

fn replay_one<T: Float>() -> (usize, usize, usize) {
    common::replay::<T, _, _>("region1", |a| region1(a[0], a[1])).counts()
}

#[test]
fn replay_f64() {
    assert_eq!(replay_one::<f64>(), (1224, 104, 18));
}

#[test]
fn replay_f32() {
    assert_eq!(replay_one::<f32>(), (1224, 104, 18));
}

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs()
}

/// Route P: `h = u + 1000 p v` (`p` in `MPa`), `rho v = 1`, `cp > cv > 0`.
#[test]
fn thermodynamic_identities() {
    for (p, t) in [
        (0.1_f64, 300.0),
        (3.0, 400.0),
        (50.0, 500.0),
        (100.0, 623.15),
    ] {
        let s = region1(p, t).unwrap();
        assert!(close(s.h, s.u + 1000.0 * s.p * s.v, 1e-12), "{p} {t}");
        assert!(close(s.rho * s.v, 1.0, 1e-15), "{p} {t}");
        assert!(s.cp > s.cv && s.cv > 0.0, "{p} {t}");
        assert_eq!(s.p.to_bits(), p.to_bits());
        assert_eq!(s.t.to_bits(), t.to_bits());
    }
}

/// Route P: the f32 result is the f64 result rounded (design point G2).
#[test]
fn f32_is_the_rounded_f64() {
    let a = region1(3.0_f32, 300.0).unwrap();
    let b = region1(3.0_f64, 300.0).unwrap();
    assert_eq!(a.h.to_bits(), <f32 as Float>::from_f64(b.h).to_bits());
    assert_eq!(a.w.to_bits(), <f32 as Float>::from_f64(b.w).to_bits());
}

/// The input checks: `p` first, then `t`; the f32 value of a bound is inside the range.
#[test]
fn input_checks() {
    assert!(matches!(
        region1(0.0_f64, 300.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        region1(100.5_f64, 300.0),
        Err(Error::OutOfRange { name: "p", .. })
    ));
    assert!(matches!(
        region1(1.0_f64, 623.2),
        Err(Error::OutOfRange { name: "t", .. })
    ));
    assert!(matches!(
        region1(f64::NAN, f64::NAN),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(region1(1.0_f32, 273.15).is_ok());
    assert!(region1(100.0_f32, 623.15).is_ok());
}
