//! The ionization constant of water, pKw, and the neutral pH, by IAPWS R11-24 (2024).
//!
//! The release gives pKw = -log10(Kw) as a function of temperature and mass density (its
//! Eqs. 2 to 4, Table 1 for the coefficients). The molal standard state is used for the ions
//! (m0 = 1 mol/kg). Units: temperature in K, mass density in kg/m^3, pressure in `MPa`.
//! The neutral pH is pKw / 2.
//!
//! ```text
//! pKw(T, rho) = -2n [ log10(1 + Z) - Z/(Z+1) rho (b0 + b1/T + b2 rho) ] + pKG(T) + 2 log10(Mw/1000)
//! Z = rho exp(a0 + a1/T + a2/T^2 rho^(2/3)),   n = 6
//! pKG(T) = 0.61415 + 48251.33/T - 67707.93/T^2 + 10102100/T^3
//! ```
//!
//! Range: `273.15 <= T <= 1273.15` K and `0 <= rho <= 1690` kg/m^3 (the release: density up to
//! 1.69 g/cm^3 extrapolates reasonably). The pressure forms need `0 < p <= 1000` `MPa`, because
//! the density comes from `state_pt`, which has no state at `p = 0`.
//!
//! Not built here (see docs/expansion/ionization-constant-rs.md): the uncertainty forms
//! `_u` and `_propagate`, and the `_f32` forms of the release equations.

use crate::error::Error;
use crate::float::Float;
use crate::select::{saturated_liquid, state_pt};

/// Molar mass of water, g/mol (release, Nomenclature).
const MW: f64 = 18.015_268;
/// Ion coordination number n (release, Sec. 3).
const N_ION: f64 = 6.0;
const A0: f64 = -0.702_132;
const A1: f64 = 8681.05;
const A2: f64 = -24145.1;
const B0: f64 = 0.813_876;
const B1: f64 = -51.4471;
const B2: f64 = -0.469_920;

const T_MIN: f64 = 273.15;
const T_MAX: f64 = 1273.15;
const RHO_MAX: f64 = 1690.0;

/// Checks a finite argument against `[lo, hi]`.
fn check<T: Float>(
    name: &'static str,
    v: T,
    lo: f64,
    hi: f64,
    range: &'static str,
) -> Result<f64, Error> {
    let x = v.to_f64();
    if !x.is_finite() {
        return Err(Error::InvalidInput {
            name,
            reason: "not a finite number",
        });
    }
    if x < lo || x > hi {
        return Err(Error::OutOfRange {
            name,
            reason: range,
        });
    }
    Ok(x)
}

/// pKw at `t` (K) and `rho` (g/cm^3), equations (2) to (4). No input check.
fn pkw_gcm3(t: f64, rho: f64) -> f64 {
    let z = rho * libm::exp(A0 + A1 / t + A2 / (t * t) * libm::pow(rho, 2.0 / 3.0));
    let bracket = libm::log10(1.0 + z) - z / (z + 1.0) * rho * (B0 + B1 / t + B2 * rho);
    let pkg = 0.61415 + 48251.33 / t - 67707.93 / (t * t) + 10_102_100.0 / (t * t * t);
    -2.0 * N_ION * bracket + pkg + 2.0 * libm::log10(MW / 1000.0)
}

fn finish<T: Float>(v: f64) -> Result<T, Error> {
    if v.is_finite() {
        Ok(T::from_f64(v))
    } else {
        Err(Error::NoValue {
            reason: "the ionization constant is not a finite number",
        })
    }
}

/// The ionization constant pKw (dimensionless) at temperature `t` (K) and mass density `rho`
/// (kg/m^3), by IAPWS R11-24.
///
/// Range: `273.15 <= t <= 1273.15` K and `0 <= rho <= 1690` kg/m^3.
///
/// # Usage
///
/// Call with the arguments named above; the result is the value in the stated unit.
///
/// # Errors
///
/// `InvalidInput` for a NaN or infinite argument; `OutOfRange` outside the range above.
///
/// # Examples
///
/// ```
/// let pkw = ricemath_steam::ionization::ionization_pkw(300.0_f64, 1000.0).unwrap();
/// assert!((pkw - 13.906_672).abs() < 1e-6);
/// # Usage
///
/// Call with the arguments named above; the result is the value in the stated unit.
///
/// # Errors
///
/// `InvalidInput` for a NaN or infinite argument; `OutOfRange` outside the range above.
///
/// # Examples
///
/// ```
///
/// # See also
///
/// [`ionization_pkw`], [`ionization_pkw_pt`], [`ionization_pkw_saturated_liquid`], [`neutral_ph`].
pub fn ionization_pkw<T: Float>(t: T, rho: T) -> Result<T, Error> {
    let t = check("t", t, T_MIN, T_MAX, "273.15 K <= t <= 1273.15 K")?;
    let rho = check("rho", rho, 0.0, RHO_MAX, "0 <= rho <= 1690 kg/m^3")?;
    finish(pkw_gcm3(t, rho / 1000.0))
}

