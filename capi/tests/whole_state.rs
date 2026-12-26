//! `rm_steam_steam_state`: the same bits as `whole_task::steam_state`, the absent fields, one
//! invalid input with the argument name, and the null pointer.

use core::ptr;
use ricemath_steam::whole_task::{Phase, steam_state};
use ricemath_steam_capi as c;
use ricemath_steam_capi::{RmSteamErrorDetail, RmSteamWholeState};

fn detail() -> RmSteamErrorDetail {
    // SAFETY: the struct holds integers and byte arrays only; all zero is valid.
    unsafe { core::mem::zeroed() }
}

fn blank() -> RmSteamWholeState<f64> {
    // SAFETY: the struct holds integers and floats only; all zero is valid.
    unsafe { core::mem::zeroed() }
}

fn call(p: f64, t: f64) -> (i32, RmSteamWholeState<f64>, RmSteamErrorDetail) {
    let mut out = blank();
    let mut d = detail();
    // SAFETY: both pointers are valid for one write.
    let code = unsafe { c::rm_steam_steam_state(p, t, &raw mut out, &raw mut d) };
    (code, out, d)
}

fn field_of(d: &RmSteamErrorDetail) -> String {
    let bytes: Vec<u8> = d
        .field
        .iter()
        .take_while(|b| **b != 0)
        .map(|&b| u8::try_from(b & 0x7f).unwrap_or(0))
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn same(c_value: f64, has: i32, r: Option<f64>) {
    assert_eq!(has, i32::from(r.is_some()));
    match r {
        Some(x) => assert_eq!(c_value.to_bits(), x.to_bits()),
        None => assert!(c_value.is_nan()),
    }
}

/// Given the points of the task, when C and Rust run, then each field has the same bits.
#[test]
fn same_bits_as_rust() {
    for (p, t) in [
        (1.0, 300.0),
        (1.0, 573.15),
        (25.0, 650.0),
        (0.101_325, 373.15),
        (10.0, 1100.0),
    ] {
        let (code, o, _) = call(p, t);
        assert_eq!(code, 0);
        let r = steam_state(p, t).unwrap();
        let phase = match r.phase {
            Phase::Liquid => c::RM_STEAM_PHASE_LIQUID,
            Phase::Vapor => c::RM_STEAM_PHASE_VAPOR,
            _ => c::RM_STEAM_PHASE_SUPERCRITICAL,
        };
        assert_eq!(o.phase, phase);
        assert_eq!(o.region, c::region_code(r.region));
        assert_eq!(o.state.rho.to_bits(), r.state.rho.to_bits());
        assert_eq!(o.state.h.to_bits(), r.state.h.to_bits());
        assert_eq!(o.state.s.to_bits(), r.state.s.to_bits());
        assert_eq!(o.state.cp.to_bits(), r.state.cp.to_bits());
        assert_eq!(o.state.w.to_bits(), r.state.w.to_bits());
        assert_eq!(o.viscosity.to_bits(), r.viscosity.to_bits());
        same(
            o.saturation_temperature,
            o.has_saturation_temperature,
            r.saturation_temperature,
        );
        same(
            o.saturation_pressure,
            o.has_saturation_pressure,
            r.saturation_pressure,
        );
        same(
            o.difference_to_saturation,
            o.has_difference_to_saturation,
            r.difference_to_saturation,
        );
        same(
            o.thermal_conductivity,
            o.has_thermal_conductivity,
            r.thermal_conductivity,
        );
    }
}

/// Given a supercritical point, when the call runs, then the saturation temperature is absent.
#[test]
fn absent_field_is_nan_with_flag_zero() {
    let (code, o, _) = call(25.0, 650.0);
    assert_eq!(code, 0);
    assert_eq!(o.phase, c::RM_STEAM_PHASE_SUPERCRITICAL);
    assert_eq!(o.region, c::RM_STEAM_REGION_3);
    assert_eq!(o.has_saturation_temperature, 0);
    assert!(o.saturation_temperature.is_nan());
}

/// Given an invalid input, when the call runs, then the error names the argument.
#[test]
fn invalid_input_names_the_argument() {
    for (p, t, name, position) in [
        (f64::NAN, 300.0, "p", 0),
        (1.0, f64::INFINITY, "t", 1),
        (-1.0, 300.0, "p", 0),
    ] {
        let (code, o, d) = call(p, t);
        assert_ne!(code, 0);
        assert_eq!(code, d.code);
        assert_eq!(code / 256, position + 1);
        assert_eq!(field_of(&d), name);
        assert_eq!(o, blank());
    }
}

/// Given a null output, when the call runs, then it gives the null-pointer error and no write.
#[test]
fn null_pointer_is_refused() {
    let mut d = detail();
    // SAFETY: a null `out` is allowed; `detail` is valid.
    let code = unsafe { c::rm_steam_steam_state(1.0, 300.0, ptr::null_mut(), &raw mut d) };
    assert_eq!(code % 256, c::RM_STEAM_NULL_POINTER);
    // SAFETY: a null `detail` is allowed.
    let code = unsafe { c::rm_steam_steam_state(1.0, 300.0, ptr::null_mut(), ptr::null_mut()) };
    assert_eq!(code % 256, c::RM_STEAM_NULL_POINTER);
}

/// Given the f32 twin, when it runs, then the result is the f64 result rounded once.
#[test]
fn f32_twin_rounds_once() {
    // SAFETY: the struct holds integers and floats only; all zero is valid.
    let mut o: RmSteamWholeState<f32> = unsafe { core::mem::zeroed() };
    let mut d = detail();
    // SAFETY: both pointers are valid for one write.
    let code = unsafe { c::rm_steam_steam_state_f32(1.0, 300.0, &raw mut o, &raw mut d) };
    assert_eq!(code, 0);
    let r = steam_state(1.0_f32, 300.0_f32).unwrap();
    assert_eq!(o.viscosity.to_bits(), r.viscosity.to_bits());
    assert_eq!(o.state.rho.to_bits(), r.state.rho.to_bits());
}
