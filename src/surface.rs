//! The surface tension of water against its vapor (IAPWS release on surface tension).
//!
//! Implements row `SURFACE-TENSION`, with replay and property tests in `tests/surface.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes). Units of IF97: p in `MPa`, t in K, rho in kg/m^3 (see `crate::State`).
//!
//! ```text
//! pub fn surface_tension<T: Float>(t: T) -> Result<T, Error>
//! ```
//!
//! The result is in N/m.
//!
//! Input rules (checked first, in the order of the signature, with `crate::error::check(name, v,
//! lo, hi, zero_ok, range_text)`, which takes the argument in `T`, rounds the bounds to `T` and
//! returns the `f64` value): `t`: 273.15 <= t <= 647.096. Results go through
//! `crate::state::from_gibbs` or `crate::error::value` (NaN or infinite gives `Error::NoValue`).
//!
//! Compute in `f64` (convert each argument with `to_f64`) and round the results to `T` only at the
//! end (design point G2 of `PLAN.md`). Keep the order of operations below: the tolerance factors of
//! the fixture rows were measured for it with a float mirror (`tools/oracle/mirror.py`).
//!
//! ```text
//! tau = (647.096 - t) / 647.096           // not 1 - t / 647.096 (exact difference near Tc)
//! if tau <= 0: sigma = 0 exactly
//! else: sigma = 0.2358 * pow(tau, 1.256) * (1.0 - 0.625 * tau)     // pow = libm::pow
//! ```
//!
//! An `f32` argument equal to the `f32` value of 647.096 is above the decimal value, so its `tau`
//! is negative: the result is 0 (the oracle does the same).

use crate::{Error, Float};

const CRITICAL_TEMPERATURE: f64 = 647.096;
const COEFFICIENTS: [f64; 3] = [0.2358, 1.256, 0.625];

/// Returns the surface tension of water against its vapor in N/m.
/// Use it to find the pull at the surface of liquid water, from a temperature.
///
/// Uses `sigma = 0.2358 * tau^1.256 * (1 - 0.625 * tau)`, where
/// `tau = (647.096 - t) / 647.096`. The temperature `t` is in K and must be
/// between 273.15 and 647.096 K, inclusive, with bounds rounded to `T`.
/// Computation uses `f64` and rounds to `T` at the end. At the critical
/// temperature the result is exactly positive zero, including for `f32`.
///
/// # Usage
///
/// Use this for water against its vapor at `273.15 <= t <= 647.096` K;
/// the result is in N/m. Use [`crate::saturation_pressure`] for equilibrium pressure.
/// Do not pass Celsius or extrapolate beyond the critical temperature.
/// The critical-temperature result is zero, including at the rounded `f32` bound.
/// Both float types compute in `f64` and round the final result.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `t` for a nonfinite or nonpositive
/// temperature, or [`Error::OutOfRange`] with name `t` outside the stated range.
/// Returns [`Error::NoValue`] if the rounded result is not finite.
///
/// # Examples
///
/// At 373.15 K the surface tension is within 5e-6 N/m of 0.05891 N/m.
///
/// ```
/// use ricemath_steam::surface_tension;
/// let sigma = surface_tension(373.15_f64)?;
/// assert!((sigma - 0.058_91).abs() <= 5e-6);
/// # Ok::<(), ricemath_steam::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::saturation_pressure`] covers the same temperature range. [`crate::viscosity()`] is
/// another transport property. See [Surface
/// tension](https://en.wikipedia.org/wiki/Surface_tension).
///
/// # See also
///
/// [`crate::saturation_pressure`] gives equilibrium pressure;
/// [`crate::viscosity()`] gives dynamic viscosity; [`crate::thermal_conductivity_background`]
/// gives heat transport without critical enhancement.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn surface_tension<T: Float>(t: T) -> Result<T, Error> {
    let t = crate::error::check(
        "t",
        t,
        273.15,
        CRITICAL_TEMPERATURE,
        false,
        "273.15 <= t <= 647.096 K",
    )?;
    let tau = (CRITICAL_TEMPERATURE - t) / CRITICAL_TEMPERATURE;
    let [scale, exponent, correction] = COEFFICIENTS;
    let sigma = if tau <= 0.0 {
        0.0
    } else {
        scale * libm::pow(tau, exponent) * (1.0 - correction * tau)
    };
    crate::error::value(sigma)
}