/// The ionization constant pKw at pressure `p` (`MPa`) and temperature `t` (K). The density is
/// that of `state_pt`.
///
/// Range: `0 < p <= 1000` `MPa` and `273.15 <= t <= 1273.15` K.
///
/// # Usage
///
/// Call with the arguments named above; the result is the value in the stated unit.
///
/// # Errors
///
/// `InvalidInput` for a NaN or infinite argument; `OutOfRange` outside the range above.
///
/// # Examples
///
/// ```
/// let pkw = ricemath_steam::ionization::ionization_pkw_pt(0.1_f64, 298.15).unwrap();
/// assert!(pkw > 13.9 && pkw < 14.1);
/// # Usage
///
/// Call with the arguments named above; the result is the value in the stated unit.
///
/// # Errors
///
/// `InvalidInput` for a NaN or infinite argument; `OutOfRange` outside the range above.
///
/// # Examples
///
/// ```
///
/// # See also
///
/// [`ionization_pkw`], [`ionization_pkw_pt`], [`ionization_pkw_saturated_liquid`], [`neutral_ph`].
pub fn ionization_pkw_pt<T: Float>(p: T, t: T) -> Result<T, Error> {
    let p = check("p", p, f64::MIN_POSITIVE, 1000.0, "0 < p <= 1000 MPa")?;
    let t = check("t", t, T_MIN, T_MAX, "273.15 K <= t <= 1273.15 K")?;
    let s = state_pt(p, t)?;
    finish(pkw_gcm3(t, s.rho.to_f64() / 1000.0))
}

/// The ionization constant pKw of the saturated liquid at temperature `t` (K).
///
/// Range: `273.15 <= t <= 647.096` K (the saturation line).
///
/// # Usage
///
/// Call with the arguments named above; the result is the value in the stated unit.
///
/// # Errors
///
/// `InvalidInput` for a NaN or infinite argument; `OutOfRange` outside the range above.
///
/// # Examples
///
/// ```
/// let pkw = ricemath_steam::ionization::ionization_pkw_saturated_liquid(298.15_f64).unwrap();
/// assert!(pkw > 13.9 && pkw < 14.1);
/// # Usage
///
/// Call with the arguments named above; the result is the value in the stated unit.
///
/// # Errors
///
/// `InvalidInput` for a NaN or infinite argument; `OutOfRange` outside the range above.
///
/// # Examples
///
/// ```
///
/// # See also
///
/// [`ionization_pkw`], [`ionization_pkw_pt`], [`ionization_pkw_saturated_liquid`], [`neutral_ph`].
pub fn ionization_pkw_saturated_liquid<T: Float>(t: T) -> Result<T, Error> {
    let t = check("t", t, T_MIN, 647.096, "273.15 K <= t <= 647.096 K")?;
    let s = saturated_liquid(t)?;
    finish(pkw_gcm3(t, s.rho.to_f64() / 1000.0))
}

/// The neutral pH at pressure `p` (`MPa`) and temperature `t` (K): pKw / 2 (see
/// [`ionization_pkw_pt`] for the range).
///
/// # Usage
///
/// Call with the arguments named above; the result is the value in the stated unit.
///
/// # Errors
///
/// `InvalidInput` for a NaN or infinite argument; `OutOfRange` outside the range above.
///
/// # Examples
///
/// ```
/// let ph = ricemath_steam::ionization::neutral_ph(0.1_f64, 298.15).unwrap();
/// assert!(ph > 6.9 && ph < 7.1);
/// # Usage
///
/// Call with the arguments named above; the result is the value in the stated unit.
///
/// # Errors
///
/// `InvalidInput` for a NaN or infinite argument; `OutOfRange` outside the range above.
///
/// # Examples
///
/// ```
///
/// # See also
///
/// [`ionization_pkw`], [`ionization_pkw_pt`], [`ionization_pkw_saturated_liquid`], [`neutral_ph`].
pub fn neutral_ph<T: Float>(p: T, t: T) -> Result<T, Error> {
    let pkw = ionization_pkw_pt(p, t)?;
    finish(pkw.to_f64() / 2.0)
}
