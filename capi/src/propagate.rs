//! The `_propagate` exports of the optional uncertainty interface (header
//! `ricemath_steam_uncertain.h`).
//!
//! Each export takes the plain inputs as arrays: `value` and `std_dev` (n doubles each), an
//! optional row-major `corr` (n * n doubles, null for the identity) and writes `m` outputs to
//! `out_value`, `out_std_dev`, `out_note` and, when not null, the row-major output-by-input
//! gradient to `out_grad` (m * n doubles). Outputs are written only on status 0.

use ricemath_steam::Float;
use ricemath_steam::select::PropField;
use ricemath_steam::uncertain::{Propagated, UncertainError};
use ricemath_steam::{
    b23, conductivity, conductivity_critical, dielectric, refractive, region1, region2,
    region2_metastable, region3, region4, region5, select, surface, viscosity,
};

use crate::{
    Fault, RM_STEAM_INVALID_INPUT, RM_STEAM_INVALID_STD_DEV, RM_STEAM_NO_VALUE,
    RM_STEAM_NOTE_NEAR_LIMIT, RM_STEAM_NOTE_UNAVAILABLE, RM_STEAM_NULL_POINTER, RmSteamErrorDetail,
    fault_of, finish,
};

pub(crate) type Res<T, const N: usize, const M: usize> =
    Result<[PropField<T, N>; M], UncertainError>;

/// One scalar result as a list of one field.
fn one<T: Float, const N: usize>(r: Result<Propagated<T, N>, UncertainError>) -> Res<T, N, 1> {
    r.map(|p| [Ok(p)])
}

/// Several always-available results as a list of fields.
fn many<T: Float, const N: usize, const M: usize>(
    r: Result<[Propagated<T, N>; M], UncertainError>,
) -> Res<T, N, M> {
    r.map(|a| a.map(Ok))
}

pub(crate) fn null_fault(name: &'static str, position: i32) -> Fault {
    Fault {
        code: RM_STEAM_NULL_POINTER + 256 * (position + 1),
        field: name,
        reason: "the pointer is null",
    }
}

fn note_of(kind: i32, names: &[&str], input: &str) -> i32 {
    match names.iter().position(|n| *n == input) {
        Some(k) => kind + 256 * (i32::try_from(k).unwrap_or(0) + 1),
        None => kind,
    }
}

/// The pointers of one call.
pub(crate) struct Args {
    pub(crate) value: *const f64,
    pub(crate) std_dev: *const f64,
    pub(crate) corr: *const f64,
    pub(crate) out_value: *mut f64,
    pub(crate) out_std_dev: *mut f64,
    pub(crate) out_note: *mut i32,
    pub(crate) out_grad: *mut f64,
}

