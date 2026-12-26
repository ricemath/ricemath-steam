//! WebAssembly module of `ricemath-steam` with a plain C ABI.
//!
//! The host writes the argument list (f64) into the module memory, calls one numbered export and
//! reads the result list (f64) back. There is no import. The f32 form rounds each argument to f32.

use core::cell::RefCell;
use core::ffi::CStr;

use ricemath_steam::bulk;
use ricemath_steam::by_name::{self, Property};
use ricemath_steam::select::PropField;
use ricemath_steam::select::{self, Region};
use ricemath_steam::uncertain::{Propagated, UncertainError};
use ricemath_steam::whole_task::{self, Phase, SteamState};
use ricemath_steam::{Error, Float, State};
use ricemath_steam::{b23, conductivity, region1, region2, region3, region4, region5};
use ricemath_steam::{
    conductivity_critical, dielectric, refractive, region2_metastable as metastable,
};
use ricemath_steam::{ionization, state_pairs};
use ricemath_steam::{surface, viscosity};
use ricemath_steam_capi::{RmSteamErrorDetail, fault_of, region_code};

pub mod stats;

/// Status of a call that the module refuses: wrong count, unknown number or list too long.
pub const RM_STEAM_WASM_BAD_CALL: i32 = 100;
/// The largest argument list, in values.
pub const MAX_VALUES: usize = 16_777_216;

macro_rules! table {
    ($(($name:literal, [$($arg:literal),*])),+ $(,)?) => {
        /// The name of each function; the index is the function number.
        pub const FUNCTION_NAMES: [&CStr; 48] = [$($name),+];
        const INPUTS: [&[&str]; 48] = [$(&[$($arg),*]),+];
    };
}

table!(
    (c"b23_pressure", ["t"]),
    (c"b23_temperature", ["p"]),
    (c"thermal_conductivity_background", ["rho", "t"]),
    (c"region1", ["p", "t"]),
    (c"region2", ["p", "t"]),
    (c"saturation_pressure", ["t"]),
    (c"saturation_pressure_slope", ["t"]),
    (c"saturation_temperature_slope", ["p"]),
    (c"vaporization_enthalpy", ["t"]),
    (c"saturation_temperature", ["p"]),
    (c"region3", ["rho", "t"]),
    (c"region3_pt", ["p", "t"]),
    (c"saturated_liquid_region3", ["t"]),
    (c"saturated_vapor_region3", ["t"]),
    (c"region5", ["p", "t"]),
    (c"region5_thermal_coefficients", ["p", "t"]),
    (c"region5_ph", ["p", "h"]),
    (c"region5_ps", ["p", "s"]),
    (c"region_of", ["p", "t"]),
    (c"state_pt", ["p", "t"]),
    (c"saturated_liquid", ["t"]),
    (c"saturated_vapor", ["t"]),
    (c"state_ph", ["p", "h"]),
    (c"state_ps", ["p", "s"]),
    (c"thermal_coefficients_pt", ["p", "t"]),
    (c"quality_ph", ["p", "h"]),
    (c"quality_ps", ["p", "s"]),
    (c"wet_properties_px", ["p", "x"]),
    (c"surface_tension", ["t"]),
    (c"viscosity", ["rho", "t"]),
    (c"dielectric_constant", ["t", "rho"]),
    (c"refractive_index", ["t", "rho", "wavelength"]),
    (c"region2_metastable", ["p", "t"]),
    (c"thermal_conductivity_rho_t", ["rho", "t"]),
    (c"state_px", ["p", "x"]),
    (c"state_tx", ["t", "x"]),
    (c"state_ts", ["t", "s"]),
    (c"state_tv", ["t", "v"]),
    (c"state_trho", ["t", "rho"]),
    (c"state_pv", ["p", "v"]),
    (c"state_hs", ["h", "s"]),
    (c"pressures_ts", ["t", "s"]),
    (c"ionization_pkw", ["t", "rho"]),
    (c"ionization_pkw_pt", ["p", "t"]),
    (c"ionization_pkw_saturated_liquid", ["t"]),
    (c"neutral_ph", ["p", "t"]),
    (
        c"property",
        ["output", "input1", "value1", "input2", "value2"]
    ),
    (c"steam_state", ["p", "t"]),
);

/// A failed call.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call is wrong: the reason is a fixed text.
    BadCall(&'static str),
    /// The core function returned an error.
    Core(ricemath_steam_capi::Fault),
}

impl Fault {
    /// The status code: 100 or the C code of the core error.
    #[must_use]
    pub fn code(&self) -> i32 {
        self.detail().code
    }

    /// The detail struct of the C library.
    #[must_use]
    pub fn detail(&self) -> RmSteamErrorDetail {
        match self {
            Self::BadCall(_) => RmSteamErrorDetail {
                code: RM_STEAM_WASM_BAD_CALL,
                ..empty_detail()
            },
            Self::Core(f) => f.detail(),
        }
    }
}

