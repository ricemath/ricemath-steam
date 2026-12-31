//! The region of a point `(p, t)`, the state at `(p, t)` in any region but 3, and the saturated
//! liquid and vapor.
//!
//! The specification is in spec/select.yaml and the tests are in tests/select.rs.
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

use crate::error::{Error, check, value};
use crate::float::Float;
use crate::state::State;

pub use crate::steam_u::{
    PropField, UncertainState, quality_ph_propagate, quality_ph_u, quality_ps_propagate,
    quality_ps_u, saturated_liquid_propagate, saturated_liquid_u, saturated_vapor_propagate,
    saturated_vapor_u, state_ph_propagate, state_ph_u, state_ps_propagate, state_ps_u,
    state_pt_propagate, state_pt_u, thermal_coefficients_pt_propagate, thermal_coefficients_pt_u,
    wet_properties_px_propagate, wet_properties_px_u,
};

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
    let t = check("t", t, 273.15, 2273.15, false, "273.15 K <= t <= 2273.15 K")?;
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
pub(crate) fn region_at(p: f64, t: f64) -> Region {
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
/// Use it to find which IF97 zone holds a point, so that you can choose the right equation.
///
/// The saturation line divides regions 1 and 2 up to 623.15 K (`p` at least
/// `crate::region4::pressure` is region 1). From there to 863.15 K, `p` at least
/// `crate::b23::pressure` is region 3. Below 1073.15 K the rest is region 2, and from
/// 1073.15 K it is region 5. Pressure is in `MPa` and temperature is in K.
///
/// Range: `0 < p <= 100` `MPa` and `273.15 <= t <= 2273.15` K. When `t > 1073.15` K, `p`
/// must be at most 50 `MPa`.
///
/// # Usage
///
/// Use this to classify `0 < p <= 100` `MPa` and `273.15 <= t <= 2273.15` K;
/// when `t > 1073.15` K, `p <= 50` `MPa` is required. Pass kelvin, not Celsius.
/// Use [`state_pt`] for properties, or [`crate::region3()`] with a known density for region 3.
/// On the saturation line the liquid side wins; use [`saturated_vapor`] for vapor there.
/// Both types are compared in `f64`; `f32` rounding near a boundary can change the region.
/// Use `f64` when resolving points close to a boundary.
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
/// use ricemath_steam::region_of;
/// let region = region_of(3.0_f64, 300.0).unwrap();
/// assert_eq!(region, ricemath_steam::select::Region::One);
/// ```
///
/// # How it fits
///
/// [`state_pt`] calls it and then the function of the zone. The borders come from
/// [`crate::saturation_pressure`] and [`crate::b23_pressure`]. See [Phase
/// diagram](https://en.wikipedia.org/wiki/Phase_diagram).
///
/// # See also
///
/// [`state_pt`] returns properties; [`crate::region3()`] uses density for region 3;
/// [`saturated_vapor`] selects vapor at saturation.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the bounds are rounded to `T` once, the arguments go
/// to `f64` exactly, and the region is chosen in `f64` (the result is not a number).
pub fn region_of<T: Float>(p: T, t: T) -> Result<Region, Error> {
    let (p, t) = checked_pt(p, t)?;
    Ok(region_at(p, t))
}

/// The state at pressure `p` (`MPa`) and temperature `t` (K), outside region 3.
/// Use it first when you know the pressure and the temperature: it picks the zone for you.
///
/// The region comes from [`region_of`]. Regions 1, 2 and 5 are evaluated with
/// `crate::region1::eval`, `crate::region2::eval` and `crate::region5::eval` at the
/// `f64` values of `(p, t)`. Each field is rounded to `T` at the end.
///
/// Range: `0 < p <= 100` `MPa` and `273.15 <= t <= 2273.15` K, and `p <= 50` `MPa` when
/// `t > 1073.15` K. Region 3 has no `(p, t)` equation in this crate.
///
/// # Usage
///
/// Use this for automatic state selection at `0 < p <= 100` `MPa` and
/// `273.15 <= t <= 2273.15` K, with `p <= 50` `MPa` when `t > 1073.15` K.
/// Region 3 requires a density and [`crate::region3()`]; it cannot be evaluated here.
/// On the saturation line the liquid side wins; use [`saturated_vapor`] for vapor there.
/// Pass `MPa` and kelvin, not Pa and Celsius. Both types compute in `f64`, then round;
/// prefer `f64` near region boundaries because input rounding can change selection.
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
/// use ricemath_steam::state_pt;
/// let s = state_pt(3.0_f64, 300.0).unwrap();
/// assert!((s.h - 115.331_273).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// It calls [`region_of`] and then [`crate::region1()`], [`crate::region2()`] or
/// [`crate::region5()`]. Use [`crate::region3()`] for region 3. Its density can feed
/// [`crate::viscosity()`] and [`crate::thermal_conductivity_background`].
///
/// # See also
///
/// [`region_of`] returns only the region; [`crate::region3()`] evaluates from density;
/// [`saturated_liquid`] and [`saturated_vapor`] select equilibrium phases explicitly.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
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
/// Use it for the liquid side of boiling or condensing, from a temperature.
///
/// The pressure is `crate::region4::pressure` in `f64`, not rounded to `T` before the
/// state. The state is `crate::region1::eval` at that pressure and `t`. Pressure of the
/// result is in `MPa`.
///
/// Range: `273.15 <= t <= 623.15` K.
///
/// # Usage
///
/// Use this for the liquid state on the saturation line at
/// `273.15 <= t <= 623.15` K; returned pressure is in `MPa`.
/// Use [`saturated_vapor`] for the vapor phase or [`state_pt`] away from saturation.
/// Do not pass Celsius or extend this to the 647.096 K limit of the saturation curve:
/// states above 623.15 K require region 3 saturation, which is not supported here.
/// Both types compute in `f64` without rounding the intermediate saturation pressure.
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
/// use ricemath_steam::saturated_liquid;
/// let s = saturated_liquid(300.0_f64).unwrap();
/// assert!((s.h - 112.6).abs() < 1.0);
/// ```
///
/// # How it fits
///
/// [`saturated_vapor`] gives the steam side at the same temperature. It uses
/// [`crate::saturation_pressure`] and [`crate::region1()`]. See [Vapor-liquid
/// equilibrium](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium).
///
/// # See also
///
/// [`saturated_vapor`] gives the other phase; [`crate::saturation_pressure`] gives
/// only pressure; [`state_pt`] evaluates states from pressure and temperature.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn saturated_liquid<T: Float>(t: T) -> Result<State<T>, Error> {
    let t = check("t", t, 273.15, 623.15, false, "273.15 K <= t <= 623.15 K")?;
    crate::region1::eval(crate::region4::pressure(t), t)
}