/// Runs one propagation; every output buffer stays unchanged unless the status is 0.
///
/// # Safety
/// Each non-null pointer is aligned and valid: `value`, `std_dev` for `N` reads, `corr` for
/// `N * N` reads, `out_value`, `out_std_dev`, `out_note` for `M` writes, `out_grad` for
/// `M * N` writes, `detail` for one write.
unsafe fn propagate<T: Float, const N: usize, const M: usize>(
    names: &[&'static str; N],
    a: &Args,
    detail: *mut RmSteamErrorDetail,
    call: impl FnOnce(&[T; N], &[T; N], Option<&[[f64; N]; N]>) -> Res<T, N, M>,
) -> i32 {
    // SAFETY: the caller upholds the pointer contract above.
    let result = unsafe { run::<T, N, M>(names, a, call) };
    // SAFETY: `detail` is null or valid for one write.
    unsafe { finish(result, detail) }
}

/// The inputs of one call, copied to arrays.
struct Inputs<const N: usize> {
    v: [f64; N],
    s: [f64; N],
    r: [[f64; N]; N],
}

/// Copies the inputs; the correlation stays the identity when `corr` is null.
///
/// # Safety
/// As `propagate`.
unsafe fn read_inputs<const N: usize>(a: &Args) -> Inputs<N> {
    let mut x = Inputs {
        v: [0.0; N],
        s: [0.0; N],
        r: [[0.0; N]; N],
    };
    // SAFETY: the caller guarantees `N` readable doubles at `value`.
    let value = unsafe { core::slice::from_raw_parts(a.value, N) };
    // SAFETY: the caller guarantees `N` readable doubles at `std_dev`.
    let std_dev = unsafe { core::slice::from_raw_parts(a.std_dev, N) };
    x.v.iter_mut().zip(value).for_each(|(d, c)| *d = *c);
    x.s.iter_mut().zip(std_dev).for_each(|(d, c)| *d = *c);
    if !a.corr.is_null() {
        // SAFETY: the caller guarantees `N * N` readable doubles at `corr`.
        let corr = unsafe { core::slice::from_raw_parts(a.corr, N * N) };
        for (row, src) in x.r.iter_mut().zip(corr.chunks(N)) {
            row.iter_mut().zip(src).for_each(|(d, c)| *d = *c);
        }
    }
    x
}

/// Writes the results.
///
/// # Safety
/// As `propagate`.
unsafe fn write_outputs<T: Float, const N: usize, const M: usize>(
    a: &Args,
    names: &[&str; N],
    fields: &[PropField<T, N>; M],
) {
    // SAFETY: the caller guarantees `M` writable doubles at `out_value`.
    let out_value = unsafe { core::slice::from_raw_parts_mut(a.out_value, M) };
    // SAFETY: the caller guarantees `M` writable doubles at `out_std_dev`.
    let out_std = unsafe { core::slice::from_raw_parts_mut(a.out_std_dev, M) };
    // SAFETY: the caller guarantees `M` writable integers at `out_note`.
    let out_note = unsafe { core::slice::from_raw_parts_mut(a.out_note, M) };
    let mut grad = if a.out_grad.is_null() {
        None
    } else {
        // SAFETY: the caller guarantees `M * N` writable doubles at `out_grad`.
        Some(unsafe { core::slice::from_raw_parts_mut(a.out_grad, M * N) })
    };
    for (k, f) in fields.iter().enumerate() {
        let (x, u, note, g) = match f {
            Ok(p) => {
                let note = p
                    .output
                    .warning
                    .map_or(0, |w| note_of(RM_STEAM_NOTE_NEAR_LIMIT, names, w.input));
                (
                    p.output.value.to_f64(),
                    p.output.std_dev.to_f64(),
                    note,
                    p.gradient.map(Float::to_f64),
                )
            }
            Err(_) => (f64::NAN, f64::NAN, RM_STEAM_NOTE_UNAVAILABLE, [f64::NAN; N]),
        };
        if let Some(d) = out_value.get_mut(k) {
            *d = x;
        }
        if let Some(d) = out_std.get_mut(k) {
            *d = u;
        }
        if let Some(d) = out_note.get_mut(k) {
            *d = note;
        }
        if let Some(row) = grad.as_mut().and_then(|g| g.chunks_mut(N).nth(k)) {
            row.iter_mut().zip(g).for_each(|(d, c)| *d = c);
        }
    }
}

fn convert_error<const N: usize>(e: UncertainError, names: &[&'static str; N]) -> Fault {
    match e {
        UncertainError::Plain(e) => fault_of(&e, names),
        UncertainError::BadStdDev { input } => Fault {
            code: note_of(RM_STEAM_INVALID_STD_DEV, names, input),
            field: input,
            reason: "std_dev is negative, infinite or NaN",
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_STEAM_INVALID_INPUT + 256 * 3,
            field: "corr",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_STEAM_NO_VALUE,
            field: "",
            reason: u.reason,
        },
        _ => Fault {
            code: crate::RM_STEAM_UNKNOWN_ERROR,
            field: "",
            reason: "the error is not known to this version",
        },
    }
}

fn check_pointers(a: &Args) -> Result<(), Fault> {
    let list = [
        (a.value.is_null(), "value", 0),
        (a.std_dev.is_null(), "std_dev", 1),
        (a.out_value.is_null(), "out_value", 3),
        (a.out_std_dev.is_null(), "out_std_dev", 4),
        (a.out_note.is_null(), "out_note", 5),
    ];
    match list.iter().find(|x| x.0) {
        Some(x) => Err(null_fault(x.1, x.2)),
        None => Ok(()),
    }
}

/// # Safety
/// As `propagate`.
pub(crate) unsafe fn run<T: Float, const N: usize, const M: usize>(
    names: &[&'static str; N],
    a: &Args,
    call: impl FnOnce(&[T; N], &[T; N], Option<&[[f64; N]; N]>) -> Res<T, N, M>,
) -> Result<(), Fault> {
    check_pointers(a)?;
    // SAFETY: the pointers are not null and the caller guarantees their extents.
    let x = unsafe { read_inputs::<N>(a) };
    for (i, (u, name)) in x.s.iter().zip(names).enumerate() {
        if !(u.is_finite() && *u >= 0.0) {
            return Err(Fault {
                code: RM_STEAM_INVALID_STD_DEV + 256 * (i32::try_from(i).unwrap_or(0) + 1),
                field: name,
                reason: "std_dev is negative, infinite or NaN",
            });
        }
    }
    let tv = x.v.map(T::from_f64);
    let ts = x.s.map(T::from_f64);
    let corr_arg = if a.corr.is_null() { None } else { Some(&x.r) };
    #[cfg(feature = "std")]
    let Ok(result) =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| call(&tv, &ts, corr_arg)))
    else {
        return Err(Fault {
            code: crate::RM_STEAM_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = call(&tv, &ts, corr_arg);
    let fields = result.map_err(|e| convert_error(e, names))?;
    // SAFETY: the pointers are not null and the caller guarantees their extents.
    unsafe { write_outputs(a, names, &fields) };
    Ok(())
}

macro_rules! export_one {
    ($doc:literal, $n:ident, $T:ty, $names:tt, $N:literal, $M:literal, $call:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `value` and `std_dev` are valid for reading the inputs, `corr` is null or valid for
        /// reading n * n doubles (row-major), `out_value`, `out_std_dev` and `out_note` are valid
        /// for writing one element per output, `out_grad` is null or valid for writing
        /// outputs * n doubles (row-major, output by input), `detail` is null or valid for one
        /// struct write. All pointers are aligned and no output overlaps another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n(
            value: *const f64,
            std_dev: *const f64,
            corr: *const f64,
            out_value: *mut f64,
            out_std_dev: *mut f64,
            out_note: *mut i32,
            out_grad: *mut f64,
            detail: *mut RmSteamErrorDetail,
        ) -> i32 {
            let a = Args {
                value,
                std_dev,
                corr,
                out_value,
                out_std_dev,
                out_note,
                out_grad,
            };
            // SAFETY: the caller upholds the contract above.
            unsafe { propagate::<$T, $N, $M>(&$names, &a, detail, $call) }
        }
    };
}

macro_rules! export_both {
    ($doc:literal, $n64:ident, $n32:ident, $names:tt, $N:literal, $M:literal, $call:expr) => {
        export_one!($doc, $n64, f64, $names, $N, $M, $call);
        export_one!($doc, $n32, f32, $names, $N, $M, $call);
    };
}

macro_rules! st {
    ($d:literal, $a:ident, $b:ident, $names:tt, $f:path) => {
        export_both!($d, $a, $b, $names, 2, 10, |v, s, c| $f(v, s, c));
    };
}
macro_rules! sc {
    ($d:literal, $a:ident, $b:ident, $names:tt, $N:literal, $f:path) => {
        export_both!($d, $a, $b, $names, $N, 1, |v, s, c| one($f(v, s, c)));
    };
}
macro_rules! s1 {
    ($d:literal, $a:ident, $b:ident, $f:path) => {
        export_both!($d, $a, $b, ["t"], 1, 10, |v, s, _c| $f(v, s));
    };
}

st!(
    "Propagates `rm_steam_region1`.",
    rm_steam_region1_propagate,
    rm_steam_region1_propagate_f32,
    ["p", "t"],
    region1::region1_propagate
);
st!(
    "Propagates `rm_steam_region2`.",
    rm_steam_region2_propagate,
    rm_steam_region2_propagate_f32,
    ["p", "t"],
    region2::region2_propagate
);
st!(
    "Propagates `rm_steam_region3`.",
    rm_steam_region3_propagate,
    rm_steam_region3_propagate_f32,
    ["rho", "t"],
    region3::region3_propagate
);
st!(
    "Propagates `rm_steam_region5`.",
    rm_steam_region5_propagate,
    rm_steam_region5_propagate_f32,
    ["p", "t"],
    region5::region5_propagate
);
st!(
    "Propagates `rm_steam_state_pt`.",
    rm_steam_state_pt_propagate,
    rm_steam_state_pt_propagate_f32,
    ["p", "t"],
    select::state_pt_propagate
);
st!(
    "Propagates `rm_steam_region2_metastable`.",
    rm_steam_region2_metastable_propagate,
    rm_steam_region2_metastable_propagate_f32,
    ["p", "t"],
    region2_metastable::region2_metastable_propagate
);
st!(
    "Propagates `rm_steam_region3_pt`.",
    rm_steam_region3_pt_propagate,
    rm_steam_region3_pt_propagate_f32,
    ["p", "t"],
    region3::region3_pt_propagate
);
st!(
    "Propagates `rm_steam_region5_ph`.",
    rm_steam_region5_ph_propagate,
    rm_steam_region5_ph_propagate_f32,
    ["p", "h"],
    region5::region5_ph_propagate
);
st!(
    "Propagates `rm_steam_region5_ps`.",
    rm_steam_region5_ps_propagate,
    rm_steam_region5_ps_propagate_f32,
    ["p", "s"],
    region5::region5_ps_propagate
);
st!(
    "Propagates `rm_steam_state_ph`.",
    rm_steam_state_ph_propagate,
    rm_steam_state_ph_propagate_f32,
    ["p", "h"],
    select::state_ph_propagate
);
st!(
    "Propagates `rm_steam_state_ps`.",
    rm_steam_state_ps_propagate,
    rm_steam_state_ps_propagate_f32,
    ["p", "s"],
    select::state_ps_propagate
);

s1!(
    "Propagates `rm_steam_saturated_liquid`.",
    rm_steam_saturated_liquid_propagate,
    rm_steam_saturated_liquid_propagate_f32,
    select::saturated_liquid_propagate
);
s1!(
    "Propagates `rm_steam_saturated_vapor`.",
    rm_steam_saturated_vapor_propagate,
    rm_steam_saturated_vapor_propagate_f32,
    select::saturated_vapor_propagate
);
s1!(
    "Propagates `rm_steam_saturated_liquid_region3`.",
    rm_steam_saturated_liquid_region3_propagate,
    rm_steam_saturated_liquid_region3_propagate_f32,
    region3::saturated_liquid_region3_propagate
);
s1!(
    "Propagates `rm_steam_saturated_vapor_region3`.",
    rm_steam_saturated_vapor_region3_propagate,
    rm_steam_saturated_vapor_region3_propagate_f32,
    region3::saturated_vapor_region3_propagate
);

export_both!(
    "Propagates `rm_steam_thermal_coefficients_pt`.",
    rm_steam_thermal_coefficients_pt_propagate,
    rm_steam_thermal_coefficients_pt_propagate_f32,
    ["p", "t"],
    2,
    3,
    select::thermal_coefficients_pt_propagate
);
export_both!(
    "Propagates `rm_steam_region5_thermal_coefficients`.",
    rm_steam_region5_thermal_coefficients_propagate,
    rm_steam_region5_thermal_coefficients_propagate_f32,
    ["p", "t"],
    2,
    3,
    |v, s, c| many(region5::region5_thermal_coefficients_propagate(v, s, c))
);
export_both!(
    "Propagates `rm_steam_wet_properties_px`.",
    rm_steam_wet_properties_px_propagate,
    rm_steam_wet_properties_px_propagate_f32,
    ["p", "x"],
    2,
    4,
    select::wet_properties_px_propagate
);

sc!(
    "Propagates `rm_steam_saturation_pressure`.",
    rm_steam_saturation_pressure_propagate,
    rm_steam_saturation_pressure_propagate_f32,
    ["t"],
    1,
    region4::saturation_pressure_propagate
);
sc!(
    "Propagates `rm_steam_saturation_temperature`.",
    rm_steam_saturation_temperature_propagate,
    rm_steam_saturation_temperature_propagate_f32,
    ["p"],
    1,
    region4::saturation_temperature_propagate
);
sc!(
    "Propagates `rm_steam_saturation_pressure_slope`.",
    rm_steam_saturation_pressure_slope_propagate,
    rm_steam_saturation_pressure_slope_propagate_f32,
    ["t"],
    1,
    region4::saturation_pressure_slope_propagate
);
sc!(
    "Propagates `rm_steam_saturation_temperature_slope`.",
    rm_steam_saturation_temperature_slope_propagate,
    rm_steam_saturation_temperature_slope_propagate_f32,
    ["p"],
    1,
    region4::saturation_temperature_slope_propagate
);
sc!(
    "Propagates `rm_steam_vaporization_enthalpy`.",
    rm_steam_vaporization_enthalpy_propagate,
    rm_steam_vaporization_enthalpy_propagate_f32,
    ["t"],
    1,
    region4::vaporization_enthalpy_propagate
);
sc!(
    "Propagates `rm_steam_b23_pressure`.",
    rm_steam_b23_pressure_propagate,
    rm_steam_b23_pressure_propagate_f32,
    ["t"],
    1,
    b23::b23_pressure_propagate
);
sc!(
    "Propagates `rm_steam_b23_temperature`.",
    rm_steam_b23_temperature_propagate,
    rm_steam_b23_temperature_propagate_f32,
    ["p"],
    1,
    b23::b23_temperature_propagate
);
sc!(
    "Propagates `rm_steam_surface_tension`.",
    rm_steam_surface_tension_propagate,
    rm_steam_surface_tension_propagate_f32,
    ["t"],
    1,
    surface::surface_tension_propagate
);
sc!(
    "Propagates `rm_steam_viscosity`.",
    rm_steam_viscosity_propagate,
    rm_steam_viscosity_propagate_f32,
    ["rho", "t"],
    2,
    viscosity::viscosity_propagate
);
sc!(
    "Propagates `rm_steam_thermal_conductivity_background`.",
    rm_steam_thermal_conductivity_background_propagate,
    rm_steam_thermal_conductivity_background_propagate_f32,
    ["rho", "t"],
    2,
    conductivity::thermal_conductivity_background_propagate
);
sc!(
    "Propagates `rm_steam_thermal_conductivity`.",
    rm_steam_thermal_conductivity_propagate,
    rm_steam_thermal_conductivity_propagate_f32,
    ["p", "t"],
    2,
    conductivity_critical::thermal_conductivity_propagate
);
sc!(
    "Propagates `rm_steam_thermal_conductivity_rho_t`.",
    rm_steam_thermal_conductivity_rho_t_propagate,
    rm_steam_thermal_conductivity_rho_t_propagate_f32,
    ["rho", "t"],
    2,
    conductivity_critical::thermal_conductivity_rho_t_propagate
);
sc!(
    "Propagates `rm_steam_dielectric_constant`.",
    rm_steam_dielectric_constant_propagate,
    rm_steam_dielectric_constant_propagate_f32,
    ["t", "rho"],
    2,
    dielectric::dielectric_constant_propagate
);
sc!(
    "Propagates `rm_steam_refractive_index`.",
    rm_steam_refractive_index_propagate,
    rm_steam_refractive_index_propagate_f32,
    ["t", "rho", "wavelength"],
    3,
    refractive::refractive_index_propagate
);
sc!(
    "Propagates `rm_steam_quality_ph`.",
    rm_steam_quality_ph_propagate,
    rm_steam_quality_ph_propagate_f32,
    ["p", "h"],
    2,
    select::quality_ph_propagate
);
sc!(
    "Propagates `rm_steam_quality_ps`.",
    rm_steam_quality_ps_propagate,
    rm_steam_quality_ps_propagate_f32,
    ["p", "s"],
    2,
    select::quality_ps_propagate
);