fn empty_detail() -> RmSteamErrorDetail {
    RmSteamErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

type Core<T> = Result<T, Error>;

fn put<T: Float>(out: &mut Vec<f64>, values: &[T]) {
    out.extend(values.iter().map(|v| v.to_f64()));
}

fn state<T: Float>(s: &State<T>, out: &mut Vec<f64>) {
    put(out, &[s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w]);
}

/// A result that the call turns into a list of values.
trait Values {
    fn write(&self, out: &mut Vec<f64>) -> Result<(), Error>;
}

/// A scalar result is a list of one value.
fn one<T>(r: Core<T>) -> Core<[T; 1]> {
    r.map(|v| [v])
}

impl<T: Float, const N: usize> Values for [T; N] {
    fn write(&self, out: &mut Vec<f64>) -> Result<(), Error> {
        put(out, self);
        Ok(())
    }
}

impl<T: Float> Values for State<T> {
    fn write(&self, out: &mut Vec<f64>) -> Result<(), Error> {
        state(self, out);
        Ok(())
    }
}

/// The whole state: phase code, region code, the ten state fields, the saturation temperature,
/// the saturation pressure, the difference to saturation (NaN when absent), the viscosity and the
/// thermal conductivity (NaN when absent).
impl<T: Float> Values for SteamState<T> {
    fn write(&self, out: &mut Vec<f64>) -> Result<(), Error> {
        let phase = match self.phase {
            Phase::Liquid => 1.0,
            Phase::Vapor => 2.0,
            Phase::Supercritical => 3.0,
            _ => {
                return Err(Error::NoValue {
                    reason: "the phase is not known to this version",
                });
            }
        };
        let code = region_code(self.region);
        if code == ricemath_steam_capi::RM_STEAM_UNKNOWN_ERROR {
            return Err(Error::NoValue {
                reason: "the region is not known to this version",
            });
        }
        out.push(phase);
        out.push(f64::from(code));
        state(&self.state, out);
        let nan = f64::NAN;
        let opt = |v: Option<T>| v.map_or(nan, Float::to_f64);
        out.push(opt(self.saturation_temperature));
        out.push(opt(self.saturation_pressure));
        out.push(opt(self.difference_to_saturation));
        out.push(self.viscosity.to_f64());
        out.push(opt(self.thermal_conductivity));
        Ok(())
    }
}

impl Values for Region {
    fn write(&self, out: &mut Vec<f64>) -> Result<(), Error> {
        let code = region_code(*self);
        if code == ricemath_steam_capi::RM_STEAM_UNKNOWN_ERROR {
            return Err(Error::NoValue {
                reason: "the region is not known to this version",
            });
        }
        out.push(f64::from(code));
        Ok(())
    }
}

fn emit<V: Values>(r: Core<V>, inputs: &[&str], out: &mut Vec<f64>) -> Result<(), Fault> {
    r.and_then(|v| v.write(out))
        .map_err(|e| Fault::Core(fault_of(&e, inputs)))
}

/// Calls function number `function` with the argument list `args` and writes the result list.
///
/// The call has no formula of its own: it calls the core function with the arguments rounded to
/// `T`. A result struct gives its fields in field order.
///
/// # Errors
/// `Fault::BadCall` for a list above `MAX_VALUES`, an unknown number or a wrong count;
/// `Fault::Core` for an error of the core function.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("the argument list is too long"));
    }
    let Some(inputs) = usize::try_from(function).ok().and_then(|i| INPUTS.get(i)) else {
        return Err(Fault::BadCall("unknown function number"));
    };
    if args.len() != inputs.len() {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let x = |i: usize| T::from_f64(args.get(i).copied().unwrap_or(0.0));
    let (a, b) = (x(0), x(1));
    let r = match function {
        0 => emit(one(b23::b23_pressure(a)), inputs, out),
        1 => emit(one(b23::b23_temperature(a)), inputs, out),
        2 => emit(
            one(conductivity::thermal_conductivity_background(a, b)),
            inputs,
            out,
        ),
        3 => emit(region1(a, b), inputs, out),
        4 => emit(region2(a, b), inputs, out),
        5 => emit(one(region4::saturation_pressure(a)), inputs, out),
        6 => emit(one(region4::saturation_pressure_slope(a)), inputs, out),
        7 => emit(one(region4::saturation_temperature_slope(a)), inputs, out),
        8 => emit(one(region4::vaporization_enthalpy(a)), inputs, out),
        9 => emit(one(region4::saturation_temperature(a)), inputs, out),
        10 => emit(region3(a, b), inputs, out),
        11 => emit(region3::region3_pt(a, b), inputs, out),
        12 => emit(region3::saturated_liquid_region3(a), inputs, out),
        13 => emit(region3::saturated_vapor_region3(a), inputs, out),
        14 => emit(region5(a, b), inputs, out),
        15 => emit(region5::region5_thermal_coefficients(a, b), inputs, out),
        16 => emit(region5::region5_ph(a, b), inputs, out),
        17 => emit(region5::region5_ps(a, b), inputs, out),
        18 => emit(select::region_of(a, b), inputs, out),
        19 => emit(select::state_pt(a, b), inputs, out),
        20 => emit(select::saturated_liquid(a), inputs, out),
        21 => emit(select::saturated_vapor(a), inputs, out),
        22 => emit(select::state_ph(a, b), inputs, out),
        23 => emit(select::state_ps(a, b), inputs, out),
        24 => emit(select::thermal_coefficients_pt(a, b), inputs, out),
        25 => emit(one(select::quality_ph(a, b)), inputs, out),
        26 => emit(one(select::quality_ps(a, b)), inputs, out),
        27 => emit(select::wet_properties_px(a, b), inputs, out),
        28 => emit(one(surface::surface_tension(a)), inputs, out),
        29 => emit(one(viscosity(a, b)), inputs, out),
        30 => emit(one(dielectric::dielectric_constant(a, b)), inputs, out),
        31 => emit(one(refractive::refractive_index(a, b, x(2))), inputs, out),
        32 => emit(metastable::region2_metastable(a, b), inputs, out),
        33 => emit(
            one(conductivity_critical::thermal_conductivity_rho_t(a, b)),
            inputs,
            out,
        ),
        _ => call_pairs::<T>(function, args, inputs, out),
    };
    if r.is_err() {
        out.clear();
    }
    r
}

