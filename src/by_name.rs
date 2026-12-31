//! One call for any property from any supported pair of inputs, by enum or by short name.
//!
//! The functions call the pair functions of
//! [`crate::state_pairs`], [`crate::select`] and the transport functions; the code is written
//! from the signatures of this crate, not from another library.
//!
//! ```text
//! pub enum Property { Temperature, Pressure, Enthalpy, Entropy, Volume, Density,
//!     InternalEnergy, Cp, Cv, SpeedOfSound, Quality, Viscosity, ThermalConductivity,
//!     SurfaceTension, PrandtlNumber }
//! pub fn state_from<T: Float>(input1: Property, value1: T, input2: Property, value2: T)
//!     -> Result<State<T>, Error>
//! pub fn property<T: Float>(output: Property, input1: Property, value1: T, input2: Property,
//!     value2: T) -> Result<f64, Error>
//! pub fn property_text<T: Float>(output: &str, input1: &str, value1: T, input2: &str,
//!     value2: T) -> Result<f64, Error>
//! ```
//!
//! Units: the units of [`crate::State`] (IF97): pressure in `MPa`, temperature in K, enthalpy
//! and internal energy in kJ/kg, entropy and heat capacities in kJ/(kg K), volume in m^3/kg,
//! density in kg/m^3, speed of sound in m/s, viscosity in Pa s, thermal conductivity in
//! W/(m K), surface tension in N/m, Prandtl number and quality dimensionless. Inputs use the
//! same units as the fields of `State`.
//!
//! Errors: an unsupported pair gives [`Error::InvalidInput`] with `name: "input"` and reason
//! `"pair not supported"`. An unknown name gives [`Error::InvalidInput`] with the list of valid
//! names as reason. Quality of a single-phase state, and viscosity, conductivity and Prandtl
//! number in the wet region, give [`Error::NoValue`].

use crate::Error;
use crate::Float;
use crate::State;
use crate::select::{quality_ph, quality_ps, state_ph, state_ps, state_pt};
use crate::state_pairs::{state_hs, state_pv, state_px, state_trho, state_ts, state_tv, state_tx};

/// A property or an input of [`state_from`] and [`property`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Property {
    /// Temperature, K.
    Temperature,
    /// Pressure, `MPa`.
    Pressure,
    /// Specific enthalpy, kJ/kg.
    Enthalpy,
    /// Specific entropy, kJ/(kg K).
    Entropy,
    /// Specific volume, m^3/kg.
    Volume,
    /// Density, kg/m^3.
    Density,
    /// Specific internal energy, kJ/kg.
    InternalEnergy,
    /// Specific isobaric heat capacity, kJ/(kg K).
    Cp,
    /// Specific isochoric heat capacity, kJ/(kg K).
    Cv,
    /// Speed of sound, m/s.
    SpeedOfSound,
    /// Steam quality, dimensionless (0 to 1, wet region only).
    Quality,
    /// Dynamic viscosity, Pa s (one phase only).
    Viscosity,
    /// Thermal conductivity, W/(m K) (one phase only).
    ThermalConductivity,
    /// Surface tension against vapor, N/m.
    SurfaceTension,
    /// Prandtl number, cp * viscosity / conductivity, dimensionless (one phase only).
    PrandtlNumber,
}

/// The valid names, for the error of [`property_text`].
const NAMES: &str = "temperature, pressure, enthalpy, entropy, volume, density, \
internal_energy, cp, cv, speed_of_sound, quality, viscosity, thermal_conductivity, \
surface_tension, prandtl; letters T, P, H, S, D, U, Q, C, O, A, V, L, I";

/// Returns the property of a name (case free, full name or letter), or the error.
fn parse(name: &str, which: &'static str) -> Result<Property, Error> {
    let n = name;
    let is = |s: &str| n.eq_ignore_ascii_case(s);
    let p = if is("temperature") || is("T") {
        Property::Temperature
    } else if is("pressure") || is("P") {
        Property::Pressure
    } else if is("enthalpy") || is("H") {
        Property::Enthalpy
    } else if is("entropy") || is("S") {
        Property::Entropy
    } else if is("volume") {
        Property::Volume
    } else if is("density") || is("D") {
        Property::Density
    } else if is("internal_energy") || is("internalenergy") || is("U") {
        Property::InternalEnergy
    } else if is("cp") || is("C") {
        Property::Cp
    } else if is("cv") || is("O") {
        Property::Cv
    } else if is("speed_of_sound") || is("speedofsound") || is("A") {
        Property::SpeedOfSound
    } else if is("quality") || is("Q") {
        Property::Quality
    } else if is("viscosity") || is("V") {
        Property::Viscosity
    } else if is("thermal_conductivity") || is("conductivity") || is("L") {
        Property::ThermalConductivity
    } else if is("surface_tension") || is("surfacetension") || is("I") {
        Property::SurfaceTension
    } else if is("prandtl") || is("prandtl_number") {
        Property::PrandtlNumber
    } else {
        return Err(Error::InvalidInput {
            name: which,
            reason: NAMES,
        });
    };
    Ok(p)
}

