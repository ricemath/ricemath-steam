//! Stateless C interface of `ricemath-steam`.
//!
//! Each function returns a status code and writes its output only on status 0. There is no error
//! state or allocation. Error details belong to the caller. Returned strings are static.

#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;

use ricemath_steam::select::Region;
use ricemath_steam::{Error, State};

mod bulk;
mod bulk_stats;
mod measured;
mod numbers;
mod pairs;
mod propagate;
mod uncertain;
mod whole;
pub use bulk::*;
pub use bulk_stats::*;
pub use measured::*;
pub use numbers::*;
pub use pairs::*;
pub use propagate::*;
pub use uncertain::*;
pub use whole::*;

// The core functions return errors and do not panic. A static library is the last Rust artifact of a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Status: success.
pub const RM_STEAM_OK: i32 = 0;
/// Status kind: an argument is not valid (`Error::InvalidInput`).
pub const RM_STEAM_INVALID_INPUT: i32 = 1;
/// Status kind: an argument is outside the range (`Error::OutOfRange`).
pub const RM_STEAM_OUT_OF_RANGE: i32 = 2;
/// Status kind: no value (`Error::NoValue`).
pub const RM_STEAM_NO_VALUE: i32 = 3;
/// Status kind: the output pointer is null.
pub const RM_STEAM_NULL_POINTER: i32 = 4;
/// Status kind: the core function panicked.
pub const RM_STEAM_PANIC: i32 = 5;
/// Status kind: an error variant that this version does not know.
pub const RM_STEAM_UNKNOWN_ERROR: i32 = 6;

/// IF97 region 1: liquid water.
pub const RM_STEAM_REGION_1: i32 = 1;
/// IF97 region 2: steam.
pub const RM_STEAM_REGION_2: i32 = 2;
/// IF97 region 3: dense fluid.
pub const RM_STEAM_REGION_3: i32 = 3;
/// IF97 region 5: high-temperature steam.
pub const RM_STEAM_REGION_5: i32 = 5;

/// Phase 1: liquid water.
pub const RM_STEAM_PHASE_LIQUID: i32 = 1;
/// Phase 2: steam.
pub const RM_STEAM_PHASE_VAPOR: i32 = 2;
/// Phase 3: above the critical pressure and the critical temperature.
pub const RM_STEAM_PHASE_SUPERCRITICAL: i32 = 3;

/// Maps an IF97 region to its C code, or the unknown-error code for a future variant.
#[must_use]
pub fn region_code(r: Region) -> i32 {
    match r {
        Region::One => RM_STEAM_REGION_1,
        Region::Two => RM_STEAM_REGION_2,
        Region::Three => RM_STEAM_REGION_3,
        Region::Five => RM_STEAM_REGION_5,
        _ => RM_STEAM_UNKNOWN_ERROR,
    }
}

fn known_region(r: Region) -> Result<i32, Fault> {
    let code = region_code(r);
    if code == RM_STEAM_UNKNOWN_ERROR {
        Err(Fault {
            code,
            field: "",
            reason: "the region is not known to this version",
        })
    } else {
        Ok(code)
    }
}

/// The expected integer is present.
pub const RM_STEAM_DETAIL_EXPECTED: u32 = 1;
/// The found integer is present.
pub const RM_STEAM_DETAIL_FOUND: u32 = 2;
/// The index is present.
pub const RM_STEAM_DETAIL_INDEX: u32 = 4;
/// The expected floating value is present.
pub const RM_STEAM_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found floating value is present.
pub const RM_STEAM_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned error detail, shared by the f64 and f32 interfaces.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSteamErrorDetail {
    /// The returned status code; zero on success.
    pub code: i32,
    /// Bits identifying valid numbers; absent numbers are zero.
    pub set: u32,
    /// Expected integer, valid with `RM_STEAM_DETAIL_EXPECTED`.
    pub expected: u64,
    /// Found integer, valid with `RM_STEAM_DETAIL_FOUND`.
    pub found: u64,
    /// Index, valid with `RM_STEAM_DETAIL_INDEX`.
    pub index: u64,
    /// Expected value, valid with `RM_STEAM_DETAIL_EXPECTED_VALUE`.
    pub expected_value: f64,
    /// Found value, valid with `RM_STEAM_DETAIL_FOUND_VALUE`.
    pub found_value: f64,
    /// Core argument name as UTF-8 followed by zero bytes.
    pub field: [c_char; 32],
    /// Reason as UTF-8 followed by zero bytes.
    pub reason: [c_char; 128],
}

const EMPTY_DETAIL: RmSteamErrorDetail = RmSteamErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};

/// A compact error before writing caller-owned details.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// Maps a core error, preserving its core field name and reason.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } | Error::OutOfRange { name, reason } => {
            (*name, *reason)
        }
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

impl Fault {
    /// Produces zero-filled details, truncating text only at UTF-8 boundaries.
    #[must_use]
    pub fn detail(&self) -> RmSteamErrorDetail {
        let mut d = EMPTY_DETAIL;
        d.code = self.code;
        copy_text(&mut d.field, self.field);
        copy_text(&mut d.reason, self.reason);
        d
    }
}

fn copy_text(dst: &mut [c_char], text: &str) {
    let limit = dst.len().saturating_sub(1);
    let len = text
        .char_indices()
        .map(|(i, c)| i + c.len_utf8())
        .take_while(|end| *end <= limit)
        .last()
        .unwrap_or(0);
    for (slot, byte) in dst.iter_mut().zip(text.bytes().take(len)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}

/// Writes the complete detail after the call (including a caught panic).
///
/// # Safety
/// `detail` is null or aligned and valid for one non-overlapping struct write.
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmSteamErrorDetail) -> i32 {
    let d = match result {
        Ok(()) => EMPTY_DETAIL,
        Err(fault) => fault.detail(),
    };
    if !detail.is_null() {
        // SAFETY: the caller guarantees alignment, validity and no overlap; null was checked.
        unsafe { detail.write(d) };
    }
    d.code
}