/// The property codes of the `property` call, in the order of the Rust enum.
const PROPS: [Property; 15] = [
    Property::Temperature,
    Property::Pressure,
    Property::Enthalpy,
    Property::Entropy,
    Property::Volume,
    Property::Density,
    Property::InternalEnergy,
    Property::Cp,
    Property::Cv,
    Property::SpeedOfSound,
    Property::Quality,
    Property::Viscosity,
    Property::ThermalConductivity,
    Property::SurfaceTension,
    Property::PrandtlNumber,
];

const PROP_REASON: &str = "a property code: 0 temperature, 1 pressure, 2 enthalpy, 3 entropy, 4 volume, 5 density, 6 internal_energy, 7 cp, 8 cv, 9 speed_of_sound, 10 quality, 11 viscosity, 12 thermal_conductivity, 13 surface_tension, 14 prandtl";

fn property_of(code: f64, name: &'static str) -> Core<Property> {
    PROPS
        .iter()
        .zip(0_u8..)
        .find(|(_, k)| (f64::from(*k) - code).abs() < f64::MIN_POSITIVE)
        .map(|(p, _)| *p)
        .ok_or(Error::InvalidInput {
            name,
            reason: PROP_REASON,
        })
}

/// The functions 34 and above: states from more pairs, the ionization constant and the
/// property call with integer codes. `pressures_ts` gives two values: the second is NaN when
/// there is one state.
fn call_pairs<T: Float>(
    function: u32,
    args: &[f64],
    inputs: &[&str],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let x = |i: usize| T::from_f64(args.get(i).copied().unwrap_or(0.0));
    let (a, b) = (x(0), x(1));
    match function {
        34 => emit(state_pairs::state_px(a, b), inputs, out),
        35 => emit(state_pairs::state_tx(a, b), inputs, out),
        36 => emit(state_pairs::state_ts(a, b), inputs, out),
        37 => emit(state_pairs::state_tv(a, b), inputs, out),
        38 => emit(state_pairs::state_trho(a, b), inputs, out),
        39 => emit(state_pairs::state_pv(a, b), inputs, out),
        40 => emit(state_pairs::state_hs(a, b), inputs, out),
        41 => emit(
            state_pairs::pressures_ts(a, b)
                .map(|(p1, p2)| [p1, p2.unwrap_or_else(|| T::from_f64(f64::NAN))]),
            inputs,
            out,
        ),
        42 => emit(one(ionization::ionization_pkw(a, b)), inputs, out),
        43 => emit(one(ionization::ionization_pkw_pt(a, b)), inputs, out),
        44 => emit(
            one(ionization::ionization_pkw_saturated_liquid(a)),
            inputs,
            out,
        ),
        45 => emit(one(ionization::neutral_ph(a, b)), inputs, out),
        47 => emit(whole_task::steam_state(a, b), inputs, out),
        _ => {
            let r =
                property_of(args.first().copied().unwrap_or(f64::NAN), "output").and_then(|o| {
                    let i1 = property_of(args.get(1).copied().unwrap_or(f64::NAN), "input1")?;
                    let i2 = property_of(args.get(3).copied().unwrap_or(f64::NAN), "input2")?;
                    by_name::property(o, i1, x(2), i2, x(4))
                });
            emit(one(r), inputs, out)
        }
    }
}

/// The std-dev forms: the number of values per output in the result of `call_u` is `4 + inputs`:
/// value, standard deviation, near-limit input position (0 none, else position + 1), 1 when the
/// output is unavailable (value and standard deviation are NaN), then the gradient.
fn go<T: Float, const N: usize, const M: usize>(
    names: &[&str; N],
    args: &[f64],
    out: &mut Vec<f64>,
    reasons: &mut Vec<u8>,
    f: impl FnOnce(&[T; N], &[T; N], Option<&[[f64; N]; N]>) -> UncertainResult<T, N, M>,
) -> Result<(), Fault> {
    let at = |i: usize| args.get(i).copied().unwrap_or(0.0);
    let v: [T; N] = core::array::from_fn(|i| T::from_f64(at(i)));
    let s: [T; N] = core::array::from_fn(|i| T::from_f64(at(N + i)));
    let fields = f(&v, &s, None).map_err(|e| {
        let error = match e {
            UncertainError::Plain(p) => p,
            UncertainError::Unavailable(u) => Error::NoValue { reason: u.reason },
            _ => Error::NoValue {
                reason: "std_dev or correlation is not valid",
            },
        };
        Fault::Core(fault_of(&error, names))
    })?;
    for field in &fields {
        match field {
            Ok(p) => {
                let note = p.output.warning.map_or(0.0, |w| {
                    names
                        .iter()
                        .position(|n| *n == w.input)
                        .map_or(0.0, |k| f64::from(u32::try_from(k).unwrap_or(0)) + 1.0)
                });
                out.extend([
                    p.output.value.to_f64(),
                    p.output.std_dev.to_f64(),
                    note,
                    0.0,
                ]);
                put(out, &p.gradient);
            }
            Err(u) => {
                out.extend([f64::NAN, f64::NAN, 0.0, 1.0]);
                out.extend([f64::NAN; N]);
                reasons.extend_from_slice(u.reason.as_bytes());
                reasons.push(0);
            }
        }
    }
    Ok(())
}

type UncertainResult<T, const N: usize, const M: usize> =
    Result<[PropField<T, N>; M], UncertainError>;

fn lift<T: Float, const N: usize>(
    r: Result<Propagated<T, N>, UncertainError>,
) -> UncertainResult<T, N, 1> {
    r.map(|p| [Ok(p)])
}

fn lift_many<T: Float, const N: usize, const M: usize>(
    r: Result<[Propagated<T, N>; M], UncertainError>,
) -> UncertainResult<T, N, M> {
    r.map(|a| a.map(Ok))
}

