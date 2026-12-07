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

/// SVERIF F1: the saturation pressure at 273.15 K is accepted in f64 and f32, and gives 273.15 K.
#[test]
fn lower_end_round_trip() {
    let p = saturation_pressure(273.15_f64).expect("ps f64");
    let t = saturation_temperature(p).expect("the line value at 273.15 K is in range");
    assert!(((t - 273.15) / 273.15).abs() < 1e-9, "{t}");
    let p32 = saturation_pressure(273.15_f32).expect("ps f32");
    let t32 = saturation_temperature(p32).expect("the f32 line value at 273.15 K is in range");
    let want = f64::from(273.15_f32);
    assert!(((f64::from(t32) - want) / want).abs() < 1e-9, "{t32}");
}

/// SVERIF F1: a pressure below the line value at 273.15 K is still out of range.
#[test]
fn below_lower_end_is_out_of_range() {
    assert!(matches!(
        saturation_temperature(0.0006_f64),
        Err(Error::OutOfRange { name: "p", .. })
    ));
    assert!(matches!(
        saturation_temperature(0.0006_f32),
        Err(Error::OutOfRange { name: "p", .. })
    ));
}

/// SVERIF F6 fix: the slope has no step where it changes to double-double above 595 K,
/// and it still rises across that point.
#[test]
fn pressure_slope_is_smooth_across_595_k() {
    use ricemath_steam::region4::saturation_pressure_slope;
    let below = saturation_pressure_slope(595.0_f64).expect("595 K");
    let above = saturation_pressure_slope(595.0_f64 + 1e-9).expect("just above 595 K");
    assert!(above >= below, "{below} then {above}");
    assert!((above - below) / below < 1e-10, "{below} then {above}");
    for i in 0..20 {
        let t = 590.0 + f64::from(i);
        let (a, b) = (
            saturation_pressure_slope(t).expect("t"),
            saturation_pressure_slope(t + 1.0).expect("t + 1"),
        );
        assert!(b > a, "{t} K: {a} then {b}");
    }
}