/// The saturated vapor at temperature `t` (K).
/// Use it for the steam side of boiling or condensing, from a temperature.
///
/// The pressure is `crate::region4::pressure` in `f64`, not rounded to `T` before the
/// state. The state is `crate::region2::eval` at that pressure and `t`. Pressure of the
/// result is in `MPa`.
///
/// Range: `273.15 <= t <= 623.15` K.
///
/// # Usage
///
/// Use this for the vapor state on the saturation line at
/// `273.15 <= t <= 623.15` K; returned pressure is in `MPa`.
/// Use [`saturated_liquid`] for the liquid phase or [`state_pt`] away from saturation.
/// Do not pass Celsius or extend this to the 647.096 K limit of the saturation curve:
/// states above 623.15 K require region 3 saturation, which is not supported here.
/// Both types compute in `f64` without rounding the intermediate saturation pressure.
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
/// use ricemath_steam::saturated_vapor;
/// let s = saturated_vapor(300.0_f64).unwrap();
/// assert!((s.h - 2549.9).abs() < 1.0);
/// ```
///
/// # How it fits
///
/// [`saturated_liquid`] gives the liquid side at the same temperature. It uses
/// [`crate::saturation_pressure`] and [`crate::region2()`]. See [Vapor-liquid
/// equilibrium](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium).
///
/// # See also
///
/// [`saturated_liquid`] gives the other phase; [`crate::saturation_pressure`] gives
/// only pressure; [`state_pt`] evaluates states from pressure and temperature.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn saturated_vapor<T: Float>(t: T) -> Result<State<T>, Error> {
    let t = check("t", t, 273.15, 623.15, false, "273.15 K <= t <= 623.15 K")?;
    crate::region2::eval(crate::region4::pressure(t), t)
}

