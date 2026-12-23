//! The boundary between regions 2 and 3 of IAPWS-IF97 (the B23 equation).
//!
//! Row `B23-BOUNDARY`; validation routes and citations are in `spec/b23.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes). Units of IF97: p in `MPa`, t in K, rho in kg/m^3 (see `crate::State`).
//!
//! ```text
//! pub fn b23_pressure<T: Float>(t: T) -> Result<T, Error>
//! pub fn b23_temperature<T: Float>(p: T) -> Result<T, Error>
//! ```
//!
//! Input rules (checked first, in the order of the signature, with `crate::error::check(name, v,
//! lo, hi, zero_ok, range_text)`, which takes the argument in `T`, rounds the bounds to `T` and
//! returns the `f64` value): `b23_pressure`: `t` 623.15 <= t <= 863.15; `b23_temperature`: `p`
//! 16.5291643 <= p <= 100. Results go through `crate::state::from_gibbs` or `crate::error::value`
//! (NaN or infinite gives `Error::NoValue`).
//!
//! Compute in `f64` (convert each argument with `to_f64`) and round the results to `T` only at the
//! end (design point G2 of `PLAN.md`). Keep the order of operations below: the tolerance factors of
//! the fixture rows were measured for it with a float mirror (`tools/oracle/mirror.py`).
//!
//! ```text
//! b23_pressure:    p = (n3 * t + n2) * t + n1
//! b23_temperature: t = n4 + sqrt((p - n5) / n3)                 // sqrt = libm::sqrt
//! n1 = 0.348_051_856_289_69e3   n2 = -0.116_718_598_799_75e1   n3 = 0.101_929_700_393_26e-2
//! n4 = 0.572_544_598_627_46e3   n5 = 0.139_188_397_788_70e2
//! ```
//!
//! Write the pressure as `pub(crate) fn pressure(t: f64) -> f64` (no checks) and let `b23_pressure`
//! check `t` and call it (the row of `src/select.rs` calls `pressure`). The two equations are
//! inverses only to the rounding of the coefficients (about 1e-10).

use crate::error::{Error, check, value};
use crate::float::Float;

const N: [f64; 5] = [
    0.348_051_856_289_69e3,
    -0.116_718_598_799_75e1,
    0.101_929_700_393_26e-2,
    0.572_544_598_627_46e3,
    0.139_188_397_788_70e2,
];

/// B23 pressure in `MPa` at temperature `t` in K, for 623.15 <= t <= 863.15.
/// Use it to find the border between steam (region 2) and dense water (region 3) at a
/// temperature.
///
/// Evaluates the quadratic `(n3 * t + n2) * t + n1` in `f64`, then rounds to `T`.
///
/// # Usage
///
/// Use this to locate the region 2/3 boundary from temperature; use
/// [`crate::region_of`] to classify a state, or [`b23_temperature`] for the inverse.
/// Input `t` is in K, with `623.15 <= t <= 863.15`; output is in `MPa`.
/// This boundary differs from the liquid/vapor saturation line. Do not pass Celsius.
/// Both float types compute in `f64`; bounds are rounded to the input type.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `t` for nonfinite or nonpositive input,
/// [`Error::OutOfRange`] with name `t` outside the temperature range, or
/// [`Error::NoValue`] if the rounded result is not finite.
///
/// # Examples
///
/// At 700 K the pressure lies between 30 and 31 `MPa`.
/// ```
/// use ricemath_steam::b23_pressure;
/// let p = b23_pressure(700.0_f64)?;
/// assert!(p > 30.0 && p < 31.0);
/// # Ok::<(), ricemath_steam::Error>(())
/// ```
///
/// # How it fits
///
/// Call [`crate::region_of`] to classify a point with this line. [`b23_temperature`] gives the
/// same line from a pressure, and [`crate::saturation_pressure`] gives the boiling line that it
/// meets at 623.15 K. The line is a quadratic; see [Quadratic
/// function](https://en.wikipedia.org/wiki/Quadratic_function).
///
/// # See also
///
/// [`b23_temperature`] inverts this boundary; [`crate::saturation_pressure`] gives
/// liquid/vapor equilibrium pressure; [`crate::region_of`] classifies a point.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn b23_pressure<T: Float>(t: T) -> Result<T, Error> {
    let t = check("t", t, 623.15, 863.15, false, "623.15 <= t <= 863.15 K")?;
    value(pressure(t))
}

/// Evaluates the B23 pressure quadratic in `MPa` without checking `t` (K).
pub(crate) fn pressure(t: f64) -> f64 {
    (N[2] * t + N[1]) * t + N[0]
}

/// B23 temperature in K at pressure `p` in `MPa`, for 16.5291643 <= p <= 100.
/// Use it to find the border between steam (region 2) and dense water (region 3) at a
/// pressure.
///
/// Evaluates `n4 + sqrt((p - n5) / n3)` in `f64` using [`libm::sqrt`], then
/// rounds to `T`. The rounded coefficients limit agreement with the pressure inverse.
///
/// # Usage
///
/// Use this to locate the region 2/3 boundary from pressure; use
/// [`b23_pressure`] for the inverse or [`crate::region_of`] to classify a state.
/// Input `p` is in `MPa`, with `16.5291643 <= p <= 100`; output is in K.
/// Do not pass pressure in Pa or confuse B23 with the saturation line.
/// Both float types compute in `f64`; bounds are rounded to the input type.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `p` for nonfinite or nonpositive input,
/// [`Error::OutOfRange`] with name `p` outside the pressure range, or
/// [`Error::NoValue`] if the rounded result is not finite.
///
/// # Examples
///
/// At 30 `MPa` the temperature lies between 690 and 700 K.
/// ```
/// use ricemath_steam::b23_temperature;
/// let t = b23_temperature(30.0_f64)?;
/// assert!(t > 690.0 && t < 700.0);
/// # Ok::<(), ricemath_steam::Error>(())
/// ```
///
/// # How it fits
///
/// Call [`crate::region_of`] to classify a point with this line. [`b23_pressure`] gives the
/// same line from a temperature. The function inverts a quadratic equation with a square root;
/// see [Quadratic equation](https://en.wikipedia.org/wiki/Quadratic_equation).
///
/// # See also
///
/// [`b23_pressure`] inverts this boundary; [`crate::saturation_temperature`] gives
/// liquid/vapor equilibrium temperature; [`crate::region_of`] classifies a point.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn b23_temperature<T: Float>(p: T) -> Result<T, Error> {
    let p = check(
        "p",
        p,
        16.529_164_3,
        100.0,
        false,
        "16.5291643 <= p <= 100 MPa",
    )?;
    value(N[3] + libm::sqrt((p - N[4]) / N[2]))
}
