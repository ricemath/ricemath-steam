//! Exports of the state-pair functions that need more than the plain forms: the pressures of
//! `(t, s)`, `state_ts` with both roots in the error detail, and the by-name property call.

use core::ffi::{CStr, c_char};

use ricemath_steam::Float;
use ricemath_steam::by_name::{self, Property};
use ricemath_steam::state_pairs;

use super::{
    Fault, RM_STEAM_DETAIL_EXPECTED_VALUE, RM_STEAM_DETAIL_FOUND_VALUE, RM_STEAM_INVALID_INPUT,
    RM_STEAM_NULL_POINTER, RmSteamErrorDetail, RmSteamState, fault_of, finish, run, run_value,
};

/// Property codes of the integer form, in the order of the Rust enum.
const NAMES: &str = "0 temperature, 1 pressure, 2 enthalpy, 3 entropy, 4 volume, 5 density, 6 internal_energy, 7 cp, 8 cv, 9 speed_of_sound, 10 quality, 11 viscosity, 12 thermal_conductivity, 13 surface_tension, 14 prandtl";

fn property_of(code: i32, position: i32) -> Result<Property, Fault> {
    Ok(match code {
        0 => Property::Temperature,
        1 => Property::Pressure,
        2 => Property::Enthalpy,
        3 => Property::Entropy,
        4 => Property::Volume,
        5 => Property::Density,
        6 => Property::InternalEnergy,
        7 => Property::Cp,
        8 => Property::Cv,
        9 => Property::SpeedOfSound,
        10 => Property::Quality,
        11 => Property::Viscosity,
        12 => Property::ThermalConductivity,
        13 => Property::SurfaceTension,
        14 => Property::PrandtlNumber,
        _ => {
            return Err(Fault {
                code: RM_STEAM_INVALID_INPUT + 256 * (position + 1),
                field: "property",
                reason: NAMES,
            });
        }
    })
}

/// Reads one C string; null and bad UTF-8 are errors at `position`.
///
/// # Safety
/// `p` is null or points to a zero-ended string that stays valid for the call.
unsafe fn text_of<'a>(p: *const c_char, position: i32) -> Result<&'a str, Fault> {
    if p.is_null() {
        return Err(Fault {
            code: RM_STEAM_NULL_POINTER + 256 * (position + 1),
            field: "name",
            reason: "the pointer is null",
        });
    }
    // SAFETY: not null; the caller guarantees a zero-ended string.
    let c = unsafe { CStr::from_ptr(p) };
    c.to_str().map_err(|_| Fault {
        code: RM_STEAM_INVALID_INPUT + 256 * (position + 1),
        field: "name",
        reason: "the name is not UTF-8",
    })
}

/// # Safety
/// `out` and `detail` follow the contract of the header.
unsafe fn property_generic<T: Float>(
    codes: [i32; 3],
    values: [T; 2],
    out: *mut T,
    detail: *mut RmSteamErrorDetail,
) -> i32 {
    let inputs = ["output", "input1", "value1", "input2", "value2"];
    // SAFETY: the caller upholds the contract of `out`.
    let result = unsafe {
        run_value(&inputs, out, || {
            let o = property_of(codes[0], 0)?;
            let i1 = property_of(codes[1], 1)?;
            let i2 = property_of(codes[2], 3)?;
            by_name::property(o, i1, values[0], i2, values[1])
                .map(T::from_f64)
                .map_err(|e| fault_of(&e, &inputs))
        })
    };
    // SAFETY: the caller upholds the contract of `detail`.
    unsafe { finish(result, detail) }
}

/// # Safety
/// `out` and `detail` follow the contract of the header; the names are zero-ended strings or null.
unsafe fn property_text_generic<T: Float>(
    names: [*const c_char; 3],
    values: [T; 2],
    out: *mut T,
    detail: *mut RmSteamErrorDetail,
) -> i32 {
    let inputs = ["output", "input1", "value1", "input2", "value2"];
    // SAFETY: the caller guarantees null or zero-ended strings.
    let o = unsafe { text_of(names[0], 0) };
    // SAFETY: as above.
    let i1 = unsafe { text_of(names[1], 1) };
    // SAFETY: as above.
    let i2 = unsafe { text_of(names[2], 3) };
    // SAFETY: the caller upholds the contract of `out`.
    let result = unsafe {
        run_value(&inputs, out, || {
            let (o, i1, i2) = (o?, i1?, i2?);
            by_name::property_text(o, i1, values[0], i2, values[1])
                .map(T::from_f64)
                .map_err(|e| fault_of(&e, &inputs))
        })
    };
    // SAFETY: the caller upholds the contract of `detail`.
    unsafe { finish(result, detail) }
}

/// # Safety
/// `out` and `detail` follow the contract of the header.
unsafe fn pressures_generic<T: Float>(
    t: T,
    s: T,
    out: *mut [T; 2],
    detail: *mut RmSteamErrorDetail,
) -> i32 {
    let inputs = ["t", "s"];
    // SAFETY: the caller upholds the contract of `out`.
    let result = unsafe {
        run_value(&inputs, out, || {
            state_pairs::pressures_ts(t, s)
                .map(|(a, b)| [a, b.unwrap_or_else(|| T::from_f64(f64::NAN))])
                .map_err(|e| fault_of(&e, &inputs))
        })
    };
    // SAFETY: the caller upholds the contract of `detail`.
    unsafe { finish(result, detail) }
}