/// State from pressure (`MPa`) and enthalpy (kJ/kg), in regions 1 and 2.
/// Use it to find a state when you know the pressure and the enthalpy.
///
/// Bisects in `f64` to adjacent temperatures, returning the lower end.
/// Range: `0 < p <= 100`, `273.15 <= t <= 1073.15` K; excludes region 3 and two-phase states.
///
/// # Usage
///
/// Use this when pressure (`MPa`) and enthalpy (kJ/kg) are known.
/// Use [`state_pt`] when the temperature is known.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid pressure or nonfinite enthalpy, in argument order.
/// [`Error::OutOfRange`] for pressure above 100 or enthalpy outside the supported regions.
/// [`Error::NoValue`] if a computed state is not finite in the output type.
///
/// # Examples
///
/// ```
/// let a = ricemath_steam::region1(3.0_f64, 300.0).unwrap();
/// let b = ricemath_steam::select::state_ph(a.p, a.h).unwrap();
/// assert!((b.t - a.t).abs() < 1e-9);
/// ```
///
/// # How it fits
///
/// It finds the temperature by [bisection](https://en.wikipedia.org/wiki/Bisection_method) on
/// [`crate::region1()`] or [`crate::region2()`]. [`state_ps`] starts from entropy, and
/// [`state_pt`] starts from temperature.
///
/// # See also
///
/// [`state_ps`] starts from entropy; [`state_pt`] starts from temperature.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn state_ph<T: Float>(p: T, h: T) -> Result<State<T>, Error> {
    inverse_state(p, h, "h")
}

/// State from pressure (`MPa`) and entropy (kJ/(kg K)); same range and method as [`state_ph`].
/// Use it to find a state when you know the pressure and the entropy.
///
/// # Usage
///
/// Use this when pressure (`MPa`) and entropy (kJ/(kg K)) are known.
/// Use [`state_pt`] when the temperature is known.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid pressure or nonfinite entropy, in argument order.
/// [`Error::OutOfRange`] for pressure above 100 or entropy outside the supported regions.
/// [`Error::NoValue`] if a computed state is not finite in the output type.
///
/// # Examples
///
/// ```
/// let a = ricemath_steam::region2(1.0_f64, 700.0).unwrap();
/// let b = ricemath_steam::select::state_ps(a.p, a.s).unwrap();
/// assert!((b.t - a.t).abs() < 1e-9);
/// ```
///
/// # How it fits
///
/// It finds the temperature by [bisection](https://en.wikipedia.org/wiki/Bisection_method) on
/// [`crate::region1()`] or [`crate::region2()`]. [`state_ph`] starts from enthalpy, and
/// [`state_pt`] starts from temperature.
///
/// # See also
///
/// [`state_ph`] starts from enthalpy; [`state_pt`] starts from temperature.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn state_ps<T: Float>(p: T, s: T) -> Result<State<T>, Error> {
    inverse_state(p, s, "s")
}

fn inverse_state<T: Float>(p: T, x: T, name: &'static str) -> Result<State<T>, Error> {
    let p = check("p", p, 0.0, 100.0, false, "p <= 100 MPa")?;
    let x = x.to_f64();
    if !x.is_finite() {
        return Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        });
    }
    let low_pressure = p <= crate::region4::pressure(623.15);
    let (liquid_end, vapor_start) = if low_pressure {
        if p < crate::region4::pressure(273.15) {
            (0.0, 273.15)
        } else {
            let ts = crate::region4::saturation_temperature(p)?;
            (ts, ts)
        }
    } else {
        (623.15, crate::b23::b23_temperature(p)?)
    };
    let property = |st: State<f64>| if name == "h" { st.h } else { st.s };
    let liquid = |t| crate::region1::eval::<f64>(p, t).map(property);
    let vapor = |t| crate::region2::eval::<f64>(p, t).map(property);
    let (mut lo, mut hi, one) = if liquid_end >= 273.15 && x <= liquid(liquid_end)? {
        (273.15, liquid_end, true)
    } else if x >= vapor(vapor_start)? {
        (vapor_start, 1073.15, false)
    } else {
        return Err(Error::OutOfRange {
            name,
            reason: if low_pressure {
                "two-phase"
            } else {
                "region 3"
            },
        });
    };
    let value = |t| if one { liquid(t) } else { vapor(t) };
    if x < value(lo)? || x > value(hi)? {
        return Err(Error::OutOfRange {
            name,
            reason: "273.15 K <= t <= 1073.15 K",
        });
    }
    for _ in 0..200 {
        let mid = lo + (hi - lo) * 0.5;
        if mid <= lo || mid >= hi {
            break;
        }
        if value(mid)? <= x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    if one {
        crate::region1::eval(p, lo)
    } else {
        crate::region2::eval(p, lo)
    }
}