/// Calls function number `function` with `n` values followed by `n` standard deviations (inputs
/// independent) and writes the result list of `go`. The reasons of the unavailable outputs go to
/// `reasons`, each ended by a zero byte.
///
/// # Errors
/// `Fault::BadCall` for an unknown number, a function without an uncertain form or a wrong count;
/// `Fault::Core` for an error of the core function.
pub fn call_u<T: Float>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
    reasons: &mut Vec<u8>,
) -> Result<(), Fault> {
    out.clear();
    reasons.clear();
    let Some(inputs) = usize::try_from(function).ok().and_then(|i| INPUTS.get(i)) else {
        return Err(Fault::BadCall("unknown function number"));
    };
    if args.len() != 2 * inputs.len() {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let r = match function {
        0 => go::<T, 1, 1>(&["t"], args, out, reasons, |v, s, c| {
            lift(b23::b23_pressure_propagate(v, s, c))
        }),
        1 => go::<T, 1, 1>(&["p"], args, out, reasons, |v, s, c| {
            lift(b23::b23_temperature_propagate(v, s, c))
        }),
        2 => go::<T, 2, 1>(&["rho", "t"], args, out, reasons, |v, s, c| {
            lift(conductivity::thermal_conductivity_background_propagate(
                v, s, c,
            ))
        }),
        3 => go::<T, 2, 10>(&["p", "t"], args, out, reasons, region1::region1_propagate),
        4 => go::<T, 2, 10>(&["p", "t"], args, out, reasons, region2::region2_propagate),
        5 => go::<T, 1, 1>(&["t"], args, out, reasons, |v, s, c| {
            lift(region4::saturation_pressure_propagate(v, s, c))
        }),
        6 => go::<T, 1, 1>(&["t"], args, out, reasons, |v, s, c| {
            lift(region4::saturation_pressure_slope_propagate(v, s, c))
        }),
        7 => go::<T, 1, 1>(&["p"], args, out, reasons, |v, s, c| {
            lift(region4::saturation_temperature_slope_propagate(v, s, c))
        }),
        8 => go::<T, 1, 1>(&["t"], args, out, reasons, |v, s, c| {
            lift(region4::vaporization_enthalpy_propagate(v, s, c))
        }),
        9 => go::<T, 1, 1>(&["p"], args, out, reasons, |v, s, c| {
            lift(region4::saturation_temperature_propagate(v, s, c))
        }),
        10 => go::<T, 2, 10>(
            &["rho", "t"],
            args,
            out,
            reasons,
            region3::region3_propagate,
        ),
        11 => go::<T, 2, 10>(
            &["p", "t"],
            args,
            out,
            reasons,
            region3::region3_pt_propagate,
        ),
        _ => call_u_b::<T>(function, args, out, reasons),
    };
    if r.is_err() {
        out.clear();
        reasons.clear();
    }
    r
}

fn call_u_b<T: Float>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
    reasons: &mut Vec<u8>,
) -> Result<(), Fault> {
    match function {
        12 => go::<T, 1, 10>(&["t"], args, out, reasons, |v, s, _c| {
            region3::saturated_liquid_region3_propagate(v, s)
        }),
        13 => go::<T, 1, 10>(&["t"], args, out, reasons, |v, s, _c| {
            region3::saturated_vapor_region3_propagate(v, s)
        }),
        14 => go::<T, 2, 10>(&["p", "t"], args, out, reasons, region5::region5_propagate),
        15 => go::<T, 2, 3>(&["p", "t"], args, out, reasons, |v, s, c| {
            lift_many(region5::region5_thermal_coefficients_propagate(v, s, c))
        }),
        16 => go::<T, 2, 10>(
            &["p", "h"],
            args,
            out,
            reasons,
            region5::region5_ph_propagate,
        ),
        17 => go::<T, 2, 10>(
            &["p", "s"],
            args,
            out,
            reasons,
            region5::region5_ps_propagate,
        ),
        19 => go::<T, 2, 10>(&["p", "t"], args, out, reasons, select::state_pt_propagate),
        20 => go::<T, 1, 10>(&["t"], args, out, reasons, |v, s, _c| {
            select::saturated_liquid_propagate(v, s)
        }),
        21 => go::<T, 1, 10>(&["t"], args, out, reasons, |v, s, _c| {
            select::saturated_vapor_propagate(v, s)
        }),
        22 => go::<T, 2, 10>(&["p", "h"], args, out, reasons, select::state_ph_propagate),
        23 => go::<T, 2, 10>(&["p", "s"], args, out, reasons, select::state_ps_propagate),
        24 => go::<T, 2, 3>(
            &["p", "t"],
            args,
            out,
            reasons,
            select::thermal_coefficients_pt_propagate,
        ),
        _ => call_u_c::<T>(function, args, out, reasons),
    }
}

fn call_u_c<T: Float>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
    reasons: &mut Vec<u8>,
) -> Result<(), Fault> {
    match function {
        25 => go::<T, 2, 1>(&["p", "h"], args, out, reasons, |v, s, c| {
            lift(select::quality_ph_propagate(v, s, c))
        }),
        26 => go::<T, 2, 1>(&["p", "s"], args, out, reasons, |v, s, c| {
            lift(select::quality_ps_propagate(v, s, c))
        }),
        27 => go::<T, 2, 4>(
            &["p", "x"],
            args,
            out,
            reasons,
            select::wet_properties_px_propagate,
        ),
        28 => go::<T, 1, 1>(&["t"], args, out, reasons, |v, s, c| {
            lift(surface::surface_tension_propagate(v, s, c))
        }),
        29 => go::<T, 2, 1>(&["rho", "t"], args, out, reasons, |v, s, c| {
            lift(viscosity::viscosity_propagate(v, s, c))
        }),
        30 => go::<T, 2, 1>(&["t", "rho"], args, out, reasons, |v, s, c| {
            lift(dielectric::dielectric_constant_propagate(v, s, c))
        }),
        31 => go::<T, 3, 1>(
            &["t", "rho", "wavelength"],
            args,
            out,
            reasons,
            |v, s, c| lift(refractive::refractive_index_propagate(v, s, c)),
        ),
        32 => go::<T, 2, 10>(
            &["p", "t"],
            args,
            out,
            reasons,
            metastable::region2_metastable_propagate,
        ),
        33 => go::<T, 2, 1>(&["rho", "t"], args, out, reasons, |v, s, c| {
            lift(conductivity_critical::thermal_conductivity_rho_t_propagate(
                v, s, c,
            ))
        }),
        _ => Err(Fault::BadCall("the function has no uncertain form")),
    }
}