/// A state of water or steam (plain C struct).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSteamState<T> {
    /// Pressure, `MPa`.
    pub p: T,
    /// Temperature, K.
    pub t: T,
    /// Density, kg/m^3.
    pub rho: T,
    /// Specific volume, m^3/kg.
    pub v: T,
    /// Specific internal energy, kJ/kg.
    pub u: T,
    /// Specific enthalpy, kJ/kg.
    pub h: T,
    /// Specific entropy, kJ/(kg K).
    pub s: T,
    /// Specific isobaric heat capacity, kJ/(kg K).
    pub cp: T,
    /// Specific isochoric heat capacity, kJ/(kg K).
    pub cv: T,
    /// Speed of sound, m/s.
    pub w: T,
}

/// The status code of an error: `kind + 256 * (k + 1)`, `k` the 0-based position of the named
/// argument in `inputs`, or `kind` alone when the error names no argument.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (RM_STEAM_INVALID_INPUT, Some(*name)),
        Error::OutOfRange { name, .. } => (RM_STEAM_OUT_OF_RANGE, Some(*name)),
        Error::NoValue { .. } => (RM_STEAM_NO_VALUE, None),
        _ => (RM_STEAM_UNKNOWN_ERROR, None),
    };
    match name.and_then(|n| inputs.iter().position(|i| *i == n)) {
        Some(k) => kind + 256 * (i32::try_from(k).unwrap_or(0) + 1),
        None => kind,
    }
}

/// Copies a core state into the C struct, field by field.
#[must_use]
pub fn state_of<T: ricemath_steam::Float>(s: &State<T>) -> RmSteamState<T> {
    RmSteamState {
        p: s.p,
        t: s.t,
        rho: s.rho,
        v: s.v,
        u: s.u,
        h: s.h,
        s: s.s,
        cp: s.cp,
        cv: s.cv,
        w: s.w,
    }
}