/// Isobaric expansion (1/K), isothermal compressibility (1/MPa), and the
/// Joule–Thomson coefficient (K/MPa), in that order, for regions 1 and 2.
/// Use it to find how water or steam expands, compresses and cools when it is throttled.
///
/// # Usage
///
/// Supply pressure `p` in `MPa` and temperature `t` in K. The phase is selected
/// as in [`state_pt`]. Both float types compute in `f64` and round at the end.
/// The Gibbs derivatives give `alpha = (1 - tau g_pitau / g_pi) / t`,
/// `kappa = -(pi g_pipi / g_pi) / p`, and `mu = 1000 v (t alpha - 1) / cp`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive inputs, checked `p` first;
/// [`Error::OutOfRange`] for inputs outside [`state_pt`]'s bounds, for region 3
/// (name `"p"`), or for region 5 (name `"t"`). [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// let [alpha, kappa, mu] =
///     ricemath_steam::select::thermal_coefficients_pt(0.1_f64, 300.0).unwrap();
/// assert!(alpha > 0.0 && kappa > 0.0 && mu.is_finite());
/// ```
///
/// # How it fits
///
/// [`state_pt`] gives the state. The three values are the [thermal
/// expansion](https://en.wikipedia.org/wiki/Thermal_expansion) coefficient, the
/// [compressibility](https://en.wikipedia.org/wiki/Compressibility) and the [Joule-Thomson
/// coefficient](https://en.wikipedia.org/wiki/Joule%E2%80%93Thomson_effect).
/// [`crate::region5::region5_thermal_coefficients`] covers region 5.
///
/// # See also
///
/// [`state_pt`] returns the state; [`region_of`] identifies the IF97 region.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn thermal_coefficients_pt<T: Float>(p: T, t: T) -> Result<[T; 3], Error> {
    let (p, t) = checked_pt(p, t)?;
    let (pi, tau, g) = match region_at(p, t) {
        Region::One => crate::region1::gibbs(p, t),
        Region::Two => crate::region2::gibbs(p, t),
        Region::Three => {
            return Err(Error::OutOfRange {
                name: "p",
                reason: "region 3 needs the density",
            });
        }
        Region::Five => {
            return Err(Error::OutOfRange {
                name: "t",
                reason: "thermal coefficients require region 1 or 2",
            });
        }
    };
    let alpha = (1.0 - tau * g.5 / g.1) / t;
    let kappa = -(pi * g.2 / g.1) / p;
    let v = (crate::state::R * t) * (pi * g.1) / (p * 1000.0);
    let cp = -(crate::state::R * ((tau * tau) * g.4));
    let mu = 1000.0 * v * (t * alpha - 1.0) / cp;
    Ok([value(alpha)?, value(kappa)?, value(mu)?])
}

fn wet_pressure<T: Float>(p: T) -> Result<f64, Error> {
    check(
        "p",
        p,
        crate::region4::pressure(273.15),
        crate::region4::pressure(623.15),
        false,
        "saturation pressure at 273.15 K <= p <= saturation pressure at 623.15 K",
    )
}

pub(crate) fn wet_phases(p: f64) -> Result<(State<f64>, State<f64>), Error> {
    // The public inverse rounds its minimum pressure upward; invert the small gap here.
    let t = if p < 0.000_611_213 {
        let (mut lo, mut hi) = (273.0, 274.0);
        for _ in 0..50 {
            let mid = lo + (hi - lo) * 0.5;
            if crate::region4::pressure(mid) < p {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo + (hi - lo) * 0.5
    } else {
        crate::region4::saturation_temperature(p)?
    };
    Ok((crate::region1::eval(p, t)?, crate::region2::eval(p, t)?))
}

fn wet_argument<T: Float>(name: &'static str, y: T) -> Result<f64, Error> {
    let y = y.to_f64();
    if !y.is_finite() {
        return Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        });
    }
    Ok(y)
}

/// Tolerance, in `f64` ulp of the larger bound, at the two ends of the wet range.
const WET_END_ULPS: f64 = 64.0;

