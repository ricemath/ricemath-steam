//! The measured exports `rm_steam_<name>_u` and `rm_steam_<name>_f32_u` of the optional
//! uncertainty interface (header `ricemath_steam_uncertain.h`).
//!
//! Each export keeps the plain argument order. Every real input is an `rm_measured` (value and
//! standard deviation); the result is an `rm_measured_out` (value, standard deviation, note), or
//! one per field for a state or an array. The detail pointer stays last. The result is written
//! only on status 0. A field that is not available gets note kind 2 with NaN value and NaN
//! standard deviation. The inputs are independent (identity correlation).

use ricemath_steam::Float;
use ricemath_steam::{
    b23, conductivity, conductivity_critical, dielectric, refractive, region1, region2,
    region2_metastable, region3, region4, region5, select, surface, viscosity,
};

use crate::propagate::{Args, Res, null_fault, run};
use crate::{
    Fault, RM_STEAM_NOTE_UNAVAILABLE, RmMeasured, RmMeasuredF32, RmMeasuredOut, RmMeasuredOutF32,
    RmSteamErrorDetail, finish,
};

/// A measured input of either precision.
pub(crate) trait MeasuredIn: Copy {
    /// Value and standard deviation as doubles.
    fn parts(self) -> (f64, f64);
}

impl MeasuredIn for RmMeasured {
    fn parts(self) -> (f64, f64) {
        (self.value, self.std_dev)
    }
}

impl MeasuredIn for RmMeasuredF32 {
    fn parts(self) -> (f64, f64) {
        (f64::from(self.value), f64::from(self.std_dev))
    }
}

/// A measured output of either precision.
pub(crate) trait MeasuredOut: Copy {
    /// Builds one output from a value, a standard deviation and a note.
    fn make(value: f64, std_dev: f64, note: i32) -> Self;
}

impl MeasuredOut for RmMeasuredOut {
    fn make(value: f64, std_dev: f64, note: i32) -> Self {
        Self {
            value,
            std_dev,
            note,
        }
    }
}

impl MeasuredOut for RmMeasuredOutF32 {
    fn make(value: f64, std_dev: f64, note: i32) -> Self {
        Self {
            value: <f32 as Float>::from_f64(value),
            std_dev: <f32 as Float>::from_f64(std_dev),
            note,
        }
    }
}

/// The ten fields of a state, each measured (double precision).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmSteamStateMeasured {
    /// Pressure.
    pub p: RmMeasuredOut,
    /// Temperature.
    pub t: RmMeasuredOut,
    /// Density.
    pub rho: RmMeasuredOut,
    /// Specific volume.
    pub v: RmMeasuredOut,
    /// Specific internal energy.
    pub u: RmMeasuredOut,
    /// Specific enthalpy.
    pub h: RmMeasuredOut,
    /// Specific entropy.
    pub s: RmMeasuredOut,
    /// Isobaric heat capacity.
    pub cp: RmMeasuredOut,
    /// Isochoric heat capacity.
    pub cv: RmMeasuredOut,
    /// Speed of sound.
    pub w: RmMeasuredOut,
}

/// The ten fields of a state, each measured (single precision).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmSteamStateMeasuredF32 {
    /// Pressure.
    pub p: RmMeasuredOutF32,
    /// Temperature.
    pub t: RmMeasuredOutF32,
    /// Density.
    pub rho: RmMeasuredOutF32,
    /// Specific volume.
    pub v: RmMeasuredOutF32,
    /// Specific internal energy.
    pub u: RmMeasuredOutF32,
    /// Specific enthalpy.
    pub h: RmMeasuredOutF32,
    /// Specific entropy.
    pub s: RmMeasuredOutF32,
    /// Isobaric heat capacity.
    pub cp: RmMeasuredOutF32,
    /// Isochoric heat capacity.
    pub cv: RmMeasuredOutF32,
    /// Speed of sound.
    pub w: RmMeasuredOutF32,
}