/// The state of a supported pair of inputs, in either order.
///
/// Calls the pair function of the crate: (P, T) [`state_pt`], (P, H) [`state_ph`], (P, S)
/// [`state_ps`], (P, Quality) [`state_px`], (T, Quality) [`state_tx`], (T, S) [`state_ts`],
/// (T, Volume) [`state_tv`], (T, Density) [`state_trho`], (P, Volume) [`state_pv`], (H, S)
/// [`state_hs`]. Any other pair gives [`Error::InvalidInput`] with reason `"pair not supported"`.
///
/// # Usage
///
/// Use it when two of the state inputs are known. Units: the fields of [`State`].
///
/// # Errors
///
/// [`Error::InvalidInput`] with reason `"pair not supported"` for any other pair; the errors of
/// the pair function otherwise.
///
/// # See also
///
/// [`property`], [`crate::select::state_pt`].
///
/// # Examples
///
/// ```
/// use ricemath_steam::by_name::{Property, state_from};
/// let s = state_from(Property::Pressure, 10.0_f64, Property::Temperature, 700.0).unwrap();
/// assert!((s.t - 700.0).abs() < 1e-9);
/// ```
pub fn state_from<T: Float>(
    input1: Property,
    value1: T,
    input2: Property,
    value2: T,
) -> Result<State<T>, Error> {
    use Property::{Density, Enthalpy, Entropy, Pressure, Quality, Temperature, Volume};
    // The pair in table order: the first name of the table comes first.
    let table = [
        (Pressure, Temperature),
        (Pressure, Enthalpy),
        (Pressure, Entropy),
        (Pressure, Quality),
        (Temperature, Quality),
        (Temperature, Entropy),
        (Temperature, Volume),
        (Temperature, Density),
        (Pressure, Volume),
        (Enthalpy, Entropy),
    ];
    let (a, va, b, vb) = if table.contains(&(input1, input2)) {
        (input1, value1, input2, value2)
    } else if table.contains(&(input2, input1)) {
        (input2, value2, input1, value1)
    } else {
        return Err(Error::InvalidInput {
            name: "input",
            reason: "pair not supported",
        });
    };
    match (a, b) {
        (Pressure, Temperature) => state_pt(va, vb),
        (Pressure, Enthalpy) => state_ph(va, vb),
        (Pressure, Entropy) => state_ps(va, vb),
        (Pressure, Quality) => state_px(va, vb),
        (Temperature, Quality) => state_tx(va, vb),
        (Temperature, Entropy) => state_ts(va, vb),
        (Temperature, Volume) => state_tv(va, vb),
        (Temperature, Density) => state_trho(va, vb),
        (Pressure, Volume) => state_pv(va, vb),
        (Enthalpy, Entropy) => state_hs(va, vb),
        _ => Err(Error::InvalidInput {
            name: "input",
            reason: "pair not supported",
        }),
    }
}

/// The wet-region test of a state reached by `(input1, input2)`: a quality input, or a
/// saturation quality of `(p, h)` strictly between 0 and 1.
fn is_wet<T: Float>(input1: Property, input2: Property, st: &State<T>) -> bool {
    if input1 == Property::Quality || input2 == Property::Quality {
        return true;
    }
    match quality_ph(st.p, st.h) {
        Ok(x) => {
            let x = x.to_f64();
            x > 0.0 && x < 1.0
        }
        Err(_) => false,
    }
}

/// The quality of the state of the pair: the input when it is a quality, else from `(p, h)` or
/// `(p, s)`; a single-phase state has no quality (an error).
fn quality_of<T: Float>(
    input1: Property,
    value1: T,
    input2: Property,
    value2: T,
    st: &State<T>,
) -> Result<f64, Error> {
    if input1 == Property::Quality {
        return Ok(value1.to_f64());
    }
    if input2 == Property::Quality {
        return Ok(value2.to_f64());
    }
    let x = if input1 == Property::Pressure && input2 == Property::Enthalpy
        || input1 == Property::Enthalpy && input2 == Property::Pressure
    {
        quality_ph(st.p, st.h)
    } else if input1 == Property::Pressure && input2 == Property::Entropy
        || input1 == Property::Entropy && input2 == Property::Pressure
    {
        quality_ps(st.p, st.s)
    } else {
        Err(Error::NoValue {
            reason: "quality is not defined for this pair",
        })
    }?;
    let x = x.to_f64();
    if x > 0.0 && x < 1.0 {
        Ok(x)
    } else {
        Err(Error::NoValue {
            reason: "the state is single-phase: no quality",
        })
    }
}