fn wet_quality<T: Float>(p: T, y: T, entropy: bool) -> Result<T, Error> {
    let p = wet_pressure(p)?;
    let name = if entropy { "s" } else { "h" };
    let y = wet_argument(name, y)?;
    let (liquid, vapor) = wet_phases(p)?;
    let (lo, hi) = if entropy {
        (liquid.s, vapor.s)
    } else {
        (liquid.h, vapor.h)
    };
    // A saturated state from a temperature recomputes `p`, so its value can lie some ulp
    // outside the bounds at this `p`; accept that tolerance and clamp the quality below.
    let tol = WET_END_ULPS * f64::EPSILON * lo.abs().max(hi.abs());
    if y < T::from_f64(lo).to_f64() - tol || y > T::from_f64(hi).to_f64() + tol {
        return Err(Error::OutOfRange {
            name,
            reason: "between saturated liquid and vapor",
        });
    }
    value(((y - lo) / (hi - lo)).clamp(0.0, 1.0))
}

/// Vapor mass fraction from pressure (`MPa`) and enthalpy (kJ/kg).
/// Use it to find how much of a wet mix is steam, when you know the pressure and the
/// enthalpy.
/// # Usage
/// Use within the saturation dome from 273.15 K through 623.15 K.
/// Computes `(h - h_liquid) / (h_vapor - h_liquid)` in `f64`, then rounds.
/// Bounds round to the input type; accepted rounded endpoints give quality in `[0, 1]`.
/// # Errors
/// [`Error::InvalidInput`] for nonfinite inputs or nonpositive pressure, checked first.
/// [`Error::OutOfRange`] names `p` outside the saturation range, or `h` outside the dome.
/// # Examples
/// ```
/// use ricemath_steam::select::{quality_ph, wet_properties_px};
/// let h = wet_properties_px(1.0_f64, 0.5).unwrap()[2];
/// assert!((quality_ph(1.0, h).unwrap() - 0.5).abs() < 1e-9);
/// ```
/// # How it fits
/// [`wet_properties_px`] runs the other way, from quality to properties. [`quality_ps`] starts
/// from entropy. See [Vapor quality](https://en.wikipedia.org/wiki/Vapor_quality).
/// # See also
/// [`quality_ps`], [`wet_properties_px`], [`state_ph`].
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn quality_ph<T: Float>(p: T, h: T) -> Result<T, Error> {
    wet_quality(p, h, false)
}

/// Vapor mass fraction from pressure (`MPa`) and entropy (kJ/(kg K)).
/// Use it to find how much of a wet mix is steam, when you know the pressure and the
/// entropy.
/// # Usage
/// Use within the saturation dome from 273.15 K through 623.15 K.
/// Computes `(s - s_liquid) / (s_vapor - s_liquid)` in `f64`, then rounds.
/// Bounds round to the input type; accepted rounded endpoints give quality in `[0, 1]`.
/// # Errors
/// [`Error::InvalidInput`] for nonfinite inputs or nonpositive pressure, checked first.
/// [`Error::OutOfRange`] names `p` outside the saturation range, or `s` outside the dome.
/// # Examples
/// ```
/// use ricemath_steam::select::{quality_ps, wet_properties_px};
/// let s = wet_properties_px(1.0_f64, 0.5).unwrap()[3];
/// assert!((quality_ps(1.0, s).unwrap() - 0.5).abs() < 1e-9);
/// ```
/// # How it fits
/// [`wet_properties_px`] runs the other way, from quality to properties. [`quality_ph`] starts
/// from enthalpy. See [Vapor quality](https://en.wikipedia.org/wiki/Vapor_quality).
/// # See also
/// [`quality_ph`], [`wet_properties_px`], [`state_ps`].
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn quality_ps<T: Float>(p: T, s: T) -> Result<T, Error> {
    wet_quality(p, s, true)
}