struct Store {
    args: Vec<f64>,
    result: Vec<f64>,
    reasons: Vec<u8>,
    detail: RmSteamErrorDetail,
    bulk_in: Vec<f64>,
    bulk_out: Vec<f64>,
    bulk_status: Vec<i32>,
    bulk_lens: [usize; 3],
    bulk_rows: usize,
    bulk_name: Vec<u8>,
    calls: u32,
}

thread_local! {
    static STORE: RefCell<Store> = const {
        RefCell::new(Store { args: Vec::new(), result: Vec::new(), reasons: Vec::new(), bulk_in: Vec::new(), bulk_out: Vec::new(), bulk_status: Vec::new(), bulk_lens: [0; 3], bulk_rows: 0, bulk_name: Vec::new(), calls: 0, detail: RmSteamErrorDetail {
            code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0,
            found_value: 0.0, field: [0; 32], reason: [0; 128],
        } })
    };
}

fn with_store<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    STORE.with(|s| f(&mut s.borrow_mut()))
}

fn address<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

fn run<T: Float>(function: u32) -> i32 {
    with_store(|s| {
        s.calls = s.calls.wrapping_add(1);
        let r = call::<T>(function, &s.args, &mut s.result);
        s.detail = r.err().map_or_else(empty_detail, |f| f.detail());
        s.detail.code
    })
}

/// Sets the argument list to `count` values (zero) and returns its address; 0 for a count above
/// `MAX_VALUES`. The address is valid until the next call of this function.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_args(count: u32) -> u32 {
    with_store(|s| {
        let n = usize::try_from(count).unwrap_or(usize::MAX);
        if n > MAX_VALUES {
            return 0;
        }
        s.args.clear();
        s.args.resize(n, 0.0);
        address(s.args.as_ptr())
    })
}

fn run_u<T: Float>(function: u32) -> i32 {
    with_store(|s| {
        s.calls = s.calls.wrapping_add(1);
        let r = call_u::<T>(function, &s.args, &mut s.result, &mut s.reasons);
        s.detail = r.err().map_or_else(empty_detail, |f| f.detail());
        s.detail.code
    })
}

/// Runs function `function` with uncertain inputs in f64. The argument list holds the values
/// and then the standard deviations. The result list has `4 + inputs` numbers per output.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_call_u(function: u32) -> i32 {
    run_u::<f64>(function)
}

/// As `rm_steam_wasm_call_u`, with each argument rounded to f32.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_call_u_f32(function: u32) -> i32 {
    run_u::<f32>(function)
}

/// The address of the reasons of the unavailable outputs (zero-ended texts, one after another).
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_reasons_ptr() -> u32 {
    with_store(|s| address(s.reasons.as_ptr()))
}

/// The number of bytes of the reasons.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_reasons_len() -> u32 {
    with_store(|s| u32::try_from(s.reasons.len()).unwrap_or(0))
}

/// Runs function `function` in f64; returns the status (0, a C code or 100).
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}

/// Runs function `function` with each argument rounded to f32; returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}

/// The address of the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_result_ptr() -> u32 {
    with_store(|s| address(s.result.as_ptr()))
}

/// The number of values in the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_result_len() -> u32 {
    with_store(|s| u32::try_from(s.result.len()).unwrap_or(0))
}

/// The address of the detail struct of the last call (`RmSteamErrorDetail` of the C library).
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_error_ptr() -> u32 {
    with_store(|s| address(core::ptr::from_ref(&s.detail)))
}

/// The number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}

/// The address of the name (zero-ended text) of a function; 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .map_or(0, |n| address(n.as_ptr()))
}

/// The address of the name of a status kind (`bad_call` for 100).
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_status_name(status: i32) -> u32 {
    if status == RM_STEAM_WASM_BAD_CALL {
        return address(c"bad_call".as_ptr());
    }
    address(ricemath_steam_capi::rm_steam_error_kind_name(status))
}

/// The number of calculation calls (`rm_steam_wasm_call*` and `rm_steam_wasm_bulk_call`) so far.
/// A bulk call for a whole column counts as one.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_calculation_calls() -> u32 {
    with_store(|s| s.calls)
}

/// The number of functions of the bulk table (`ricemath_steam::bulk::FUNCTIONS`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_bulk_count() -> u32 {
    u32::try_from(bulk::FUNCTIONS.len()).unwrap_or(0)
}

/// The address of the name (zero-ended text) of bulk function `id`; 0 for an unknown id. The text
/// is valid until the next call of this function.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_bulk_name(id: u32) -> u32 {
    with_store(|s| {
        let Some(f) = usize::try_from(id)
            .ok()
            .and_then(|i| bulk::FUNCTIONS.get(i))
        else {
            return 0;
        };
        s.bulk_name.clear();
        s.bulk_name.extend_from_slice(f.name.as_bytes());
        s.bulk_name.push(0);
        address(s.bulk_name.as_ptr())
    })
}