/// Runs one measured call. `out` is written only on status 0.
///
/// # Safety
/// `out` is null or valid for one write of `M` outputs; `detail` is null or valid for one write.
unsafe fn measured<T: Float, I: MeasuredIn, O: MeasuredOut, const N: usize, const M: usize>(
    names: &[&'static str; N],
    inputs: [I; N],
    out: *mut [O; M],
    detail: *mut RmSteamErrorDetail,
    call: impl FnOnce(&[T; N], &[T; N], Option<&[[f64; N]; N]>) -> Res<T, N, M>,
) -> i32 {
    let result = if out.is_null() {
        Err(null_fault("out", i32::try_from(N).unwrap_or(0)))
    } else {
        let pairs = inputs.map(MeasuredIn::parts);
        let value = pairs.map(|x| x.0);
        let std_dev = pairs.map(|x| x.1);
        let mut out_value = [0.0_f64; M];
        let mut out_std_dev = [0.0_f64; M];
        let mut out_note = [0_i32; M];
        let a = Args {
            value: value.as_ptr(),
            std_dev: std_dev.as_ptr(),
            corr: core::ptr::null(),
            out_value: out_value.as_mut_ptr(),
            out_std_dev: out_std_dev.as_mut_ptr(),
            out_note: out_note.as_mut_ptr(),
            out_grad: core::ptr::null_mut(),
        };
        // SAFETY: every pointer of `a` refers to a local array of the extent `run` needs.
        let r: Result<(), Fault> = unsafe { run::<T, N, M>(names, &a, call) };
        r.map(|()| {
            let fields: [O; M] = core::array::from_fn(|k| {
                let note = out_note
                    .get(k)
                    .copied()
                    .unwrap_or(RM_STEAM_NOTE_UNAVAILABLE);
                O::make(
                    out_value.get(k).copied().unwrap_or(f64::NAN),
                    out_std_dev.get(k).copied().unwrap_or(f64::NAN),
                    note,
                )
            });
            // SAFETY: `out` is not null and the caller guarantees one writable element array.
            unsafe { out.write(fields) };
        })
    };
    // SAFETY: `detail` is null or valid for one write.
    unsafe { finish(result, detail) }
}

macro_rules! export_one {
    ($doc:literal, $n:ident, $T:ty, $In:ty, $Out:ty, $Ptr:ty, $names:tt, ($($a:ident),+),
     $N:literal, $M:literal, $call:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or valid for one aligned write of the result; `detail` is null or
        /// valid for one struct write. The result does not overlap the detail.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n($($a: $In,)+ out: *mut $Ptr, detail: *mut RmSteamErrorDetail) -> i32 {
            // SAFETY: the caller upholds the contract above.
            unsafe {
                measured::<$T, $In, $Out, $N, $M>(&$names, [$($a),+], out.cast(), detail, $call)
            }
        }
    };
}

macro_rules! export_both {
    ($doc:literal, $n64:ident, $n32:ident, $names:tt, $args:tt, $N:literal, $M:literal,
     $P64:ty, $P32:ty, $call:expr) => {
        export_one!(
            $doc,
            $n64,
            f64,
            RmMeasured,
            RmMeasuredOut,
            $P64,
            $names,
            $args,
            $N,
            $M,
            $call
        );
        export_one!(
            $doc,
            $n32,
            f32,
            RmMeasuredF32,
            RmMeasuredOutF32,
            $P32,
            $names,
            $args,
            $N,
            $M,
            $call
        );
    };
}

macro_rules! st {
    ($d:literal, $a:ident, $b:ident, $names:tt, $args:tt, $f:path) => {
        export_both!(
            $d,
            $a,
            $b,
            $names,
            $args,
            2,
            10,
            RmSteamStateMeasured,
            RmSteamStateMeasuredF32,
            |v, s, c| $f(v, s, c)
        );
    };
}
macro_rules! sc {
    ($d:literal, $a:ident, $b:ident, $names:tt, $args:tt, $N:literal, $f:path) => {
        export_both!(
            $d,
            $a,
            $b,
            $names,
            $args,
            $N,
            1,
            RmMeasuredOut,
            RmMeasuredOutF32,
            |v, s, c| one($f(v, s, c))
        );
    };
}
macro_rules! s1 {
    ($d:literal, $a:ident, $b:ident, $f:path) => {
        export_both!(
            $d,
            $a,
            $b,
            ["t"],
            (t),
            1,
            10,
            RmSteamStateMeasured,
            RmSteamStateMeasuredF32,
            |v, s, _c| $f(v, s)
        );
    };
}

/// One scalar result as a list of one field.
fn one<T: Float, const N: usize>(
    r: Result<
        ricemath_steam::uncertain::Propagated<T, N>,
        ricemath_steam::uncertain::UncertainError,
    >,
) -> Res<T, N, 1> {
    r.map(|p| [Ok(p)])
}

/// Several always-available results as a list of fields.
fn many<T: Float, const N: usize, const M: usize>(
    r: Result<
        [ricemath_steam::uncertain::Propagated<T, N>; M],
        ricemath_steam::uncertain::UncertainError,
    >,
) -> Res<T, N, M> {
    r.map(|a| a.map(Ok))
}

