//! Tests of `steam_state` and `steam_state_u`.
//!
//! The worked examples are the values of the task text, calculated apart from this crate.
//! Each field is also compared, bit for bit, with the direct call of the function that makes it.

use ricemath_steam::select::{Region, state_pt};
use ricemath_steam::uncertain::Measured;
use ricemath_steam::whole_task::{Phase, steam_state, steam_state_u};
use ricemath_steam::{
    Error, saturation_pressure, saturation_temperature, thermal_conductivity, viscosity,
};

fn close(actual: f64, expected: f64, rel: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= rel * expected.abs(),
        "{what}: {actual} against {expected}"
    );
}

/// Given the liquid example, when `steam_state` runs, then each field agrees.
#[test]
fn liquid_example() {
    let s = steam_state(1.0_f64, 300.0).unwrap();
    assert_eq!(s.phase, Phase::Liquid);
    assert_eq!(s.region, Region::One);
    close(s.state.rho, 996.960_320_342, 1e-9, "rho");
    close(s.state.h, 113.492_302_076, 1e-9, "h");
    close(s.state.s, 0.392_848_888_47, 1e-9, "s");
    close(s.state.cp, 4.178_572_324_57, 1e-9, "cp");
    close(s.state.w, 1_504.557_549_68, 1e-9, "w");
    close(
        s.saturation_temperature.unwrap(),
        453.035_632_391,
        1e-9,
        "tsat",
    );
    close(
        s.difference_to_saturation.unwrap(),
        -153.035_632_391,
        1e-9,
        "diff",
    );
    close(s.viscosity, 8.536_622_646_15e-4, 1e-9, "mu");
}

/// Given the steam example, when `steam_state` runs, then each field agrees.
#[test]
fn vapor_example() {
    let s = steam_state(1.0_f64, 573.15).unwrap();
    assert_eq!(s.phase, Phase::Vapor);
    assert_eq!(s.region, Region::Two);
    close(s.state.rho, 3.876_281_648_19, 1e-9, "rho");
    close(s.state.h, 3_051.703_185_58, 1e-9, "h");
    close(s.state.s, 7.124_712_479_42, 1e-9, "s");
    close(s.state.cp, 2.140_833_563_53, 1e-9, "cp");
    close(
        s.difference_to_saturation.unwrap(),
        120.114_367_609,
        1e-9,
        "diff",
    );
    close(s.viscosity, 2.020_546_854_25e-5, 1e-9, "mu");
}

/// Given the supercritical example, when `steam_state` runs, then each field agrees.
#[test]
fn supercritical_example() {
    let s = steam_state(25.0_f64, 650.0).unwrap();
    assert_eq!(s.phase, Phase::Supercritical);
    assert_eq!(s.region, Region::Three);
    close(s.state.rho, 488.875_052_079, 1e-9, "rho");
    close(s.state.h, 1_876.359_122_52, 1e-9, "h");
    assert!(s.saturation_temperature.is_none());
    assert!(s.difference_to_saturation.is_none());
    close(s.viscosity, 5.653_962_984_81e-5, 1e-6, "mu");
}

/// Given a point just under the saturation pressure, when `steam_state` runs, then it is vapor.
#[test]
fn boiling_point_is_vapor() {
    let s = steam_state(0.101_325_f64, 373.15).unwrap();
    assert_eq!(s.phase, Phase::Vapor);
    close(s.saturation_temperature.unwrap(), 373.1243, 1e-6, "tsat");
}

/// Given other phases, when `steam_state` runs, then the rule of the critical point holds.
#[test]
fn phase_rule() {
    assert_eq!(steam_state(30.0_f64, 600.0).unwrap().phase, Phase::Liquid);
    assert_eq!(steam_state(10.0_f64, 700.0).unwrap().phase, Phase::Vapor);
    assert_eq!(steam_state(1.0_f64, 1100.0).unwrap().phase, Phase::Vapor);
}