/// Runs a core call and writes its state to `out` on success.
///
/// # Safety
/// `out` is null or valid for a write of one `RmSteamState<T>`.
unsafe fn run<T: ricemath_steam::Float>(
    inputs: &[&str],
    out: *mut RmSteamState<T>,
    call: impl FnOnce() -> Result<State<T>, Error>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(Fault {
            code: RM_STEAM_NULL_POINTER + 256 * (i32::try_from(inputs.len()).unwrap_or(0) + 1),
            field: "out",
            reason: "the pointer is null",
        });
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)) else {
        return Err(Fault {
            code: RM_STEAM_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = call();
    match result {
        Ok(s) => {
            let v = state_of(&s);
            // SAFETY: `out` is not null and the caller guarantees it is valid for one write.
            unsafe { out.write(v) };
            Ok(())
        }
        Err(e) => Err(fault_of(&e, inputs)),
    }
}

/// Runs a scalar or region call, preserving the output on errors and caught panics.
///
/// # Safety
/// `out` is null or aligned and valid for one write of `V`.
unsafe fn run_value<V>(
    inputs: &[&str],
    out: *mut V,
    call: impl FnOnce() -> Result<V, Fault>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(Fault {
            code: RM_STEAM_NULL_POINTER + 256 * (i32::try_from(inputs.len()).unwrap_or(0) + 1),
            field: "out",
            reason: "the pointer is null",
        });
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)) else {
        return Err(Fault {
            code: RM_STEAM_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = call();
    let value = result?;
    // SAFETY: null was checked and the caller guarantees a valid, aligned output.
    unsafe { out.write(value) };
    Ok(())
}

macro_rules! export_value {
    ($doc:literal, $n:ident, $T:ty, $V:ty, $core:path, $convert:path, $($a:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and valid for one result write.
        /// `detail` is null or aligned and valid for one struct write, without overlap
        /// with another argument. The library does not check overlap.
        /// A thread or task uses its own detail struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n($($a: $T,)+ out: *mut $V, detail: *mut RmSteamErrorDetail) -> i32 {
            let inputs = &[$(stringify!($a)),+];
            // SAFETY: the caller upholds the contract of `out`.
            let result = unsafe { run_value(inputs, out, || {
                #[cfg(all(test, feature = "std"))]
                crate::tests::panic_next_export();
                $core($($a),+).map_err(|e| fault_of(&e, inputs)).and_then($convert)
            }) };
            // SAFETY: the caller upholds the contract of `detail`.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! value1 {
    ($doc:literal, $f64n:ident, $f32n:ident, $core:path, $a:ident) => {
        export_value!($doc, $f64n, f64, f64, $core, Ok, $a);
        export_value!($doc, $f32n, f32, f32, $core, Ok, $a);
    };
}

macro_rules! value2 {
    ($doc:literal, $f64n:ident, $f32n:ident, $core:path, $a:ident, $b:ident) => {
        export_value!($doc, $f64n, f64, f64, $core, Ok, $a, $b);
        export_value!($doc, $f32n, f32, f32, $core, Ok, $a, $b);
    };
}

macro_rules! value3 {
    ($doc:literal, $f64n:ident, $f32n:ident, $core:path, $a:ident, $b:ident, $c:ident) => {
        export_value!($doc, $f64n, f64, f64, $core, Ok, $a, $b, $c);
        export_value!($doc, $f32n, f32, f32, $core, Ok, $a, $b, $c);
    };
}

macro_rules! export {
    ($doc:literal, $n:ident, $T:ty, $core:path, $($a:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and valid for a write of one state.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument. The library does not check overlap.
        /// A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n($($a: $T,)+ out: *mut RmSteamState<$T>, detail: *mut RmSteamErrorDetail) -> i32 {
            // SAFETY: the caller upholds the contract of `out`.
            let result = unsafe { run(&[$(stringify!($a)),+], out, || {
                #[cfg(all(test, feature = "std"))]
                crate::tests::panic_next_export();
                $core($($a),+)
            }) };
            // SAFETY: the caller upholds the contract of `detail`.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! state2 {
    ($doc:literal, $f64n:ident, $f32n:ident, $core:path, $a:ident, $b:ident) => {
        export!($doc, $f64n, f64, $core, $a, $b);
        export!($doc, $f32n, f32, $core, $a, $b);
    };
}

macro_rules! state1 {
    ($doc:literal, $f64n:ident, $f32n:ident, $core:path, $a:ident) => {
        export!($doc, $f64n, f64, $core, $a);
        export!($doc, $f32n, f32, $core, $a);
    };
}

macro_rules! array2 {
    ($doc:literal, $f64n:ident, $f32n:ident, $core:path, $len:literal, $a:ident, $b:ident) => {
        export_value!($doc, $f64n, f64, [f64; $len], $core, Ok, $a, $b);
        export_value!($doc, $f32n, f32, [f32; $len], $core, Ok, $a, $b);
    };
}

#[rustfmt::skip]
mod exports {
    use super::{RmSteamErrorDetail, RmSteamState, fault_of, finish, known_region, run, run_value};
    state2!("Region 1 state at pressure `p` (`MPa`) and temperature `t` (K).", rm_steam_region1, rm_steam_region1_f32, ricemath_steam::region1::region1, p, t);
    state2!("Region 2 state at pressure `p` (`MPa`) and temperature `t` (K).", rm_steam_region2, rm_steam_region2_f32, ricemath_steam::region2::region2, p, t);
    state2!("Region 3 state at density `rho` (kg/m^3) and temperature `t` (K).", rm_steam_region3, rm_steam_region3_f32, ricemath_steam::region3::region3, rho, t);
    state2!("Region 5 state at pressure `p` (`MPa`) and temperature `t` (K).", rm_steam_region5, rm_steam_region5_f32, ricemath_steam::region5::region5, p, t);
    state2!("State at pressure `p` (`MPa`) and temperature `t` (K), region chosen by the library.", rm_steam_state_pt, rm_steam_state_pt_f32, ricemath_steam::select::state_pt, p, t);
    state1!("Saturated liquid state at temperature `t` (K).", rm_steam_saturated_liquid, rm_steam_saturated_liquid_f32, ricemath_steam::select::saturated_liquid, t);
    state1!("Saturated vapor state at temperature `t` (K).", rm_steam_saturated_vapor, rm_steam_saturated_vapor_f32, ricemath_steam::select::saturated_vapor, t);
    value1!("Saturation pressure in `MPa` at temperature `t` (K).", rm_steam_saturation_pressure, rm_steam_saturation_pressure_f32, ricemath_steam::region4::saturation_pressure, t);
    value1!("Saturation temperature in K at pressure `p` (`MPa`).", rm_steam_saturation_temperature, rm_steam_saturation_temperature_f32, ricemath_steam::region4::saturation_temperature, p);
    value1!("B23 pressure in `MPa` at temperature `t` (K).", rm_steam_b23_pressure, rm_steam_b23_pressure_f32, ricemath_steam::b23::b23_pressure, t);
    value1!("B23 temperature in K at pressure `p` (`MPa`).", rm_steam_b23_temperature, rm_steam_b23_temperature_f32, ricemath_steam::b23::b23_temperature, p);
    value1!("Surface tension in N/m at temperature `t` (K).", rm_steam_surface_tension, rm_steam_surface_tension_f32, ricemath_steam::surface::surface_tension, t);
    value2!("Viscosity in Pa s at density `rho` (kg/m^3) and temperature `t` (K).", rm_steam_viscosity, rm_steam_viscosity_f32, ricemath_steam::viscosity::viscosity, rho, t);
    value2!("Background thermal conductivity in W/(m K) at density `rho` (kg/m^3) and temperature `t` (K).", rm_steam_thermal_conductivity_background, rm_steam_thermal_conductivity_background_f32, ricemath_steam::conductivity::thermal_conductivity_background, rho, t);
    value2!("Thermal conductivity with the critical enhancement in W/(m K) at pressure `p` (`MPa`) and temperature `t` (K).", rm_steam_thermal_conductivity, rm_steam_thermal_conductivity_f32, ricemath_steam::conductivity_critical::thermal_conductivity, p, t);
    value2!("Thermal conductivity with the critical enhancement in W/(m K) at density `rho` (kg/m^3) and temperature `t` (K).", rm_steam_thermal_conductivity_rho_t, rm_steam_thermal_conductivity_rho_t_f32, ricemath_steam::conductivity_critical::thermal_conductivity_rho_t, rho, t);
    state2!("Region 2 metastable vapor state at pressure `p` (`MPa`) and temperature `t` (K).", rm_steam_region2_metastable, rm_steam_region2_metastable_f32, ricemath_steam::region2_metastable::region2_metastable, p, t);
    value2!("Static dielectric constant (dimensionless) at temperature `t` (K) and density `rho` (kg/m^3).", rm_steam_dielectric_constant, rm_steam_dielectric_constant_f32, ricemath_steam::dielectric::dielectric_constant, t, rho);
    value3!("Refractive index (dimensionless) at temperature `t` (K), density `rho` (kg/m^3) and wavelength `wavelength` (um).", rm_steam_refractive_index, rm_steam_refractive_index_f32, ricemath_steam::refractive::refractive_index, t, rho, wavelength);
    export_value!("IF97 region number (dimensionless) at pressure `p` (`MPa`) and temperature `t` (K).", rm_steam_region_of, f64, i32, ricemath_steam::select::region_of, known_region, p, t);
    export_value!("IF97 region number (dimensionless) at pressure `p` (`MPa`) and temperature `t` (K).", rm_steam_region_of_f32, f32, i32, ricemath_steam::select::region_of, known_region, p, t);
    value1!("Slope of the saturation pressure in `MPa`/K at temperature `t` (K).", rm_steam_saturation_pressure_slope, rm_steam_saturation_pressure_slope_f32, ricemath_steam::region4::saturation_pressure_slope, t);
    value1!("Slope of the saturation temperature in K/`MPa` at pressure `p` (`MPa`).", rm_steam_saturation_temperature_slope, rm_steam_saturation_temperature_slope_f32, ricemath_steam::region4::saturation_temperature_slope, p);
    value1!("Enthalpy of vaporization in kJ/kg at temperature `t` (K).", rm_steam_vaporization_enthalpy, rm_steam_vaporization_enthalpy_f32, ricemath_steam::region4::vaporization_enthalpy, t);
    state2!("Region 3 state at pressure `p` (`MPa`) and temperature `t` (K).", rm_steam_region3_pt, rm_steam_region3_pt_f32, ricemath_steam::region3::region3_pt, p, t);
    state1!("Saturated liquid region 3 state at temperature `t` (K).", rm_steam_saturated_liquid_region3, rm_steam_saturated_liquid_region3_f32, ricemath_steam::region3::saturated_liquid_region3, t);
    state1!("Saturated vapor region 3 state at temperature `t` (K).", rm_steam_saturated_vapor_region3, rm_steam_saturated_vapor_region3_f32, ricemath_steam::region3::saturated_vapor_region3, t);
    array2!("Region 5 [alpha (1/K), kappa (1/`MPa`), mu (K/`MPa`)] at p (`MPa`), t (K).", rm_steam_region5_thermal_coefficients, rm_steam_region5_thermal_coefficients_f32, ricemath_steam::region5::region5_thermal_coefficients, 3, p, t);
    state2!("Region 5 state at p (`MPa`), h (kJ/kg).", rm_steam_region5_ph, rm_steam_region5_ph_f32, ricemath_steam::region5::region5_ph, p, h);
    state2!("Region 5 state at p (`MPa`), s (kJ/(kg K)).", rm_steam_region5_ps, rm_steam_region5_ps_f32, ricemath_steam::region5::region5_ps, p, s);
    state2!("Selected state at p (`MPa`), h (kJ/kg).", rm_steam_state_ph, rm_steam_state_ph_f32, ricemath_steam::select::state_ph, p, h);
    state2!("Selected state at p (`MPa`), s (kJ/(kg K)).", rm_steam_state_ps, rm_steam_state_ps_f32, ricemath_steam::select::state_ps, p, s);
    array2!("Selected [alpha (1/K), kappa (1/`MPa`), mu (K/`MPa`)] at p (`MPa`), t (K).", rm_steam_thermal_coefficients_pt, rm_steam_thermal_coefficients_pt_f32, ricemath_steam::select::thermal_coefficients_pt, 3, p, t);
    value2!("Vapor mass fraction at p (`MPa`), h (kJ/kg).", rm_steam_quality_ph, rm_steam_quality_ph_f32, ricemath_steam::select::quality_ph, p, h);
    value2!("Vapor mass fraction at p (`MPa`), s (kJ/(kg K)).", rm_steam_quality_ps, rm_steam_quality_ps_f32, ricemath_steam::select::quality_ps, p, s);
    array2!("Mixture [v, u, h, s] at p (`MPa`), vapor mass fraction x; IF97 units.", rm_steam_wet_properties_px, rm_steam_wet_properties_px_f32, ricemath_steam::select::wet_properties_px, 4, p, x);
    state2!("State at pressure `p` (`MPa`) and vapor mass fraction `x`.", rm_steam_state_px, rm_steam_state_px_f32, ricemath_steam::state_pairs::state_px, p, x);
    state2!("State at temperature `t` (K) and vapor mass fraction `x`.", rm_steam_state_tx, rm_steam_state_tx_f32, ricemath_steam::state_pairs::state_tx, t, x);
    state2!("State at temperature `t` (K) and specific volume `v` (m^3/kg).", rm_steam_state_tv, rm_steam_state_tv_f32, ricemath_steam::state_pairs::state_tv, t, v);
    state2!("State at temperature `t` (K) and density `rho` (kg/m^3).", rm_steam_state_trho, rm_steam_state_trho_f32, ricemath_steam::state_pairs::state_trho, t, rho);
    state2!("State at pressure `p` (`MPa`) and specific volume `v` (m^3/kg).", rm_steam_state_pv, rm_steam_state_pv_f32, ricemath_steam::state_pairs::state_pv, p, v);
    state2!("State at enthalpy `h` (kJ/kg) and entropy `s` (kJ/(kg K)).", rm_steam_state_hs, rm_steam_state_hs_f32, ricemath_steam::state_pairs::state_hs, h, s);
    value2!("Ionization constant pKw (dimensionless) at temperature `t` (K) and density `rho` (kg/m^3).", rm_steam_ionization_pkw, rm_steam_ionization_pkw_f32, ricemath_steam::ionization::ionization_pkw, t, rho);
    value2!("Ionization constant pKw (dimensionless) at pressure `p` (`MPa`) and temperature `t` (K).", rm_steam_ionization_pkw_pt, rm_steam_ionization_pkw_pt_f32, ricemath_steam::ionization::ionization_pkw_pt, p, t);
    value1!("Ionization constant pKw (dimensionless) of saturated liquid at temperature `t` (K).", rm_steam_ionization_pkw_saturated_liquid, rm_steam_ionization_pkw_saturated_liquid_f32, ricemath_steam::ionization::ionization_pkw_saturated_liquid, t);
    value2!("Neutral pH (dimensionless) at pressure `p` (`MPa`) and temperature `t` (K).", rm_steam_neutral_ph, rm_steam_neutral_ph_f32, ricemath_steam::ionization::neutral_ph, p, t);
}
pub use exports::*;

/// The kind of a status code (`code & 255`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_error_kind(code: i32) -> i32 {
    code & 255
}

/// The static name of the kind of a status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_error_kind_name(code: i32) -> *const c_char {
    match code & 255 {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"out_of_range",
        3 => c"no_value",
        4 => c"null_pointer",
        5 => c"panic",
        6 => c"unknown_error",
        7 => c"invalid_std_dev",
        8 => c"uncertain_unsupported",
        _ => c"unknown",
    }
    .as_ptr()
}

const VERSION_LEN: usize = ricemath_steam::VERSION.len() + 1;
static VERSION_BYTES: [u8; VERSION_LEN] = {
    let src = ricemath_steam::VERSION.as_bytes();
    let mut a = [0u8; VERSION_LEN];
    // SAFETY: `src` has `VERSION_LEN - 1` bytes and `a` has `VERSION_LEN`; they do not overlap.
    unsafe { core::ptr::copy_nonoverlapping(src.as_ptr(), a.as_mut_ptr(), src.len()) };
    a
};

/// The library version as a static string with a 0 byte at its end.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_version() -> *const c_char {
    VERSION_BYTES.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;
    use core::mem::{align_of, offset_of, size_of};

    #[cfg(feature = "std")]
    std::thread_local! {
        static PANIC_NEXT_EXPORT: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
    }

    #[cfg(feature = "std")]
    pub(super) fn panic_next_export() {
        assert!(!PANIC_NEXT_EXPORT.replace(false), "injected C export panic");
    }

    fn cs(p: *const c_char) -> &'static str {
        // SAFETY: every caller passes a pointer to a static C string.
        unsafe { CStr::from_ptr(p) }.to_str().unwrap()
    }

    fn dirty_detail() -> RmSteamErrorDetail {
        RmSteamErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: 1,
            found: 2,
            index: 3,
            expected_value: 4.0,
            found_value: 5.0,
            field: [7; 32],
            reason: [7; 128],
        }
    }

    fn text_is(actual: &[c_char], expected: &str) {
        assert!(expected.len() < actual.len());
        for (a, b) in actual
            .iter()
            .zip(expected.bytes().chain(core::iter::repeat(0)))
        {
            assert_eq!(*a, c_char::from_ne_bytes([b]));
        }
    }

    fn detail_is(d: &RmSteamErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(
            (d.code, d.set, d.expected, d.found, d.index),
            (code, 0, 0, 0, 0)
        );
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
        text_is(&d.field, field);
        text_is(&d.reason, reason);
    }

    #[rustfmt::skip]
    #[test]
    fn detail_layout() {
        type D = RmSteamErrorDetail;
        assert_eq!(size_of::<D>(), 208);
        assert_eq!([
            offset_of!(D, code), offset_of!(D, set), offset_of!(D, expected),
            offset_of!(D, found), offset_of!(D, index), offset_of!(D, expected_value),
            offset_of!(D, found_value), offset_of!(D, field), offset_of!(D, reason),
        ], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
        assert_eq!([RM_STEAM_DETAIL_EXPECTED, RM_STEAM_DETAIL_FOUND, RM_STEAM_DETAIL_INDEX,
            RM_STEAM_DETAIL_EXPECTED_VALUE, RM_STEAM_DETAIL_FOUND_VALUE], [1, 2, 4, 8, 16]);
    }

    #[rustfmt::skip]
    #[test]
    fn fault_details() {
        let cases = [
            (Error::InvalidInput { name: "rho", reason: "r" }, ["rho", "t", "out"], 257, "rho", "r"),
            (Error::OutOfRange { name: "q", reason: "x" }, ["p", "t", "out"], 2, "q", "x"),
            (Error::NoValue { reason: "the result is not a finite value of the type" },
                ["p", "t", "out"], 3, "", "the result is not a finite value of the type"),
        ];
        for (e, inputs, code, field, reason) in cases {
            detail_is(&fault_of(&e, &inputs).detail(), code, field, reason);
        }
    }

    #[test]
    fn detail_text_boundaries() {
        for (text, expected) in [
            (
                "abcdefghijklmnopqrstuvwxyz12345",
                "abcdefghijklmnopqrstuvwxyz12345",
            ),
            (
                "abcdefghijklmnopqrstuvwxyz123456",
                "abcdefghijklmnopqrstuvwxyz12345",
            ),
            (
                "abcdefghijklmnopqrstuvwxyz12345678901234",
                "abcdefghijklmnopqrstuvwxyz12345",
            ),
            (
                "abcdefghijklmnopqrstuvwxyz1234é",
                "abcdefghijklmnopqrstuvwxyz1234",
            ),
        ] {
            let d = Fault {
                code: 1,
                field: text,
                reason: text,
            }
            .detail();
            detail_is(&d, 1, expected, text);
            let bytes = d.field.map(|c| u8::from_ne_bytes(c.to_ne_bytes()));
            assert!(core::str::from_utf8(&bytes).is_ok());
        }
    }

    fn same<T: ricemath_steam::Float + PartialEq>(
        a: &RmSteamState<T>,
        b: &State<T>,
        bits: fn(T) -> u64,
    ) {
        let e = state_of(b);
        let pairs = [
            (a.p, e.p),
            (a.t, e.t),
            (a.rho, e.rho),
            (a.v, e.v),
            (a.u, e.u),
            (a.h, e.h),
            (a.s, e.s),
            (a.cp, e.cp),
            (a.cv, e.cv),
            (a.w, e.w),
        ];
        for (x, y) in pairs {
            assert_eq!(bits(x), bits(y));
        }
    }

    macro_rules! suite {
        ($m:ident, $T:ty, $sfx:literal, $bits:expr, $r1:ident, $r2:ident, $r3:ident, $r5:ident, $pt:ident, $sl:ident, $sv:ident) => {
            mod $m {
                use super::*;
                type T = $T;
                type Two = unsafe extern "C" fn(T, T, *mut RmSteamState<T>, *mut RmSteamErrorDetail) -> i32;
                type One = unsafe extern "C" fn(T, *mut RmSteamState<T>, *mut RmSteamErrorDetail) -> i32;
                const NAN: T = T::NAN;

                fn marker() -> RmSteamState<T> {
                    RmSteamState {
                        p: 7.0,
                        t: 7.0,
                        rho: 7.0,
                        v: 7.0,
                        u: 7.0,
                        h: 7.0,
                        s: 7.0,
                        cp: 7.0,
                        cv: 7.0,
                        w: 7.0,
                    }
                }

                fn two(
                    f: Two,
                    c: fn(T, T) -> Result<State<T>, Error>,
                    a: T,
                    b: T,
                ) {
                    let mut o = marker();
                    // SAFETY: `o` is a valid output.
                    assert_eq!(unsafe { f(a, b, &raw mut o, core::ptr::null_mut()) }, 0);
                    same(&o, &c(a, b).unwrap(), $bits);
                }

                fn one(
                    f: One,
                    c: fn(T) -> Result<State<T>, Error>,
                    a: T,
                ) {
                    let mut o = marker();
                    // SAFETY: `o` is a valid output.
                    assert_eq!(unsafe { f(a, &raw mut o, core::ptr::null_mut()) }, 0);
                    same(&o, &c(a).unwrap(), $bits);
                }

                fn fails2(
                    f: Two,
                    a: T,
                    b: T,
                    code: i32,
                ) {
                    let mut o = marker();
                    // SAFETY: `o` is a valid output.
                    assert_eq!(unsafe { f(a, b, &raw mut o, core::ptr::null_mut()) }, code);
                    assert_eq!(o, marker());
                }

                fn detailed_error(
                    f: Two,
                    a: T,
                    b: T,
                    code: i32,
                    field: &str,
                    reason: &str,
                ) {
                    let mut o = marker();
                    let mut d = dirty_detail();
                    // SAFETY: outputs are valid, aligned and do not overlap.
                    assert_eq!(unsafe { f(a, b, &raw mut o, &raw mut d) }, code);
                    assert_eq!(o, marker());
                    detail_is(&d, code, field, reason);
                    fails2(f, a, b, code);
                }

                #[test]
                fn error_details_and_clear() {
                    detailed_error(
                        $r1,
                        -1.0,
                        300.0,
                        257,
                        "p",
                        "must be finite and greater than 0",
                    );
                    detailed_error($r1, 3.0, 700.0, 514, "t", "273.15 K <= t <= 623.15 K");
                    detailed_error($pt, 50.0, 700.0, 258, "p", "region 3 needs the density");
                    let mut d = dirty_detail();
                    assert_eq!(
                        // SAFETY: null output is allowed; detail is valid and aligned.
                        unsafe { $r1(-1.0, 300.0, core::ptr::null_mut(), &raw mut d) },
                        772
                    );
                    detail_is(&d, 772, "out", "the pointer is null");
                    d = dirty_detail();
                    assert_eq!(
                        // SAFETY: null output is allowed; detail is valid and aligned.
                        unsafe { $sl(300.0, core::ptr::null_mut(), &raw mut d) },
                        516
                    );
                    detail_is(&d, 516, "out", "the pointer is null");
                    let mut o = marker();
                    // SAFETY: outputs are valid, aligned and do not overlap.
                    assert_eq!(unsafe { $r1(3.0, 300.0, &raw mut o, &raw mut d) }, 0);
                    detail_is(&d, 0, "", "");
                    same(
                        &o,
                        &ricemath_steam::region1::region1::<T>(3.0, 300.0).unwrap(),
                        $bits,
                    );
                }

                #[cfg(feature = "std")]
                #[test]
                fn panic_detail() {
                    let mut o = marker();
                    let mut d = dirty_detail();
                    // SAFETY: `o` is a valid output.
                    let result = unsafe { run::<T>(&["p", "t"], &raw mut o, || panic!("test")) };
                    // SAFETY: `d` is valid and aligned for one write.
                    assert_eq!(unsafe { finish(result, &raw mut d) }, 5);
                    detail_is(&d, 5, "", "the library had an internal error");
                    assert_eq!(o, marker());
                }

                // Given an injected panic, the exported C ABI preserves output and writes full detail.
                #[cfg(feature = "std")]
                #[test]
                fn exported_state_panic_detail() {
                    let mut out = marker();
                    let mut d = dirty_detail();
                    PANIC_NEXT_EXPORT.set(true);
                    // SAFETY: output and detail are aligned, valid and disjoint.
                    let status = unsafe { $r1(3.0, 300.0, &raw mut out, &raw mut d) };
                    assert_eq!(status, RM_STEAM_PANIC);
                    detail_is(&d, RM_STEAM_PANIC, "", "the library had an internal error");
                    assert_eq!(cs(rm_steam_error_kind_name(status)), "panic");
                    assert_eq!(out, marker());
                    // SAFETY: output and detail are aligned, valid and disjoint.
                    assert_eq!(unsafe { $r1(3.0, 300.0, &raw mut out, &raw mut d) }, 0);
                    detail_is(&d, 0, "", "");
                }

                #[cfg(feature = "std")]
                #[test]
                fn independent_threads() {
                    std::thread::scope(|s| {
                        s.spawn(|| {
                            detailed_error(
                                $r1,
                                -1.0,
                                300.0,
                                257,
                                "p",
                                "must be finite and greater than 0",
                            )
                        });
                        s.spawn(|| {
                            detailed_error($r1, 3.0, 700.0, 514, "t", "273.15 K <= t <= 623.15 K")
                        });
                        s.spawn(|| {
                            detailed_error($pt, 50.0, 700.0, 258, "p", "region 3 needs the density")
                        });
                        s.spawn(|| {
                            detailed_error(
                                $r1,
                                3.0,
                                NAN,
                                513,
                                "t",
                                "must be finite and greater than 0",
                            )
                        });
                    });
                }

                #[test]
                fn values() {
                    two($r1, ricemath_steam::region1::region1::<T>, 3.0, 300.0);
                    two($r1, ricemath_steam::region1::region1::<T>, 80.0, 500.0);
                    two($r2, ricemath_steam::region2::region2::<T>, 0.0035, 300.0);
                    two($r2, ricemath_steam::region2::region2::<T>, 30.0, 700.0);
                    two($r3, ricemath_steam::region3::region3::<T>, 500.0, 650.0);
                    two($r5, ricemath_steam::region5::region5::<T>, 30.0, 1500.0);
                    two($pt, ricemath_steam::select::state_pt::<T>, 3.0, 300.0);
                    two($pt, ricemath_steam::select::state_pt::<T>, 30.0, 1500.0);
                    for t in [300.0, 600.0] {
                        one($sl, ricemath_steam::select::saturated_liquid::<T>, t);
                        one($sv, ricemath_steam::select::saturated_vapor::<T>, t);
                    }
                }

                #[test]
                fn errors() {
                    fails2($r1, -1.0, 300.0, 1 + 256);
                    fails2($r1, 3.0, NAN, 1 + 256 * 2);
                    fails2($r1, 3.0, 700.0, 2 + 256 * 2);
                    fails2($r5, 60.0, 1500.0, 2 + 256);
                    fails2($pt, 50.0, 700.0, 2 + 256);
                    let mut o = marker();
                    assert_eq!(
                        // SAFETY: `o` is valid; null detail is allowed.
                        unsafe { $sl(650.0, &raw mut o, core::ptr::null_mut()) },
                        2 + 256
                    );
                    assert_eq!(o, marker());
                }

                #[test]
                fn null_out() {
                    let c2 =
                        // SAFETY: null output and detail are allowed.
                        unsafe { $r1(3.0, 300.0, core::ptr::null_mut(), core::ptr::null_mut()) };
                    // SAFETY: a null output is allowed.
                    let c1 = unsafe { $sl(300.0, core::ptr::null_mut(), core::ptr::null_mut()) };
                    assert_eq!((c2, c1), (4 + 256 * 3, 4 + 256 * 2));
                }
            }
        };
    }

    #[rustfmt::skip]
    mod suites {
        use super::*;
        suite!(f64s, f64, "", f64::to_bits, rm_steam_region1, rm_steam_region2, rm_steam_region3, rm_steam_region5, rm_steam_state_pt, rm_steam_saturated_liquid, rm_steam_saturated_vapor);
        suite!(f32s, f32, "_f32", |x: f32| u64::from(x.to_bits()), rm_steam_region1_f32, rm_steam_region2_f32, rm_steam_region3_f32, rm_steam_region5_f32, rm_steam_state_pt_f32, rm_steam_saturated_liquid_f32, rm_steam_saturated_vapor_f32);
    }

    // Given a panicking scalar call, when caught, then output survives and finish writes details.
    #[cfg(feature = "std")]
    #[test]
    fn value_panic_detail() {
        let mut out = 7_i32;
        let mut d = dirty_detail();
        // SAFETY: output is valid and aligned.
        let result = unsafe { run_value(&["t"], &raw mut out, || panic!("test")) };
        // SAFETY: detail is valid and does not overlap output.
        assert_eq!(unsafe { finish(result, &raw mut d) }, RM_STEAM_PANIC);
        assert_eq!(out, 7);
        detail_is(&d, 5, "", "the library had an internal error");
    }

    macro_rules! value_suite {
        ($m:ident, $T:ty, $sp:ident, $st:ident, $bp:ident, $bt:ident, $sf:ident, $mu:ident, $tc:ident, $region:ident) => {
            mod $m {
                use super::*;
                type T = $T;
                type One = unsafe extern "C" fn(T, *mut T, *mut RmSteamErrorDetail) -> i32;
                type CoreOne = fn(T) -> Result<T, Error>;
                type CoreTwo = fn(T, T) -> Result<T, Error>;
                type Two = unsafe extern "C" fn(T, T, *mut T, *mut RmSteamErrorDetail) -> i32;

                // Given an injected panic, the scalar C export preserves output and writes full detail.
                #[cfg(feature = "std")]
                #[test]
                fn exported_scalar_panic_detail() {
                    let mut out: T = -7.0;
                    let mut d = dirty_detail();
                    PANIC_NEXT_EXPORT.set(true);
                    // SAFETY: output and detail are aligned, valid and disjoint.
                    let status = unsafe { $sp(300.0, &raw mut out, &raw mut d) };
                    assert_eq!(status, RM_STEAM_PANIC);
                    detail_is(&d, RM_STEAM_PANIC, "", "the library had an internal error");
                    assert_eq!(cs(rm_steam_error_kind_name(status)), "panic");
                    assert_eq!(out, -7.0);
                    // SAFETY: output and detail are aligned, valid and disjoint.
                    assert_eq!(unsafe { $sp(300.0, &raw mut out, &raw mut d) }, 0);
                    detail_is(&d, 0, "", "");
                }

                // Given valid inputs, when scalar exports run, then their bits match the core.
                #[test]
                fn values() {
                    let boundary = ricemath_steam::b23_pressure(623.15_f64).unwrap();
                    let boundary = <T as ricemath_steam::Float>::from_f64(boundary);
                    let ones: [(One, CoreOne, &[T]); 5] = [
                        (
                            $sp,
                            ricemath_steam::saturation_pressure,
                            &[300.0, 373.15, 647.096],
                        ),
                        ($st, ricemath_steam::saturation_temperature, &[0.1, 22.064]),
                        ($bp, ricemath_steam::b23_pressure, &[623.15, 800.0]),
                        ($bt, ricemath_steam::b23_temperature, &[boundary, 60.0]),
                        ($sf, ricemath_steam::surface_tension, &[300.0, 647.096]),
                    ];
                    let marker: T = 7.0;
                    let mut out = marker;
                    let mut d = dirty_detail();
                    for (f, core, inputs) in ones {
                        for &a in inputs {
                            let before = out.to_bits();
                            // SAFETY: output and detail are valid and do not overlap.
                            let code = unsafe { f(a, &raw mut out, &raw mut d) };
                            match core(a) {
                                Ok(value) => {
                                    assert_eq!(code, 0);
                                    assert_eq!(out.to_bits(), value.to_bits());
                                    detail_is(&d, 0, "", "");
                                }
                                Err(e) => {
                                    // The f64 B23 boundary rounds below the inverse's lower bound.
                                    assert_eq!(a.to_bits(), boundary.to_bits());
                                    assert_eq!(code, 258);
                                    assert_eq!(code, error_code(&e, &["p"]));
                                    assert_eq!(out.to_bits(), before);
                                }
                            }
                        }
                    }
                    let twos: [(Two, CoreTwo); 2] = [
                        ($mu, ricemath_steam::viscosity),
                        ($tc, ricemath_steam::thermal_conductivity_background),
                    ];
                    for (f, core) in twos {
                        for (a, b) in [(0.0, 298.15), (1000.0, 300.0), (300.0, 700.0)] {
                            // SAFETY: output is valid; null detail is allowed.
                            assert_eq!(unsafe { f(a, b, &raw mut out, core::ptr::null_mut()) }, 0);
                            assert_eq!(out.to_bits(), core(a, b).unwrap().to_bits());
                        }
                    }
                }

                // Given four regions, when classified, then the C codes match IF97 and the core.
                #[test]
                fn regions() {
                    for (p, t, expected) in [
                        (3.0, 300.0, 1),
                        (0.0035, 300.0, 2),
                        (50.0, 700.0, 3),
                        (30.0, 1500.0, 5),
                    ] {
                        let mut out = -1;
                        assert_eq!(
                            // SAFETY: output is valid; null detail is allowed.
                            unsafe { $region(p, t, &raw mut out, core::ptr::null_mut()) },
                            0
                        );
                        assert_eq!(out, expected);
                        assert_eq!(out, region_code(ricemath_steam::region_of(p, t).unwrap()));
                    }
                    let mut out = -1;
                    assert_eq!(
                        // SAFETY: output is valid; null detail is allowed.
                        unsafe { $region(60.0, 1500.0, &raw mut out, core::ptr::null_mut()) },
                        258
                    );
                    assert_eq!(out, -1);
                    assert_eq!(
                        // SAFETY: null output and detail are allowed.
                        unsafe {
                            $region(3.0, 300.0, core::ptr::null_mut(), core::ptr::null_mut())
                        },
                        772
                    );
                }

                // Given invalid inputs, when called with either detail form, then outputs survive.
                #[test]
                fn errors_and_details() {
                    let ones: [(One, T, i32, &str, &str); 3] = [
                        ($sp, 700.0, 258, "t", "273.15 K <= t <= 647.096 K"),
                        ($st, -1.0, 257, "p", "must be finite and greater than 0"),
                        ($bt, 10.0, 258, "p", "16.5291643 <= p <= 100 MPa"),
                    ];
                    let marker: T = 7.0;
                    let mut out = marker;
                    let mut d = dirty_detail();
                    for (f, a, code, field, reason) in ones {
                        // SAFETY: output and detail are valid and do not overlap.
                        assert_eq!(unsafe { f(a, &raw mut out, &raw mut d) }, code);
                        detail_is(&d, code, field, reason);
                        // SAFETY: output is valid; null detail is allowed.
                        assert_eq!(unsafe { f(a, &raw mut out, core::ptr::null_mut()) }, code);
                        assert_eq!(out.to_bits(), marker.to_bits());
                    }
                    for (rho, t, code, field, reason) in [
                        (-1.0, 300.0, 257, "rho", "must be finite and at least 0"),
                        (1000.0, 1200.0, 514, "t", "273.15 K <= t <= 1173.15 K"),
                    ] {
                        // SAFETY: output and detail are valid and do not overlap.
                        assert_eq!(unsafe { $mu(rho, t, &raw mut out, &raw mut d) }, code);
                        detail_is(&d, code, field, reason);
                        assert_eq!(
                            // SAFETY: output is valid; null detail is allowed.
                            unsafe { $mu(rho, t, &raw mut out, core::ptr::null_mut()) },
                            code
                        );
                        assert_eq!(out.to_bits(), marker.to_bits());
                    }
                }

                // Given null outputs, when called, then pointer errors take priority over inputs.
                #[test]
                fn null_outputs() {
                    let mut d = dirty_detail();
                    assert_eq!(
                        // SAFETY: null output is allowed; detail is valid.
                        unsafe { $mu(-1.0, 300.0, core::ptr::null_mut(), &raw mut d) },
                        772
                    );
                    detail_is(&d, 772, "out", "the pointer is null");
                    assert_eq!(
                        // SAFETY: null output and detail are allowed.
                        unsafe { $mu(-1.0, 300.0, core::ptr::null_mut(), core::ptr::null_mut()) },
                        772
                    );
                    assert_eq!(
                        // SAFETY: null output is allowed; detail is valid.
                        unsafe { $sp(700.0, core::ptr::null_mut(), &raw mut d) },
                        516
                    );
                    detail_is(&d, 516, "out", "the pointer is null");
                }
            }
        };
    }

    #[rustfmt::skip]
    mod value_suites {
        use super::*;
        value_suite!(values64, f64, rm_steam_saturation_pressure, rm_steam_saturation_temperature, rm_steam_b23_pressure, rm_steam_b23_temperature, rm_steam_surface_tension, rm_steam_viscosity, rm_steam_thermal_conductivity_background, rm_steam_region_of);
        value_suite!(values32, f32, rm_steam_saturation_pressure_f32, rm_steam_saturation_temperature_f32, rm_steam_b23_pressure_f32, rm_steam_b23_temperature_f32, rm_steam_surface_tension_f32, rm_steam_viscosity_f32, rm_steam_thermal_conductivity_background_f32, rm_steam_region_of_f32);
    }

    #[rustfmt::skip]
    #[test]
    fn codes() {
        let oor = |n| Error::OutOfRange { name: n, reason: "r" };
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["p", "t"]), 3);
        assert_eq!(error_code(&oor("q"), &["p", "t"]), 2);
        assert_eq!(error_code(&oor("t"), &["p", "t"]), 2 + 512);
    }

    #[test]
    fn kinds() {
        let names = [
            "ok",
            "invalid_input",
            "out_of_range",
            "no_value",
            "null_pointer",
            "panic",
            "unknown_error",
        ];
        for (k, n) in names.iter().enumerate() {
            let c = i32::try_from(k).unwrap();
            assert_eq!(rm_steam_error_kind(c), c);
            assert_eq!(cs(rm_steam_error_kind_name(c)), *n);
        }
        assert_eq!(cs(rm_steam_error_kind_name(2 + 512)), "out_of_range");
        assert_eq!(cs(rm_steam_error_kind_name(99)), "unknown");
        assert_eq!(cs(rm_steam_version()), ricemath_steam::VERSION);
    }

    #[rustfmt::skip]
    #[test]
    fn layout() {
        type D = RmSteamState<f64>;
        type F = RmSteamState<f32>;
        assert_eq!((size_of::<D>(), align_of::<D>()), (80, 8));
        assert_eq!((offset_of!(D, p), offset_of!(D, t), offset_of!(D, rho)), (0, 8, 16));
        assert_eq!((offset_of!(D, v), offset_of!(D, u), offset_of!(D, h)), (24, 32, 40));
        assert_eq!((offset_of!(D, s), offset_of!(D, cp), offset_of!(D, cv)), (48, 56, 64));
        assert_eq!(offset_of!(D, w), 72);
        assert_eq!((size_of::<F>(), align_of::<F>()), (40, 4));
        assert_eq!(offset_of!(F, w), 36);
    }
}