/// Mixture `[v, u, h, s]` from pressure (`MPa`) and vapor mass fraction.
/// Use it to find the volume, energy, enthalpy and entropy of a wet mix of liquid and
/// steam.
/// # Usage
/// Use `0 <= x <= 1` and saturation pressures from 273.15 K through 623.15 K.
/// Units are m³/kg, kJ/kg, kJ/kg and kJ/(kg K), respectively.
/// Each property is `liquid + x (vapor - liquid)` in `f64`, rounded at the end.
/// # Errors
/// [`Error::InvalidInput`] for nonfinite inputs or nonpositive pressure, checked first.
/// [`Error::OutOfRange`] names `p` outside the saturation range or `x` outside `[0, 1]`.
/// [`Error::NoValue`] if a result is nonfinite in the output type.
/// # Examples
/// ```
/// let [v, u, h, s] = ricemath_steam::select::wet_properties_px(1.0_f64, 0.5).unwrap();
/// assert!(v > 0.0 && h > u && s > 0.0);
/// ```
/// # How it fits
/// It mixes [`saturated_liquid`] and [`saturated_vapor`] by the steam fraction `x`.
/// [`quality_ph`] and [`quality_ps`] find `x` from enthalpy or entropy. See [Vapor
/// quality](https://en.wikipedia.org/wiki/Vapor_quality).
/// # See also
/// [`quality_ph`], [`quality_ps`], [`saturated_liquid`], [`saturated_vapor`].
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn wet_properties_px<T: Float>(p: T, x: T) -> Result<[T; 4], Error> {
    let p = wet_pressure(p)?;
    let x = wet_argument("x", x)?;
    if !(0.0..=1.0).contains(&x) {
        return Err(Error::OutOfRange {
            name: "x",
            reason: "0 <= x <= 1",
        });
    }
    let (a, b) = wet_phases(p)?;
    let mix = |lo, hi| value(if x >= 1.0 { hi } else { lo + x * (hi - lo) });
    Ok([
        mix(a.v, b.v)?,
        mix(a.u, b.u)?,
        mix(a.h, b.h)?,
        mix(a.s, b.s)?,
    ])
}

#[rustfmt::skip]
#[path = "generated/select.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::wet_phases;
    use crate::Error;

    /// `wet_phases` at exactly 0.000611213 `MPa`: the temperature is the saturation temperature.
    #[test]
    fn wet_phases_at_the_gap_limit_take_the_inverse_temperature() -> Result<(), Error> {
        let p = 0.000_611_213;
        let ts: f64 = crate::region4::saturation_temperature(p)?;
        let (liquid, vapor) = wet_phases(p)?;
        assert_eq!(liquid.t.to_bits(), ts.to_bits());
        assert_eq!(vapor.t.to_bits(), ts.to_bits());
        Ok(())
    }

    /// `wet_phases` in the gap, `p` exactly the pressure of a temperature `m`: the result is not above `m`.
    #[test]
    fn wet_phases_gap_temperature_not_above_an_exact_pressure_point() -> Result<(), Error> {
        let mut m: f64 = 273.15;
        let mut count = 0;
        for _ in 0..4000 {
            m = f64::from_bits(m.to_bits() - 1);
            let p: f64 = crate::region4::pressure(m);
            if p >= 0.000_611_213 {
                continue;
            }
            count += 1;
            let (liquid, _) = wet_phases(p)?;
            assert!(liquid.t <= m, "m = {m:e}, t = {:e}", liquid.t);
        }
        assert!(count > 0);
        Ok(())
    }

    /// `state_ph` at exactly the pressure of 273.15 K accepts the liquid at 273.15 K.
    #[test]
    fn state_ph_at_the_lowest_saturation_pressure() -> Result<(), Error> {
        let p: f64 = crate::region4::pressure(273.15);
        let ts: f64 = crate::region4::saturation_temperature(p)?;
        assert!(ts >= 273.15);
        let h = crate::region1::eval::<f64>(p, 273.15)?.h;
        let st = super::state_ph(p, h)?;
        assert!((st.t - 273.15).abs() < 1e-9);
        Ok(())
    }

    /// `quality_ph` and `quality_ps` accept `y` exactly at each end of the tolerance band.
    #[test]
    fn wet_quality_accepts_the_exact_tolerance_limits() -> Result<(), Error> {
        for p in [0.01_f64, 1.0, 10.0] {
            let (liquid, vapor) = wet_phases(p)?;
            for (lo, hi, entropy) in [(liquid.h, vapor.h, false), (liquid.s, vapor.s, true)] {
                let tol = super::WET_END_ULPS * f64::EPSILON * lo.abs().max(hi.abs());
                let low = super::wet_quality(p, lo - tol, entropy)?;
                assert_eq!(low.to_bits(), 0.0_f64.to_bits());
                let high = super::wet_quality(p, hi + tol, entropy)?;
                assert_eq!(high.to_bits(), 1.0_f64.to_bits());
            }
        }
        Ok(())
    }
}
