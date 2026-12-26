//! Export of `whole_task::steam_state`: all properties of water or steam with the phase, one record.

use ricemath_steam::Float;
use ricemath_steam::whole_task::{self, Phase};

use super::{
    Fault, RM_STEAM_NULL_POINTER, RM_STEAM_PANIC, RM_STEAM_PHASE_LIQUID,
    RM_STEAM_PHASE_SUPERCRITICAL, RM_STEAM_PHASE_VAPOR, RM_STEAM_UNKNOWN_ERROR, RmSteamErrorDetail,
    RmSteamState, fault_of, finish, region_code, state_of,
};

/// All properties of a point in one record (plain C struct).
///
/// An optional field is the value (NaN when absent) and a flag `has_<field>` (1 or 0).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSteamWholeState<T> {
    /// Phase code: 1 liquid, 2 steam, 3 supercritical.
    pub phase: i32,
    /// IF97 region code: 1, 2, 3 or 5.
    pub region: i32,
    /// The thermodynamic state.
    pub state: RmSteamState<T>,
    /// Saturation temperature at `p`, K.
    pub saturation_temperature: T,
    /// 1 when `saturation_temperature` has a value.
    pub has_saturation_temperature: i32,
    /// Saturation pressure at `t`, `MPa`.
    pub saturation_pressure: T,
    /// 1 when `saturation_pressure` has a value.
    pub has_saturation_pressure: i32,
    /// `t` minus the saturation temperature, K.
    pub difference_to_saturation: T,
    /// 1 when `difference_to_saturation` has a value.
    pub has_difference_to_saturation: i32,
    /// Dynamic viscosity, Pa s.
    pub viscosity: T,
    /// Thermal conductivity, W/(m K).
    pub thermal_conductivity: T,
    /// 1 when `thermal_conductivity` has a value.
    pub has_thermal_conductivity: i32,
}

fn phase_code(p: Phase) -> i32 {
    match p {
        Phase::Liquid => RM_STEAM_PHASE_LIQUID,
        Phase::Vapor => RM_STEAM_PHASE_VAPOR,
        Phase::Supercritical => RM_STEAM_PHASE_SUPERCRITICAL,
        _ => RM_STEAM_UNKNOWN_ERROR,
    }
}

fn optional<T: Float>(v: Option<T>) -> (T, i32) {
    v.map_or((T::from_f64(f64::NAN), 0), |x| (x, 1))
}

fn record_of<T: Float>(s: &whole_task::SteamState<T>) -> RmSteamWholeState<T> {
    let (saturation_temperature, has_saturation_temperature) = optional(s.saturation_temperature);
    let (saturation_pressure, has_saturation_pressure) = optional(s.saturation_pressure);
    let (difference_to_saturation, has_difference_to_saturation) =
        optional(s.difference_to_saturation);
    let (thermal_conductivity, has_thermal_conductivity) = optional(s.thermal_conductivity);
    RmSteamWholeState {
        phase: phase_code(s.phase),
        region: region_code(s.region),
        state: state_of(&s.state),
        saturation_temperature,
        has_saturation_temperature,
        saturation_pressure,
        has_saturation_pressure,
        difference_to_saturation,
        has_difference_to_saturation,
        viscosity: s.viscosity,
        thermal_conductivity,
        has_thermal_conductivity,
    }
}

/// # Safety
/// `out` and `detail` follow the contract of the header.
unsafe fn steam_state_generic<T: Float>(
    p: T,
    t: T,
    out: *mut RmSteamWholeState<T>,
    detail: *mut RmSteamErrorDetail,
) -> i32 {
    let inputs = ["p", "t"];
    let result = if out.is_null() {
        Err(Fault {
            code: RM_STEAM_NULL_POINTER + 256 * 3,
            field: "out",
            reason: "the pointer is null",
        })
    } else {
        #[cfg(feature = "std")]
        let caught = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
            whole_task::steam_state(p, t)
        }));
        #[cfg(not(feature = "std"))]
        let caught: Result<_, ()> = Ok(whole_task::steam_state(p, t));
        match caught {
            Err(_) => Err(Fault {
                code: RM_STEAM_PANIC,
                field: "",
                reason: "the library had an internal error",
            }),
            Ok(Err(e)) => Err(fault_of(&e, &inputs)),
            Ok(Ok(s)) => {
                // SAFETY: not null; the caller guarantees a valid, aligned output.
                unsafe { out.write(record_of(&s)) };
                Ok(())
            }
        }
    };
    // SAFETY: the caller upholds the contract of `detail`.
    unsafe { finish(result, detail) }
}

/// All properties of water or steam at `p` (`MPa`) and `t` (K), with the phase, in one record.
///
/// # Safety
/// `out` is null or valid for one write; `detail` is null or valid for one struct write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_steam_state(
    p: f64,
    t: f64,
    out: *mut RmSteamWholeState<f64>,
    detail: *mut RmSteamErrorDetail,
) -> i32 {
    // SAFETY: the caller upholds the contract.
    unsafe { steam_state_generic(p, t, out, detail) }
}

/// Single-precision form of `rm_steam_steam_state`.
///
/// # Safety
/// `out` is null or valid for one write; `detail` is null or valid for one struct write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_steam_state_f32(
    p: f32,
    t: f32,
    out: *mut RmSteamWholeState<f32>,
    detail: *mut RmSteamErrorDetail,
) -> i32 {
    // SAFETY: the caller upholds the contract.
    unsafe { steam_state_generic(p, t, out, detail) }
}