/// The shape of bulk function `id`: `inputs * 256 + outputs`; 0 for an unknown id.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_bulk_shape(id: u32) -> u32 {
    usize::try_from(id)
        .ok()
        .and_then(|i| bulk::FUNCTIONS.get(i))
        .map_or(0, |f| {
            u32::try_from(f.inputs.len() * 256 + f.outputs.len()).unwrap_or(0)
        })
}

/// Sets the sizes of one bulk call: `rows` rows and the length of each of up to three inputs
/// (the rows, or 1). Makes room for the inputs (all columns one after another, zero filled), the
/// results and the row status, and returns the address of the inputs; 0 for an unknown function
/// or a size above `MAX_VALUES`. The addresses are valid until the next call of this function.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_bulk_prepare(
    id: u32,
    rows: u32,
    len0: u32,
    len1: u32,
    len2: u32,
) -> u32 {
    with_store(|s| {
        let Some(f) = usize::try_from(id)
            .ok()
            .and_then(|i| bulk::FUNCTIONS.get(i))
        else {
            return 0;
        };
        let rows = usize::try_from(rows).unwrap_or(usize::MAX);
        let sizes = [len0, len1, len2].map(|n| usize::try_from(n).unwrap_or(usize::MAX));
        let used = f.inputs.len().min(3);
        let total = sizes
            .iter()
            .take(used)
            .fold(0_usize, |a, n| a.saturating_add(*n));
        let out_total = rows.saturating_mul(f.outputs.len());
        if total > MAX_VALUES || out_total > MAX_VALUES || rows > MAX_VALUES {
            return 0;
        }
        s.bulk_lens = sizes;
        s.bulk_rows = rows;
        s.bulk_in.clear();
        s.bulk_in.resize(total.max(1), 0.0);
        s.bulk_out.clear();
        s.bulk_out.resize(out_total.max(1), 0.0);
        s.bulk_status.clear();
        s.bulk_status.resize(rows.max(1), 0);
        address(s.bulk_in.as_ptr())
    })
}

/// The one call into the calculation for a whole column: runs `rm_steam_call_batch` on the sizes
/// and the values set since `rm_steam_wasm_bulk_prepare`. Returns 0, -1 (unknown function), -2
/// (null pointer) or -3 (a length that is not the rows and not 1), as the C library does.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_bulk_call(id: u32) -> i32 {
    bulk_run(id, core::ptr::null_mut(), true)
}

/// The bulk call of the module. A null `stats` is the plain call; otherwise the library fills
/// the statistics in the same call, and `values` false stores no result column.
fn bulk_run(id: u32, summary: *mut ricemath_steam_capi::RmSteamBulkStats, values: bool) -> i32 {
    with_store(|s| {
        s.calls = s.calls.wrapping_add(1);
        let Some(f) = usize::try_from(id)
            .ok()
            .and_then(|i| bulk::FUNCTIONS.get(i))
        else {
            return -1;
        };
        let used = f.inputs.len().min(3);
        let mut starts = [core::ptr::null::<f64>(); 3];
        let mut at = 0_usize;
        for (slot, len) in starts.iter_mut().zip(s.bulk_lens).take(used) {
            *slot = s.bulk_in.as_ptr().wrapping_add(at);
            at = at.saturating_add(len);
        }
        let out_base = s.bulk_out.as_mut_ptr();
        let mut outs = [core::ptr::null_mut::<f64>(); 10];
        if values {
            for (k, slot) in outs.iter_mut().enumerate().take(f.outputs.len().min(10)) {
                *slot = out_base.wrapping_add(k * s.bulk_rows);
            }
        }
        // SAFETY: `bulk_prepare` sized the input list to the sum of the lengths, each output to
        // `rows` values and the status to `rows` codes; the pointer arrays have one entry for
        // each input and result of the function, and the lists do not overlap. A non-null
        // `stats` points to a structure of the `stats` module that owns its arrays.
        unsafe {
            ricemath_steam_capi::rm_steam_call_batch_stats(
                i32::try_from(id).unwrap_or(-1),
                s.bulk_rows,
                starts.as_ptr(),
                s.bulk_lens.as_ptr(),
                outs.as_ptr(),
                s.bulk_status.as_mut_ptr(),
                summary,
            )
        }
    })
}

/// The address of the results of the last bulk call: one column of `rows` values for each result.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_bulk_out_ptr() -> u32 {
    with_store(|s| address(s.bulk_out.as_ptr()))
}

/// The address of the row status codes of the last bulk call (`rows` values of 4 bytes).
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_bulk_status_ptr() -> u32 {
    with_store(|s| address(s.bulk_status.as_ptr()))
}