st!(
    "Measured `rm_steam_region1`.",
    rm_steam_region1_u,
    rm_steam_region1_f32_u,
    ["p", "t"],
    (p, t),
    region1::region1_propagate
);
st!(
    "Measured `rm_steam_region2`.",
    rm_steam_region2_u,
    rm_steam_region2_f32_u,
    ["p", "t"],
    (p, t),
    region2::region2_propagate
);
st!(
    "Measured `rm_steam_region3`.",
    rm_steam_region3_u,
    rm_steam_region3_f32_u,
    ["rho", "t"],
    (rho, t),
    region3::region3_propagate
);
st!(
    "Measured `rm_steam_region5`.",
    rm_steam_region5_u,
    rm_steam_region5_f32_u,
    ["p", "t"],
    (p, t),
    region5::region5_propagate
);
st!(
    "Measured `rm_steam_state_pt`.",
    rm_steam_state_pt_u,
    rm_steam_state_pt_f32_u,
    ["p", "t"],
    (p, t),
    select::state_pt_propagate
);
st!(
    "Measured `rm_steam_region2_metastable`.",
    rm_steam_region2_metastable_u,
    rm_steam_region2_metastable_f32_u,
    ["p", "t"],
    (p, t),
    region2_metastable::region2_metastable_propagate
);
st!(
    "Measured `rm_steam_region3_pt`.",
    rm_steam_region3_pt_u,
    rm_steam_region3_pt_f32_u,
    ["p", "t"],
    (p, t),
    region3::region3_pt_propagate
);
st!(
    "Measured `rm_steam_region5_ph`.",
    rm_steam_region5_ph_u,
    rm_steam_region5_ph_f32_u,
    ["p", "h"],
    (p, h),
    region5::region5_ph_propagate
);
st!(
    "Measured `rm_steam_region5_ps`.",
    rm_steam_region5_ps_u,
    rm_steam_region5_ps_f32_u,
    ["p", "s"],
    (p, s),
    region5::region5_ps_propagate
);
st!(
    "Measured `rm_steam_state_ph`.",
    rm_steam_state_ph_u,
    rm_steam_state_ph_f32_u,
    ["p", "h"],
    (p, h),
    select::state_ph_propagate
);
st!(
    "Measured `rm_steam_state_ps`.",
    rm_steam_state_ps_u,
    rm_steam_state_ps_f32_u,
    ["p", "s"],
    (p, s),
    select::state_ps_propagate
);

s1!(
    "Measured `rm_steam_saturated_liquid`.",
    rm_steam_saturated_liquid_u,
    rm_steam_saturated_liquid_f32_u,
    select::saturated_liquid_propagate
);
s1!(
    "Measured `rm_steam_saturated_vapor`.",
    rm_steam_saturated_vapor_u,
    rm_steam_saturated_vapor_f32_u,
    select::saturated_vapor_propagate
);
s1!(
    "Measured `rm_steam_saturated_liquid_region3`.",
    rm_steam_saturated_liquid_region3_u,
    rm_steam_saturated_liquid_region3_f32_u,
    region3::saturated_liquid_region3_propagate
);
s1!(
    "Measured `rm_steam_saturated_vapor_region3`.",
    rm_steam_saturated_vapor_region3_u,
    rm_steam_saturated_vapor_region3_f32_u,
    region3::saturated_vapor_region3_propagate
);

export_both!(
    "Measured `rm_steam_thermal_coefficients_pt`.",
    rm_steam_thermal_coefficients_pt_u,
    rm_steam_thermal_coefficients_pt_f32_u,
    ["p", "t"],
    (p, t),
    2,
    3,
    [RmMeasuredOut; 3],
    [RmMeasuredOutF32; 3],
    select::thermal_coefficients_pt_propagate
);
export_both!(
    "Measured `rm_steam_region5_thermal_coefficients`.",
    rm_steam_region5_thermal_coefficients_u,
    rm_steam_region5_thermal_coefficients_f32_u,
    ["p", "t"],
    (p, t),
    2,
    3,
    [RmMeasuredOut; 3],
    [RmMeasuredOutF32; 3],
    |v, s, c| many(region5::region5_thermal_coefficients_propagate(v, s, c))
);
export_both!(
    "Measured `rm_steam_wet_properties_px`.",
    rm_steam_wet_properties_px_u,
    rm_steam_wet_properties_px_f32_u,
    ["p", "x"],
    (p, x),
    2,
    4,
    [RmMeasuredOut; 4],
    [RmMeasuredOutF32; 4],
    select::wet_properties_px_propagate
);

