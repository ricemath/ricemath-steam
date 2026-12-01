//! Tests of the saturation line of the seed: the replay of every fixture row with the routes O,
//! T and P, and the round trip of the two equations.

mod common;

use ricemath_steam::region4::{saturation_pressure, saturation_temperature};
use ricemath_steam::{Error, Float};

fn replay_both<T: Float + common::Value>() -> [(usize, usize, usize); 2] {
    [
        common::replay::<T, _, _>("saturation_pressure", |a| saturation_pressure(a[0])).counts(),
        common::replay::<T, _, _>("saturation_temperature", |a| saturation_temperature(a[0]))
            .counts(),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_both::<f64>(), [(24, 7, 3), (22, 7, 3)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_both::<f32>(), [(24, 7, 3), (22, 7, 2)]);
}

/// Route P: `saturation_temperature(saturation_pressure(t))` gives `t` back.
#[test]
fn round_trip() {
    for t in [273.16_f64, 300.0, 373.15, 450.0, 550.0, 620.0, 645.0] {
        let back = saturation_temperature(saturation_pressure(t).unwrap()).unwrap();
        assert!((back - t).abs() <= 1e-11 * t, "{t}: {back}");
    }
}

/// Route P: the critical point: about 22.064 `MPa` at 647.096 K.
#[test]
fn critical_point() {
    let p = saturation_pressure(647.096_f64).unwrap();
    assert!((p - 22.064).abs() < 1e-4, "{p}");
    let t = saturation_temperature(22.064_f64).unwrap();
    assert!((t - 647.096).abs() < 1e-3, "{t}");
}

/// The input checks.
#[test]
fn input_checks() {
    assert!(matches!(
        saturation_pressure(650.0_f64),
        Err(Error::OutOfRange { name: "t", .. })
    ));
    assert!(matches!(
        saturation_temperature(-1.0_f32),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        saturation_temperature(23.0_f64),
        Err(Error::OutOfRange { name: "p", .. })
    ));
}