/// The address of the library version (zero-ended text).
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_version() -> u32 {
    address(ricemath_steam_capi::rm_steam_version())
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Values for f64 {
        fn write(&self, out: &mut Vec<f64>) -> Result<(), Error> {
            put(out, &[*self]);
            Ok(())
        }
    }

    impl Values for f32 {
        fn write(&self, out: &mut Vec<f64>) -> Result<(), Error> {
            put(out, &[*self]);
            Ok(())
        }
    }

    fn flat<V: Values>(r: Core<V>) -> Vec<f64> {
        let mut v = Vec::new();
        r.unwrap().write(&mut v).unwrap();
        v
    }

    fn same<T: Float>(function: u32, args: &[f64], expected: &[f64]) {
        let mut out = Vec::new();
        call::<T>(function, args, &mut out).unwrap();
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&out), bits(expected), "function {function}");
    }

    fn first<T: Float + Values>() {
        let c = |v: f64| T::from_f64(v);
        let cases: [(u32, &[f64], Vec<f64>); 15] = [
            (0, &[623.15], flat(b23::b23_pressure(c(623.15)))),
            (1, &[20.0], flat(b23::b23_temperature(c(20.0)))),
            (
                2,
                &[998.0, 300.0],
                flat(conductivity::thermal_conductivity_background(
                    c(998.0),
                    c(300.0),
                )),
            ),
            (3, &[3.0, 300.0], flat(region1(c(3.0), c(300.0)))),
            (4, &[0.001, 300.0], flat(region2(c(0.001), c(300.0)))),
            (5, &[300.0], flat(region4::saturation_pressure(c(300.0)))),
            (
                6,
                &[300.0],
                flat(region4::saturation_pressure_slope(c(300.0))),
            ),
            (
                7,
                &[1.0],
                flat(region4::saturation_temperature_slope(c(1.0))),
            ),
            (8, &[400.0], flat(region4::vaporization_enthalpy(c(400.0)))),
            (9, &[1.0], flat(region4::saturation_temperature(c(1.0)))),
            (10, &[500.0, 650.0], flat(region3(c(500.0), c(650.0)))),
            (
                11,
                &[25.5, 650.0],
                flat(region3::region3_pt(c(25.5), c(650.0))),
            ),
            (
                12,
                &[640.0],
                flat(region3::saturated_liquid_region3(c(640.0))),
            ),
            (
                13,
                &[640.0],
                flat(region3::saturated_vapor_region3(c(640.0))),
            ),
            (14, &[0.5, 1500.0], flat(region5(c(0.5), c(1500.0)))),
        ];
        for (n, args, expected) in &cases {
            same::<T>(*n, args, expected);
        }
    }

    fn second<T: Float + Values>() {
        let c = |v: f64| T::from_f64(v);
        let h1 = region1(c(3.0), c(300.0)).unwrap().h.to_f64();
        let h5 = region5(c(0.5), c(1500.0)).unwrap();
        let (h5, s5) = (h5.h.to_f64(), h5.s.to_f64());
        let cases: [(u32, &[f64], Vec<f64>); 19] = [
            (
                15,
                &[0.5, 1500.0],
                flat(region5::region5_thermal_coefficients(c(0.5), c(1500.0))),
            ),
            (16, &[0.5, h5], flat(region5::region5_ph(c(0.5), c(h5)))),
            (17, &[0.5, s5], flat(region5::region5_ps(c(0.5), c(s5)))),
            (18, &[3.0, 300.0], flat(select::region_of(c(3.0), c(300.0)))),
            (19, &[3.0, 300.0], flat(select::state_pt(c(3.0), c(300.0)))),
            (20, &[400.0], flat(select::saturated_liquid(c(400.0)))),
            (21, &[400.0], flat(select::saturated_vapor(c(400.0)))),
            (22, &[3.0, h1], flat(select::state_ph(c(3.0), c(h1)))),
            (23, &[3.0, 1.0], flat(select::state_ps(c(3.0), c(1.0)))),
            (
                24,
                &[3.0, 300.0],
                flat(select::thermal_coefficients_pt(c(3.0), c(300.0))),
            ),
            (
                25,
                &[1.0, 1500.0],
                flat(select::quality_ph(c(1.0), c(1500.0))),
            ),
            (26, &[1.0, 4.0], flat(select::quality_ps(c(1.0), c(4.0)))),
            (
                27,
                &[1.0, 0.5],
                flat(select::wet_properties_px(c(1.0), c(0.5))),
            ),
            (28, &[300.0], flat(surface::surface_tension(c(300.0)))),
            (29, &[998.0, 300.0], flat(viscosity(c(998.0), c(300.0)))),
            (
                30,
                &[300.0, 998.0],
                flat(dielectric::dielectric_constant(c(300.0), c(998.0))),
            ),
            (
                31,
                &[300.0, 998.0, 0.589],
                flat(refractive::refractive_index(c(300.0), c(998.0), c(0.589))),
            ),
            (
                32,
                &[0.1, 370.0],
                flat(metastable::region2_metastable(c(0.1), c(370.0))),
            ),
            (
                33,
                &[322.0, 650.0],
                flat(conductivity_critical::thermal_conductivity_rho_t(
                    c(322.0),
                    c(650.0),
                )),
            ),
        ];
        for (n, args, expected) in &cases {
            same::<T>(*n, args, expected);
        }
    }

    #[test]
    fn every_function_gives_the_core_bits() {
        first::<f64>();
        first::<f32>();
        second::<f64>();
        second::<f32>();
    }

    #[test]
    fn core_errors_give_the_c_code_and_detail() {
        let mut out = vec![1.0];
        let f = call::<f64>(3, &[-1.0, 300.0], &mut out).unwrap_err();
        let want = region1(-1.0_f64, 300.0).unwrap_err();
        assert_eq!(
            f.code(),
            ricemath_steam_capi::error_code(&want, &["p", "t"])
        );
        assert_eq!(out.len(), 0);
        let d = f.detail();
        assert_eq!(
            d.field.first(),
            Some(&core::ffi::c_char::from_ne_bytes(*b"p"))
        );
        let f = call::<f64>(28, &[1.0], &mut out).unwrap_err();
        let want = surface::surface_tension(1.0_f64).unwrap_err();
        assert_eq!(f.code(), ricemath_steam_capi::error_code(&want, &["t"]));
        assert_ne!(f.code(), 0);
        for (n, args) in [
            (30_u32, &[300.0, -1.0][..]),
            (31, &[300.0, 998.0, -1.0]),
            (32, &[-1.0, 370.0]),
            (33, &[-1.0, 300.0]),
        ] {
            let f = call::<f64>(n, args, &mut out).unwrap_err();
            assert!(matches!(f, Fault::Core(_)));
            assert_eq!(out.len(), 0);
        }
        let f = call::<f64>(1, &[1e9], &mut out).unwrap_err();
        assert!(matches!(f, Fault::Core(_)));
    }

    /// Given the new functions, when called, then the bits equal the core function and an invalid
    /// input gives a core error with an empty list.
    #[test]
    fn pair_functions_give_the_core_bits() {
        let a = region2(1.0_f64, 700.0).unwrap();
        same::<f64>(34, &[1.0, 0.5], &flat(state_pairs::state_px(1.0_f64, 0.5)));
        same::<f64>(
            35,
            &[373.15, 1.0],
            &flat(state_pairs::state_tx(373.15_f64, 1.0)),
        );
        same::<f64>(36, &[a.t, a.s], &flat(state_pairs::state_ts(a.t, a.s)));
        same::<f64>(37, &[a.t, a.v], &flat(state_pairs::state_tv(a.t, a.v)));
        same::<f64>(
            38,
            &[a.t, a.rho],
            &flat(state_pairs::state_trho(a.t, a.rho)),
        );
        same::<f64>(39, &[a.p, a.v], &flat(state_pairs::state_pv(a.p, a.v)));
        same::<f64>(40, &[a.h, a.s], &flat(state_pairs::state_hs(a.h, a.s)));
        same::<f64>(41, &[a.t, a.s], &[1.0, f64::NAN]);
        same::<f64>(
            42,
            &[300.0, 1000.0],
            &flat(ionization::ionization_pkw(300.0_f64, 1000.0)),
        );
        same::<f64>(
            43,
            &[10.0, 400.0],
            &flat(ionization::ionization_pkw_pt(10.0_f64, 400.0)),
        );
        same::<f64>(
            44,
            &[300.0],
            &flat(ionization::ionization_pkw_saturated_liquid(300.0_f64)),
        );
        same::<f64>(
            45,
            &[10.0, 400.0],
            &flat(ionization::neutral_ph(10.0_f64, 400.0)),
        );
        let d = select::state_pt(10.0_f64, 700.0).unwrap().rho;
        same::<f64>(46, &[5.0, 1.0, 10.0, 0.0, 700.0], &[d]);
        let mut out = vec![1.0];
        for (n, args) in [
            (34_u32, &[1.0, 1.5][..]),
            (37, &[300.0, -1.0]),
            (42, &[200.0, 1000.0]),
            (46, &[99.0, 1.0, 10.0, 0.0, 700.0]),
            (46, &[5.0, 1.0, 10.0, 1.0, 700.0]),
        ] {
            let f = call::<f64>(n, args, &mut out).unwrap_err();
            assert!(matches!(f, Fault::Core(_)), "function {n}");
            assert_eq!(out.len(), 0);
        }
    }

    #[test]
    fn a_wrong_call_gives_100_and_an_empty_list() {
        for (function, count) in [(3_u32, 1_usize), (3, 3), (48, 2), (34, 1), (u32::MAX, 0)] {
            let mut out = vec![1.0];
            let f = call::<f64>(function, &vec![1.0; count], &mut out).unwrap_err();
            assert!(matches!(f, Fault::BadCall(_)));
            assert_eq!((f.code(), out.len()), (100, 0));
        }
        let mut out = Vec::new();
        let long = vec![0.0; MAX_VALUES + 1];
        assert_eq!(call::<f64>(0, &long, &mut out).unwrap_err().code(), 100);
        let n = u32::try_from(MAX_VALUES + 1).unwrap();
        assert_eq!(rm_steam_wasm_args(n), 0);
        // A native address may not fit in 32 bits, so the tests read the store, not the address.
        rm_steam_wasm_args(2);
        assert_eq!(with_store(|s| s.args.len()), 2);
        assert_eq!(rm_steam_wasm_call(48), 100);
        assert_eq!(rm_steam_wasm_call_f32(5), 100);
        assert_eq!(rm_steam_wasm_result_len(), 0);
    }

    /// Given the points of the task, when function 47 runs, then the list has the bits of `steam_state`.
    #[test]
    fn whole_state_has_the_bits_of_rust() {
        for (p, t) in [
            (1.0, 300.0),
            (1.0, 573.15),
            (25.0, 650.0),
            (0.101_325, 373.15),
        ] {
            let r = whole_task::steam_state(p, t).unwrap();
            let mut expected = Vec::new();
            r.write(&mut expected).unwrap();
            assert_eq!(expected.len(), 17);
            same::<f64>(47, &[p, t], &expected);
            let r32 =
                whole_task::steam_state(<f32 as Float>::from_f64(p), <f32 as Float>::from_f64(t))
                    .unwrap();
            let mut expected32 = Vec::new();
            r32.write(&mut expected32).unwrap();
            same::<f32>(47, &[p, t], &expected32);
            let mut out = Vec::new();
            assert!(call::<f64>(47, &[p, f64::NAN], &mut out).is_err());
            assert_eq!(out.len(), 0);
        }
    }

    #[test]
    fn names_count_and_state_exports() {
        assert_eq!(FUNCTION_NAMES.len(), 48);
        assert_eq!(rm_steam_wasm_function_count(), 48);
        assert_eq!(rm_steam_wasm_function_name(48), 0);
        rm_steam_wasm_args(1);
        with_store(|s| s.args = vec![300.0]);
        assert_eq!(rm_steam_wasm_call(5), 0);
        assert_eq!(rm_steam_wasm_result_len(), 1);
        assert_eq!(rm_steam_wasm_call_f32(5), 0);
        with_store(|s| s.args = vec![1.0]);
        assert_eq!(rm_steam_wasm_call(5), 2 + 256);
        assert_eq!(with_store(|s| s.detail.code), 2 + 256);
        assert_eq!(rm_steam_wasm_result_len(), 0);
    }
}
