//! The region of a point `(p, t)`, the state at `(p, t)` in any region but 3, and the saturated
//! liquid and vapor.
//!
//! Status: implemented. Spec: `spec/select.yaml`; tests: `tests/select.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes). Units of IF97: p in `MPa`, t in K, rho in kg/m^3 (see `crate::State`).
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! #[non_exhaustive]
//! pub enum Region { One, Two, Three, Five }          // with a doc line for each variant
//! pub fn region_of<T: Float>(p: T, t: T) -> Result<Region, Error>
//! pub fn state_pt<T: Float>(p: T, t: T) -> Result<State<T>, Error>
//! pub fn saturated_liquid<T: Float>(t: T) -> Result<State<T>, Error>
//! pub fn saturated_vapor<T: Float>(t: T) -> Result<State<T>, Error>
//! ```
//!
//! Input rules: `region_of` and `state_pt`: `p` 0 < p <= 100, `t` 273.15 <= t <= 2273.15; when `t >
//! 1073.15` and `p > 50`: `Error::OutOfRange` with name `"p"`. `state_pt` in region 3:
//! `Error::OutOfRange` with name `"p"` (region 3 needs the density: `region3`). Saturated states:
//! `t` 273.15 <= t <= 623.15.
//!
//! Method (all in `f64` on the `f64` values of the arguments):
//!
//! ```text
//! region_of: t <= 623.15: One if p >= crate::region4::pressure(t) else Two
//!            t <= 863.15 and p >= crate::b23::pressure(t): Three
//!            t < 1073.15: Two;  else Five
//!            (compare the f64 value of t with the f64 literals 623.15, 863.15 and 1073.15;
//!            1073.15 is strict because that f64 literal is above the exact decimal)
//! state_pt:  crate::region1::eval / crate::region2::eval / crate::region5::eval at the f64
//!            values of (p, t), by region_of
//! saturated_liquid: crate::region1::eval::<T>(crate::region4::pressure(t), t)
//! saturated_vapor:  crate::region2::eval::<T>(crate::region4::pressure(t), t)
//! ```
//!
//! The fixture rows of `region_of` keep a distance of 1e-4 (relative) from each boundary.

use crate::error::{Error, check};
use crate::float::Float;
use crate::state::State;

/// The IAPWS-IF97 region of a pressure and a temperature.
///
/// Region 4 is the saturation line, not a state region, so it is not a variant. Region 3
/// is reported by [`region_of`] and rejected by [`state_pt`], which has no density.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Region {
    /// Liquid water: `t` up to 623.15 K and `p` at least the saturation pressure.
    One,
    /// Steam on the vapor side of the saturation line and of the B23 boundary, below 1073.15 K.
    Two,
    /// States between the B23 boundary and 100 `MPa`, from 623.15 K to 863.15 K.
    Three,
    /// High-temperature steam at 1073.15 K and above, with `p` at most 50 `MPa`.
    Five,
}

/// Checks `(p, t)` for [`region_of`] and [`state_pt`].
///
/// `p` then `t`, then the region 5 pressure limit. Above 1073.15 K a pressure above 50
/// `MPa` is out of range. The comparison uses the `f64` value of each argument.
fn checked_pt<T: Float>(p: T, t: T) -> Result<(f64, f64), Error> {
    let p = check("p", p, 0.0, 100.0, false, "p <= 100 MPa")?;
    let t = check(
        "t",
        t,
        273.15,
        2273.15,
        false,
        "273.15 K <= t <= 2273.15 K",
    )?;
    if t > 1073.15 && p > 50.0 {
        return Err(Error::OutOfRange {
            name: "p",
            reason: "p <= 50 MPa when t > 1073.15 K",
        });
    }
    Ok((p, t))
}

/// The region at already checked `(p, t)`, both in `f64`.
///
/// The `f64` literal 1073.15 is about 9e-14 above the exact decimal. The fixture oracle
/// compares with that decimal, so `t == 1073.15` is region 5. The literals 623.15 and
/// 863.15 round the other way, and `<=` matches the oracle there.
fn region_at(p: f64, t: f64) -> Region {
    if t <= 623.15 {
        if p >= crate::region4::pressure(t) {
            Region::One
        } else {
            Region::Two
        }
    } else if t <= 863.15 && p >= crate::b23::pressure(t) {
        Region::Three
    } else if t < 1073.15 {
        Region::Two
    } else {
        Region::Five
    }
}