/// Converts a field of the state to the output property, or gives the error of the rule.
fn field<T: Float>(
    output: Property,
    input1: Property,
    value1: T,
    input2: Property,
    value2: T,
    st: &State<T>,
) -> Result<f64, Error> {
    let one_phase = || {
        if is_wet(input1, input2, st) {
            Err(Error::NoValue {
                reason: "defined for one phase only: the state is in the wet region",
            })
        } else {
            Ok(())
        }
    };
    let v = match output {
        Property::Temperature => st.t.to_f64(),
        Property::Pressure => st.p.to_f64(),
        Property::Enthalpy => st.h.to_f64(),
        Property::Entropy => st.s.to_f64(),
        Property::Volume => st.v.to_f64(),
        Property::Density => st.rho.to_f64(),
        Property::InternalEnergy => st.u.to_f64(),
        Property::Cp => st.cp.to_f64(),
        Property::Cv => st.cv.to_f64(),
        Property::SpeedOfSound => st.w.to_f64(),
        Property::Quality => return quality_of(input1, value1, input2, value2, st),
        Property::Viscosity => {
            one_phase()?;
            crate::viscosity::viscosity(st.rho, st.t)?.to_f64()
        }
        Property::ThermalConductivity => {
            one_phase()?;
            crate::conductivity_critical::thermal_conductivity_rho_t(st.rho, st.t)?.to_f64()
        }
        Property::SurfaceTension => crate::surface::surface_tension(st.t)?.to_f64(),
        Property::PrandtlNumber => {
            one_phase()?;
            let mu = crate::viscosity::viscosity(st.rho, st.t)?.to_f64();
            let lam =
                crate::conductivity_critical::thermal_conductivity_rho_t(st.rho, st.t)?.to_f64();
            // cp is kJ/(kg K) in State: 1000 converts to J/(kg K).
            st.cp.to_f64() * 1000.0 * mu / lam
        }
    };
    Ok(v)
}

/// The property `output` from the pair `(input1, value1)`, `(input2, value2)`, in the units of
/// the module (see the module doc). Equal to the field of [`state_from`], bit for bit.
///
/// # Usage
///
/// Use it for one property of a state. Units: see the module doc.
///
/// # Errors
///
/// [`Error::NoValue`] for quality of a single-phase state and for viscosity, conductivity or
/// Prandtl number in the wet region; the errors of [`state_from`] otherwise.
///
/// # See also
///
/// [`property_text`], [`state_from`].
///
/// # Examples
///
/// ```
/// use ricemath_steam::by_name::{Property, property};
/// let v = property(Property::Density, Property::Pressure, 10.0_f64,
///     Property::Temperature, 700.0).unwrap();
/// let s = ricemath_steam::state_pt(10.0_f64, 700.0).unwrap();
/// assert_eq!(v, s.rho);
/// ```
pub fn property<T: Float>(
    output: Property,
    input1: Property,
    value1: T,
    input2: Property,
    value2: T,
) -> Result<f64, Error> {
    let st = state_from(input1, value1, input2, value2)?;
    field(output, input1, value1, input2, value2, &st)
}

/// The property of a name: `output`, `input1` and `input2` are names without case, full names
/// or the letters of common use (T, P, H, S, D, U, Q, C, O, A, V, L, I; not checked against
/// `CoolProp`). An unknown name gives [`Error::InvalidInput`] with the list of valid names.
///
/// # Usage
///
/// Use it when the names come from text (a command line, a spreadsheet or a script).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the valid names as reason for an unknown name; the errors of
/// [`property`] otherwise.
///
/// # See also
///
/// [`property`].
///
/// # Examples
///
/// ```
/// use ricemath_steam::by_name::property_text;
/// let v = property_text("D", "P", 10.0_f64, "t", 700.0).unwrap();
/// assert!(v > 0.0);
/// ```
pub fn property_text<T: Float>(
    output: &str,
    input1: &str,
    value1: T,
    input2: &str,
    value2: T,
) -> Result<f64, Error> {
    let o = parse(output, "output")?;
    let i1 = parse(input1, "input1")?;
    let i2 = parse(input2, "input2")?;
    property(o, i1, value1, i2, value2)
}

#[rustfmt::skip]
#[path = "generated/by_name.rs"]
mod forms;
pub use forms::*;