sc!(
    "Measured `rm_steam_saturation_pressure`.",
    rm_steam_saturation_pressure_u,
    rm_steam_saturation_pressure_f32_u,
    ["t"],
    (t),
    1,
    region4::saturation_pressure_propagate
);
sc!(
    "Measured `rm_steam_saturation_temperature`.",
    rm_steam_saturation_temperature_u,
    rm_steam_saturation_temperature_f32_u,
    ["p"],
    (p),
    1,
    region4::saturation_temperature_propagate
);
sc!(
    "Measured `rm_steam_saturation_pressure_slope`.",
    rm_steam_saturation_pressure_slope_u,
    rm_steam_saturation_pressure_slope_f32_u,
    ["t"],
    (t),
    1,
    region4::saturation_pressure_slope_propagate
);
sc!(
    "Measured `rm_steam_saturation_temperature_slope`.",
    rm_steam_saturation_temperature_slope_u,
    rm_steam_saturation_temperature_slope_f32_u,
    ["p"],
    (p),
    1,
    region4::saturation_temperature_slope_propagate
);
sc!(
    "Measured `rm_steam_vaporization_enthalpy`.",
    rm_steam_vaporization_enthalpy_u,
    rm_steam_vaporization_enthalpy_f32_u,
    ["t"],
    (t),
    1,
    region4::vaporization_enthalpy_propagate
);
sc!(
    "Measured `rm_steam_b23_pressure`.",
    rm_steam_b23_pressure_u,
    rm_steam_b23_pressure_f32_u,
    ["t"],
    (t),
    1,
    b23::b23_pressure_propagate
);
sc!(
    "Measured `rm_steam_b23_temperature`.",
    rm_steam_b23_temperature_u,
    rm_steam_b23_temperature_f32_u,
    ["p"],
    (p),
    1,
    b23::b23_temperature_propagate
);
sc!(
    "Measured `rm_steam_surface_tension`.",
    rm_steam_surface_tension_u,
    rm_steam_surface_tension_f32_u,
    ["t"],
    (t),
    1,
    surface::surface_tension_propagate
);
sc!(
    "Measured `rm_steam_viscosity`.",
    rm_steam_viscosity_u,
    rm_steam_viscosity_f32_u,
    ["rho", "t"],
    (rho, t),
    2,
    viscosity::viscosity_propagate
);
sc!(
    "Measured `rm_steam_thermal_conductivity_background`.",
    rm_steam_thermal_conductivity_background_u,
    rm_steam_thermal_conductivity_background_f32_u,
    ["rho", "t"],
    (rho, t),
    2,
    conductivity::thermal_conductivity_background_propagate
);
sc!(
    "Measured `rm_steam_thermal_conductivity`.",
    rm_steam_thermal_conductivity_u,
    rm_steam_thermal_conductivity_f32_u,
    ["p", "t"],
    (p, t),
    2,
    conductivity_critical::thermal_conductivity_propagate
);
sc!(
    "Measured `rm_steam_thermal_conductivity_rho_t`.",
    rm_steam_thermal_conductivity_rho_t_u,
    rm_steam_thermal_conductivity_rho_t_f32_u,
    ["rho", "t"],
    (rho, t),
    2,
    conductivity_critical::thermal_conductivity_rho_t_propagate
);
sc!(
    "Measured `rm_steam_dielectric_constant`.",
    rm_steam_dielectric_constant_u,
    rm_steam_dielectric_constant_f32_u,
    ["t", "rho"],
    (t, rho),
    2,
    dielectric::dielectric_constant_propagate
);
sc!(
    "Measured `rm_steam_refractive_index`.",
    rm_steam_refractive_index_u,
    rm_steam_refractive_index_f32_u,
    ["t", "rho", "wavelength"],
    (t, rho, wavelength),
    3,
    refractive::refractive_index_propagate
);
sc!(
    "Measured `rm_steam_quality_ph`.",
    rm_steam_quality_ph_u,
    rm_steam_quality_ph_f32_u,
    ["p", "h"],
    (p, h),
    2,
    select::quality_ph_propagate
);
sc!(
    "Measured `rm_steam_quality_ps`.",
    rm_steam_quality_ps_u,
    rm_steam_quality_ps_f32_u,
    ["p", "s"],
    (p, s),
    2,
    select::quality_ps_propagate
);