/// The IAPWS-IF97 region of the point `(p, t)`.
///
/// The saturation line divides regions 1 and 2 up to 623.15 K (`p` at least
/// [`crate::region4::pressure`] is region 1). From there to 863.15 K, `p` at least
/// [`crate::b23::pressure`] is region 3. Below 1073.15 K the rest is region 2, and from
/// 1073.15 K it is region 5. Pressure is in `MPa` and temperature is in K.
///
/// Range: `0 < p <= 100` `MPa` and `273.15 <= t <= 2273.15` K. When `t > 1073.15` K, `p`
/// must be at most 50 `MPa`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `p`, then `t`, is NaN, infinite or not greater than 0.
/// [`Error::OutOfRange`] when an argument is outside the range above. The region 5
/// pressure limit is reported on `p`.
///
/// # Examples
///
/// At 3 `MPa` and 300 K the point is liquid water.
///
/// ```
/// let region = ricemath_steam::select::region_of(3.0_f64, 300.0).unwrap();
/// assert_eq!(region, ricemath_steam::select::Region::One);
/// ```
pub fn region_of<T: Float>(p: T, t: T) -> Result<Region, Error> {
    let (p, t) = checked_pt(p, t)?;
    Ok(region_at(p, t))
}

/// The state at pressure `p` (`MPa`) and temperature `t` (K), outside region 3.
///
/// The region comes from [`region_of`]. Regions 1, 2 and 5 are evaluated with
/// [`crate::region1::eval`], [`crate::region2::eval`] and [`crate::region5::eval`] at the
/// `f64` values of `(p, t)`. Each field is rounded to `T` at the end.
///
/// Range: `0 < p <= 100` `MPa` and `273.15 <= t <= 2273.15` K, and `p <= 50` `MPa` when
/// `t > 1073.15` K. Region 3 has no `(p, t)` equation in this crate.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `p`, then `t`, is NaN, infinite or not greater than 0.
/// [`Error::OutOfRange`] when an argument is outside the range, or when the point is in
/// region 3 (the name is `p`, because that region needs the density). [`Error::NoValue`]
/// when a result is not finite in `T`.
///
/// # Examples
///
/// At 3 `MPa` and 300 K the enthalpy is the region 1 value, in kJ/kg.
///
/// ```
/// let s = ricemath_steam::select::state_pt(3.0_f64, 300.0).unwrap();
/// assert!((s.h - 115.331_273).abs() < 1e-6);
/// ```
pub fn state_pt<T: Float>(p: T, t: T) -> Result<State<T>, Error> {
    let (p, t) = checked_pt(p, t)?;
    match region_at(p, t) {
        Region::One => crate::region1::eval(p, t),
        Region::Two => crate::region2::eval(p, t),
        Region::Three => Err(Error::OutOfRange {
            name: "p",
            reason: "region 3 needs the density",
        }),
        Region::Five => crate::region5::eval(p, t),
    }
}

/// The saturated liquid at temperature `t` (K).
///
/// The pressure is [`crate::region4::pressure`] in `f64`, not rounded to `T` before the
/// state. The state is [`crate::region1::eval`] at that pressure and `t`. Pressure of the
/// result is in `MPa`.
///
/// Range: `273.15 <= t <= 623.15` K.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `t` is NaN, infinite or not greater than 0.
/// [`Error::OutOfRange`] when `t` is outside the range. [`Error::NoValue`] when a result
/// is not finite in `T`.
///
/// # Examples
///
/// At 300 K the liquid enthalpy is about 112.6 kJ/kg.
///
/// ```
/// let s = ricemath_steam::select::saturated_liquid(300.0_f64).unwrap();
/// assert!((s.h - 112.6).abs() < 1.0);
/// ```
pub fn saturated_liquid<T: Float>(t: T) -> Result<State<T>, Error> {
    let t = check("t", t, 273.15, 623.15, false, "273.15 K <= t <= 623.15 K")?;
    crate::region1::eval(crate::region4::pressure(t), t)
}

/// The saturated vapor at temperature `t` (K).
///
/// The pressure is [`crate::region4::pressure`] in `f64`, not rounded to `T` before the
/// state. The state is [`crate::region2::eval`] at that pressure and `t`. Pressure of the
/// result is in `MPa`.
///
/// Range: `273.15 <= t <= 623.15` K.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `t` is NaN, infinite or not greater than 0.
/// [`Error::OutOfRange`] when `t` is outside the range. [`Error::NoValue`] when a result
/// is not finite in `T`.
///
/// # Examples
///
/// At 300 K the vapor enthalpy is about 2549.9 kJ/kg.
///
/// ```
/// let s = ricemath_steam::select::saturated_vapor(300.0_f64).unwrap();
/// assert!((s.h - 2549.9).abs() < 1.0);
/// ```
pub fn saturated_vapor<T: Float>(t: T) -> Result<State<T>, Error> {
    let t = check("t", t, 273.15, 623.15, false, "273.15 K <= t <= 623.15 K")?;
    crate::region2::eval(crate::region4::pressure(t), t)
}
