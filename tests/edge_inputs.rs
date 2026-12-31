//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_steam::by_name::{Property, property, property_text, state_from};
use ricemath_steam::state_pairs::{
    pressures_ts, state_hs, state_pv, state_px, state_trho, state_ts,
    state_tv, state_tx,
};
use ricemath_steam::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    check(name, a, call, false);
}

/// As `run`, for the functions that can give a wet state. Their documentation says that `cp`, `cv` and `w` are
/// NaN for a mixture of liquid and vapor, so a NaN in the result is allowed for these functions only.
fn run_wet<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    check(name, a, call, true);
}

fn check<R: Debug, E: Debug>(
    name: &str,
    a: &[f64],
    call: impl FnOnce() -> Result<R, E>,
    nan_result_allowed: bool,
) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(
            nan_result_allowed || !text.contains("NaN"),
            "{name}{a:?} gave {text}"
        );
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    sweep_with(name, good, call, false);
}

/// As `sweep`, with `run_wet` for the functions that can give a wet state.
fn sweep_wet<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    sweep_with(name, good, call, true);
}

fn sweep_with<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
    wet: bool,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    if wet {
                        run_wet(name, &a, || call(a));
                    } else {
                        run(name, &a, || call(a));
                    }
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

macro_rules! sweeps_wet {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep_wet(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn regions_and_saturation() {
    sweeps! {
        region1(p = 3.0, t = 300.0) => region1(p, t);
        region2(p = 1.0, t = 700.0) => region2(p, t);
        region2_metastable(p = 1.0, t = 450.0) => region2_metastable(p, t);
        region3(rho = 500.0, t = 650.0) => region3(rho, t);
        region3_pt(p = 25.0, t = 650.0) => region3::region3_pt(p, t);
        saturated_liquid_region3(t = 640.0) => region3::saturated_liquid_region3(t);
        saturated_vapor_region3(t = 640.0) => region3::saturated_vapor_region3(t);
        region5(p = 0.5, t = 1500.0) => region5(p, t);
        region5_thermal_coefficients(p = 0.5, t = 1500.0) => region5::region5_thermal_coefficients(p, t);
        region5_ph(p = 0.5, h = 5000.0) => region5::region5_ph(p, h);
        region5_ps(p = 0.5, s = 9.0) => region5::region5_ps(p, s);
        saturation_pressure(t = 300.0) => saturation_pressure(t);
        saturation_temperature(p = 1.0) => saturation_temperature(p);
        saturation_pressure_slope(t = 300.0) => region4::saturation_pressure_slope(t);
        saturation_temperature_slope(p = 1.0) => region4::saturation_temperature_slope(p);
        vaporization_enthalpy(t = 450.0) => region4::vaporization_enthalpy(t);
        b23_pressure(t = 700.0) => b23_pressure(t);
        b23_temperature(p = 40.0) => b23_temperature(p);
    }
}

#[test]
fn transport_and_optical() {
    sweeps! {
        surface_tension(t = 300.0) => surface_tension(t);
        viscosity(rho = 100.0, t = 500.0) => viscosity(rho, t);
        thermal_conductivity_background(rho = 100.0, t = 500.0) => thermal_conductivity_background(rho, t);
        thermal_conductivity(p = 3.0, t = 300.0) => thermal_conductivity(p, t);
        thermal_conductivity_rho_t(rho = 500.0, t = 650.0) => thermal_conductivity_rho_t(rho, t);
        dielectric_constant(t = 300.0, rho = 1000.0) => dielectric_constant(t, rho);
        refractive_index(t = 300.0, rho = 1000.0, w = 0.589) => refractive_index(t, rho, w);
        ionization_pkw(t = 300.0, rho = 1000.0) => ionization::ionization_pkw(t, rho);
        ionization_pkw_pt(p = 25.0, t = 300.0) => ionization::ionization_pkw_pt(p, t);
        ionization_pkw_saturated_liquid(t = 300.0) => ionization::ionization_pkw_saturated_liquid(t);
        neutral_ph(p = 25.0, t = 300.0) => ionization::neutral_ph(p, t);
    }
}

#[test]
fn selection_and_state_pairs() {
    let a = region2(1.0_f64, 700.0).unwrap();
    sweeps! {
        region_of(p = 3.0, t = 300.0) => region_of(p, t);
        state_pt(p = 3.0, t = 300.0) => state_pt(p, t);
        saturated_liquid(t = 300.0) => saturated_liquid(t);
        saturated_vapor(t = 300.0) => saturated_vapor(t);
        state_ph(p = 3.0, h = 100.0) => select::state_ph(p, h);
        state_ps(p = 3.0, s = 0.5) => select::state_ps(p, s);
        thermal_coefficients_pt(p = 3.0, t = 300.0) => select::thermal_coefficients_pt(p, t);
        quality_ph(p = 1.0, h = 2000.0) => select::quality_ph(p, h);
        quality_ps(p = 1.0, s = 5.0) => select::quality_ps(p, s);
        wet_properties_px(p = 1.0, x = 0.5) => select::wet_properties_px(p, x);
        state_ts(t = a.t, s = a.s) => state_ts(t, s);
        state_tv(t = a.t, v = a.v) => state_tv(t, v);
        state_trho(t = a.t, rho = a.rho) => state_trho(t, rho);
        state_pv(p = a.p, v = a.v) => state_pv(p, v);
        state_hs(h = a.h, s = a.s) => state_hs(h, s);
        pressures_ts(t = a.t, s = a.s) => pressures_ts(t, s);
        steam_state(p = 3.0, t = 300.0) => whole_task::steam_state(p, t);
    }
    sweeps_wet! {
        state_px(p = 1.0, x = 0.5) => state_px(p, x);
        state_tx(t = 450.0, x = 0.5) => state_tx(t, x);
    }
}

#[test]
fn by_name_calls() {
    sweeps! {
        state_from(p = 10.0, t = 700.0) => state_from(Property::Pressure, p, Property::Temperature, t);
        property(p = 10.0, t = 700.0) => property(Property::Density, Property::Pressure, p, Property::Temperature, t);
        property_text(p = 10.0, t = 700.0) => property_text("D", "P", p, "T", t);
    }
}

#[test]
fn empty_and_wrong_lengths_do_not_panic() {
    // The batch and bulk calls take lists; a wrong length is an error.
    let mut none: [Result<f64, Error>; 0] = [];
    let mut one = [Ok(0.0)];
    for input in [&[][..], &[700.0][..], &[700.0, 800.0][..]] {
        for output in [&mut none[..], &mut one[..]] {
            let result = catch_unwind(AssertUnwindSafe(|| {
                b23_pressure_batch(input, output).is_ok()
            }));
            assert!(result.is_ok(), "panic in b23_pressure_batch");
        }
    }
    let result = catch_unwind(|| bulk::find(""));
    assert!(result.is_ok(), "panic in find");
}

// not here: batch_kernel: gives a text, no numbers
// not here: force_scalar_kernel: switch with no numbers
// not here: version: gives a text, no numbers
// not here: error_kind: whole-number code of the C interface; no real arguments
// not here: error_kind_name: gives a text
// not here: function_count: no arguments
// not here: function_id: takes a name, no numbers
// not here: function_shape: whole numbers of the C interface, checked in tests/bulk.rs
// not here: call_batch: C interface with raw pointers; wrong lengths are checked in tests/bulk.rs
// not here: call_batch_stats: C interface with raw pointers; wrong lengths are checked in tests/bulk_statistics.rs
// not here: stats_merge: counts and sums, no input of the physical kind
// not here: summary_merge: counts and sums, no input of the physical kind
// not here: note_text: gives a text for a note code