/// Given a result, when each field is compared, then it has the bits of the direct call.
#[test]
fn fields_equal_direct_calls() {
    for &(p, t) in &[
        (1.0_f64, 300.0),
        (1.0, 573.15),
        (0.5, 1100.0),
        (20.0, 620.0),
        (30.0, 700.0),
    ] {
        let s = steam_state(p, t).unwrap();
        let d = state_pt(p, t)
            .or_else(|_| ricemath_steam::region3::region3_pt(p, t))
            .unwrap();
        assert_eq!(s.state, d);
        assert_eq!(
            s.viscosity.to_bits(),
            viscosity(d.rho, d.t).unwrap().to_bits()
        );
        assert_eq!(
            s.thermal_conductivity.map(f64::to_bits),
            thermal_conductivity(p, t).ok().map(f64::to_bits)
        );
        assert_eq!(
            s.saturation_temperature.map(f64::to_bits),
            if p > 22.064 {
                None
            } else {
                saturation_temperature(p).ok().map(f64::to_bits)
            }
        );
        assert_eq!(
            s.saturation_pressure.map(f64::to_bits),
            if t >= 647.096 {
                None
            } else {
                saturation_pressure(t).ok().map(f64::to_bits)
            }
        );
    }
}

/// Given a point in region 3 below 647.096 K, when called, then the error names region3.
#[test]
fn region3_below_critical_temperature() {
    match steam_state(20.0_f64, 640.0) {
        Err(Error::OutOfRange { reason, .. }) => assert!(reason.contains("region3")),
        other => panic!("{other:?}"),
    }
}

/// Given bad arguments, when called, then the error names the argument.
#[test]
fn bad_inputs() {
    for bad in [f64::NAN, f64::INFINITY, -1.0, 0.0] {
        assert!(matches!(
            steam_state(bad, 300.0),
            Err(Error::InvalidInput { name: "p", .. })
        ));
        assert!(matches!(
            steam_state(1.0, bad),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
    assert!(matches!(
        steam_state(101.0_f64, 300.0),
        Err(Error::OutOfRange { name: "p", .. })
    ));
    assert!(matches!(
        steam_state(1.0_f64, 2300.0),
        Err(Error::OutOfRange { name: "t", .. })
    ));
    assert!(matches!(
        steam_state(1.0_f64, 200.0),
        Err(Error::OutOfRange { name: "t", .. })
    ));
    assert!(steam_state(f32::NAN, 300.0_f32).is_err());
    assert!(steam_state(1.0_f32, 300.0_f32).is_ok());
}

/// Given measured inputs, when `steam_state_u` runs, then values equal the plain call.
#[test]
fn measured_form() {
    let m = |v: f64, u: f64| Measured::new(v, u).unwrap();
    for &(p, t) in &[(1.0_f64, 300.0), (1.0, 573.15), (25.0, 650.0)] {
        let plain = steam_state(p, t).unwrap();
        let u = steam_state_u(m(p, p * 1e-3), m(t, 0.1)).unwrap();
        assert_eq!(u.phase, plain.phase);
        assert_eq!(u.region, plain.region);
        assert_eq!(u.state.h.unwrap().value, plain.state.h);
        let v = u.viscosity.unwrap();
        assert_eq!(v.value, plain.viscosity);
        assert!(v.std_dev > 0.0);
    }
    let u = steam_state_u(m(1.0, 0.001), m(300.0, 0.1)).unwrap();
    assert!(u.saturation_temperature.unwrap().unwrap().std_dev > 0.0);
    assert!(u.difference_to_saturation.unwrap().unwrap().std_dev > 0.0);
    assert!(steam_state_u(m(f64::NAN, 0.0), m(300.0, 0.1)).is_err());
}

/// Given t above the viscosity limit, when called, then the error names t.
#[test]
fn above_viscosity_limit() {
    assert!(matches!(
        steam_state(1.0_f64, 1200.0),
        Err(Error::OutOfRange { name: "t", .. })
    ));
}
