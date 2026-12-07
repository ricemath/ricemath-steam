//! Replay and property tests for the region of a point and the state at `(p, t)`.
mod common;

use ricemath_steam::region1::region1;
use ricemath_steam::region2::region2;
use ricemath_steam::region4::saturation_temperature;
use ricemath_steam::region5::region5;
use ricemath_steam::select::{
    Region, quality_ph, quality_ps, region_of, saturated_liquid, saturated_vapor, state_pt,
};
use ricemath_steam::{Error, Float, State};

fn code(r: Region) -> f64 {
    match r {
        Region::One => 1.0,
        Region::Two => 2.0,
        Region::Three => 3.0,
        Region::Five => 5.0,
        _ => -1.0,
    }
}

fn replay_region_of<T: Float + common::Value>() -> (usize, usize, usize) {
    common::replay::<T, _, _>("region_of", |a| {
        region_of(a[0], a[1]).map(|r| T::from_f64(code(r)))
    })
    .counts()
}

fn replay_state_pt<T: Float + common::Value>() -> (usize, usize, usize) {
    common::replay::<T, _, _>("state_pt", |a| state_pt(a[0], a[1])).counts()
}

fn replay_saturated_liquid<T: Float + common::Value>() -> (usize, usize, usize) {
    common::replay::<T, _, _>("saturated_liquid", |a| saturated_liquid(a[0])).counts()
}

fn replay_saturated_vapor<T: Float + common::Value>() -> (usize, usize, usize) {
    common::replay::<T, _, _>("saturated_vapor", |a| saturated_vapor(a[0])).counts()
}

/// Given f64 fixtures, when `region_of` replays, then every row of routes O, T and P passes.
#[test]
fn replay_region_of_f64() {
    assert_eq!(replay_region_of::<f64>(), (264, 19, 0));
}

/// Given f32 fixtures, when `region_of` replays, then every row of routes O, T and P passes.
#[test]
fn replay_region_of_f32() {
    assert_eq!(replay_region_of::<f32>(), (264, 22, 0));
}

/// Given f64 fixtures, when `state_pt` replays, then every row of routes O, T and P passes.
#[test]
fn replay_state_pt_f64() {
    assert_eq!(replay_state_pt::<f64>(), (1104, 160, 0));
}

/// Given f32 fixtures, when `state_pt` replays, then every row of routes O, T and P passes.
#[test]
fn replay_state_pt_f32() {
    assert_eq!(replay_state_pt::<f32>(), (1104, 200, 0));
}

/// Given f64 fixtures, when `saturated_liquid` replays, then every row passes.
#[test]
fn replay_saturated_liquid_f64() {
    assert_eq!(replay_saturated_liquid::<f64>(), (152, 56, 0));
}

/// Given f32 fixtures, when `saturated_liquid` replays, then every row passes.
#[test]
fn replay_saturated_liquid_f32() {
    assert_eq!(replay_saturated_liquid::<f32>(), (152, 56, 0));
}

/// Given f64 fixtures, when `saturated_vapor` replays, then every row passes.
#[test]
fn replay_saturated_vapor_f64() {
    assert_eq!(replay_saturated_vapor::<f64>(), (152, 56, 0));
}

/// Given f32 fixtures, when `saturated_vapor` replays, then every row passes.
#[test]
fn replay_saturated_vapor_f32() {
    assert_eq!(replay_saturated_vapor::<f32>(), (152, 56, 0));
}

fn same_bits(a: State<f64>, b: State<f64>) {
    assert_eq!(a.p.to_bits(), b.p.to_bits());
    assert_eq!(a.t.to_bits(), b.t.to_bits());
    assert_eq!(a.rho.to_bits(), b.rho.to_bits());
    assert_eq!(a.v.to_bits(), b.v.to_bits());
    assert_eq!(a.u.to_bits(), b.u.to_bits());
    assert_eq!(a.h.to_bits(), b.h.to_bits());
    assert_eq!(a.s.to_bits(), b.s.to_bits());
    assert_eq!(a.cp.to_bits(), b.cp.to_bits());
    assert_eq!(a.cv.to_bits(), b.cv.to_bits());
    assert_eq!(a.w.to_bits(), b.w.to_bits());
}