/// # Safety
/// `out` and `detail` follow the contract of the header.
unsafe fn state_ts_generic<T: Float>(
    t: T,
    s: T,
    out: *mut RmSteamState<T>,
    detail: *mut RmSteamErrorDetail,
) -> i32 {
    let inputs = ["t", "s"];
    // SAFETY: the caller upholds the contract of `out`.
    let result = unsafe { run(&inputs, out, || state_pairs::state_ts(t, s)) };
    let ambiguous = match &result {
        Err(fault) if fault.reason.starts_with("ambiguous") => state_pairs::pressures_ts(t, s)
            .ok()
            .map(|pair| (fault, pair)),
        _ => None,
    };
    if let Some((fault, (a, b))) = ambiguous {
        let mut d = fault.detail();
        d.set |= RM_STEAM_DETAIL_EXPECTED_VALUE | RM_STEAM_DETAIL_FOUND_VALUE;
        d.expected_value = a.to_f64();
        d.found_value = b.map_or(f64::NAN, Float::to_f64);
        if !detail.is_null() {
            // SAFETY: the caller guarantees alignment, validity and no overlap; null was checked.
            unsafe { detail.write(d) };
        }
        return d.code;
    }
    // SAFETY: the caller upholds the contract of `detail`.
    unsafe { finish(result, detail) }
}

/// Property of the output code at two inputs, each a property code and its value.
///
/// # Safety
/// `out` is null or valid for one write; `detail` is null or valid for one struct write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_property(
    output: i32,
    input1: i32,
    value1: f64,
    input2: i32,
    value2: f64,
    out: *mut f64,
    detail: *mut RmSteamErrorDetail,
) -> i32 {
    // SAFETY: the caller upholds the contract.
    unsafe { property_generic([output, input1, input2], [value1, value2], out, detail) }
}

/// Single-precision form of `rm_steam_property`.
///
/// # Safety
/// `out` is null or valid for one write; `detail` is null or valid for one struct write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_property_f32(
    output: i32,
    input1: i32,
    value1: f32,
    input2: i32,
    value2: f32,
    out: *mut f32,
    detail: *mut RmSteamErrorDetail,
) -> i32 {
    // SAFETY: the caller upholds the contract.
    unsafe { property_generic([output, input1, input2], [value1, value2], out, detail) }
}

/// Property by text names (full names or letters, no case).
///
/// # Safety
/// The names are null or zero-ended strings; `out` and `detail` as in `rm_steam_property`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_property_text(
    output: *const c_char,
    input1: *const c_char,
    value1: f64,
    input2: *const c_char,
    value2: f64,
    out: *mut f64,
    detail: *mut RmSteamErrorDetail,
) -> i32 {
    // SAFETY: the caller upholds the contract.
    unsafe { property_text_generic([output, input1, input2], [value1, value2], out, detail) }
}

/// Single-precision form of `rm_steam_property_text`.
///
/// # Safety
/// The names are null or zero-ended strings; `out` and `detail` as in `rm_steam_property`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_property_text_f32(
    output: *const c_char,
    input1: *const c_char,
    value1: f32,
    input2: *const c_char,
    value2: f32,
    out: *mut f32,
    detail: *mut RmSteamErrorDetail,
) -> i32 {
    // SAFETY: the caller upholds the contract.
    unsafe { property_text_generic([output, input1, input2], [value1, value2], out, detail) }
}

/// Pressures `MPa` that have entropy `s` at temperature `t`: `out[0]`, and `out[1]` (NaN if one root).
///
/// # Safety
/// `out` is null or valid for two doubles; `detail` as in the header.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_pressures_ts(
    t: f64,
    s: f64,
    out: *mut [f64; 2],
    detail: *mut RmSteamErrorDetail,
) -> i32 {
    // SAFETY: the caller upholds the contract.
    unsafe { pressures_generic(t, s, out, detail) }
}

/// Single-precision form of `rm_steam_pressures_ts`.
///
/// # Safety
/// `out` is null or valid for two floats; `detail` as in the header.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_pressures_ts_f32(
    t: f32,
    s: f32,
    out: *mut [f32; 2],
    detail: *mut RmSteamErrorDetail,
) -> i32 {
    // SAFETY: the caller upholds the contract.
    unsafe { pressures_generic(t, s, out, detail) }
}

/// State at temperature `t` (K) and entropy `s`; on "ambiguous" the detail carries both pressures
/// in `expected_value` and `found_value` (NaN when only one root).
///
/// # Safety
/// `out` and `detail` follow the contract of the header.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_state_ts(
    t: f64,
    s: f64,
    out: *mut RmSteamState<f64>,
    detail: *mut RmSteamErrorDetail,
) -> i32 {
    // SAFETY: the caller upholds the contract.
    unsafe { state_ts_generic(t, s, out, detail) }
}

/// Single-precision form of `rm_steam_state_ts`.
///
/// # Safety
/// `out` and `detail` follow the contract of the header.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_state_ts_f32(
    t: f32,
    s: f32,
    out: *mut RmSteamState<f32>,
    detail: *mut RmSteamErrorDetail,
) -> i32 {
    // SAFETY: the caller upholds the contract.
    unsafe { state_ts_generic(t, s, out, detail) }
}