/// Given one point in regions 1, 2 and 5, when `state_pt` runs, then every field matches that region.
#[test]
fn state_pt_matches_the_region_function() {
    let liquid = (3.0, 300.0);
    same_bits(
        state_pt(liquid.0, liquid.1).unwrap(),
        region1(liquid.0, liquid.1).unwrap(),
    );
    let vapor = (0.1, 500.0);
    same_bits(
        state_pt(vapor.0, vapor.1).unwrap(),
        region2(vapor.0, vapor.1).unwrap(),
    );
    let hot = (0.5, 1500.0);
    same_bits(
        state_pt(hot.0, hot.1).unwrap(),
        region5(hot.0, hot.1).unwrap(),
    );
}

/// Given temperatures on the saturation line, when both saturated states are built, then `p` and `t` agree and the vapor enthalpy is larger.
#[test]
fn saturated_liquid_and_vapor_share_pressure() {
    for t in [300.0_f64, 450.0, 600.0] {
        let liquid = saturated_liquid(t).unwrap();
        let vapor = saturated_vapor(t).unwrap();
        assert_eq!(liquid.p.to_bits(), vapor.p.to_bits(), "{t}");
        assert_eq!(liquid.t.to_bits(), vapor.t.to_bits(), "{t}");
        assert!(vapor.h > liquid.h, "{t}");
    }
}

/// Given a region 3 point and a pressure above 50 `MPa` in region 5, when checked, then the error names `p`.
#[test]
fn region_limits_name_the_pressure() {
    assert!(matches!(
        state_pt(50.0_f64, 700.0),
        Err(Error::OutOfRange { name: "p", .. })
    ));
    assert!(matches!(
        region_of(60.0_f64, 1500.0),
        Err(Error::OutOfRange { name: "p", .. })
    ));
}

/// Given a temperature above 623.15 K, when the saturated liquid is requested, then the error names `t`.
#[test]
fn saturated_liquid_above_623_names_the_temperature() {
    assert!(matches!(
        saturated_liquid(630.0_f64),
        Err(Error::OutOfRange { name: "t", .. })
    ));
}

/// Given p in 0.01, 0.1, 1 and 10 `MPa` and the saturated liquid and vapor of
/// `saturation_temperature(p)`, when `quality_ph` and `quality_ps` run on their h and s,
/// then they give 0 and 1 within 1e-9 (SVERIF F8).
#[test]
fn quality_is_0_and_1_at_the_saturated_states_of_the_saturation_temperature() {
    for p in [0.01_f64, 0.1, 1.0, 10.0] {
        let t = saturation_temperature(p).unwrap();
        let liquid = saturated_liquid(t).unwrap();
        let vapor = saturated_vapor(t).unwrap();
        let got = [
            (quality_ph(p, liquid.h), 0.0),
            (quality_ph(p, vapor.h), 1.0),
            (quality_ps(p, liquid.s), 0.0),
            (quality_ps(p, vapor.s), 1.0),
        ];
        for (r, want) in got {
            let x = r.unwrap();
            assert!((x - want).abs() < 1e-9, "{p} {want}: {x}");
            assert!((0.0..=1.0).contains(&x), "{p} {want}: {x}");
        }
    }
}

/// Given an entropy 1e-6 relative above the saturated vapor entropy (or below the
/// saturated liquid entropy), when `quality_ps` runs, then it gives `OutOfRange` naming `s`.
#[test]
fn quality_ps_rejects_entropy_1e_6_relative_outside_the_dome() {
    for p in [0.01_f64, 0.1, 1.0, 10.0] {
        let t = saturation_temperature(p).unwrap();
        let liquid = saturated_liquid(t).unwrap();
        let vapor = saturated_vapor(t).unwrap();
        assert!(
            matches!(
                quality_ps(p, vapor.s * (1.0 + 1e-6)),
                Err(Error::OutOfRange { name: "s", .. })
            ),
            "{p}"
        );
        assert!(
            matches!(
                quality_ps(p, liquid.s * (1.0 - 1e-6)),
                Err(Error::OutOfRange { name: "s", .. })
            ),
            "{p}"
        );
        assert!(
            matches!(
                quality_ph(p, vapor.h * (1.0 + 1e-6)),
                Err(Error::OutOfRange { name: "h", .. })
            ),
            "{p}"
        );
    }
}
