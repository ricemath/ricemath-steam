//! Region 3 of IAPWS-IF97: water near the critical point, by density and temperature.
//!
//! The specification is in spec/region3.yaml and the tests are in tests/region3.rs.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes). Units of IF97: p in `MPa`, t in K, rho in kg/m^3 (see `crate::State`).
//!
//! ```text
//! pub fn region3<T: Float>(rho: T, t: T) -> Result<State<T>, Error>
//! pub fn region3_pt<T: Float>(p: T, t: T) -> Result<State<T>, Error>
//! pub fn saturated_liquid_region3<T: Float>(t: T) -> Result<State<T>, Error>
//! pub fn saturated_vapor_region3<T: Float>(t: T) -> Result<State<T>, Error>
//! ```
//!
//! The extra functions have their own specs: `region3_pt` in `spec/region3_pt.yaml`, and the
//! two saturated states in `spec/saturation_region3.yaml`.
//!
//! The result holds the pressure `p` that the equation gives; `rho` and `t` are the arguments.
//!
//! Input rules (checked first, in the order of the signature, with `crate::error::check(name, v,
//! lo, hi, zero_ok, range_text)`, which takes the argument in `T`, rounds the bounds to `T` and
//! returns the `f64` value): `rho`: finite and > 0 (no upper bound); `t`: 623.15 <= t <= 863.15.
//! The boundaries of region 3 (B23, 100 `MPa`) and the two-phase part below the critical temperature
//! are not checked. Results go through `crate::state::from_gibbs` or `crate::error::value` (NaN or
//! infinite gives `Error::NoValue`).
//!
//! Compute in `f64` (convert each argument with `to_f64`) and round the results to `T` only at the
//! end (design point G2 of `PLAN.md`). Keep the order of operations below: the tolerance factors of
//! the fixture rows were measured for it with a float mirror (`tools/oracle/mirror.py`).
//!
//! The Helmholtz function `phi = n1 ln(delta) + sum n delta^I tau^J`, `delta = rho / 322`, `tau =
//! 647.096 / t`. The state is not made by `from_gibbs`; write it in this module:
//!
//! ```text
//! d = crate::series::series(&TABLE, delta, tau)
//! f = n1 * ln(delta) + d.f;  fd = n1 / delta + d.fx;  fdd = d.fxx - n1 / (delta * delta)
//! ft = d.fy;  ftt = d.fyy;  fdt = d.fxy;  rt = R * t;  tt = tau * tau   (R = crate::state::R)
//! b = delta * fd - delta * tau * fdt;   c = 2.0 * delta * fd + delta * delta * fdd
//! p = rho * rt * (delta * fd) / 1000.0;   v = 1.0 / rho
//! u = rt * (tau * ft);   h = rt * (tau * ft + delta * fd);   s = R * (tau * ft - f)
//! cp = R * (b * b / c - tt * ftt);   cv = -(R * (tt * ftt))
//! w = sqrt(1000.0 * rt * (c - b * b / (tt * ftt)))          // sqrt = libm::sqrt
//! ```
//!
//! `n1 = 0.106_580_700_285_13e1`; the terms `(I, J, n)`, sorted by `I` (39 terms):
//!
//! ```text
//! (0, 0, -0.157_328_452_902_39e2),
//! (0, 1, 0.209_443_969_743_07e2),
//! (0, 2, -0.768_677_078_787_16e1),
//! (0, 7, 0.261_859_477_879_54e1),
//! (0, 10, -0.280_807_811_486_20e1),
//! (0, 12, 0.120_533_696_965_17e1),
//! (0, 23, -0.845_668_128_125_02e-2),
//! (1, 2, -0.126_543_154_777_14e1),
//! (1, 6, -0.115_244_078_066_81e1),
//! (1, 15, 0.885_210_439_843_18),
//! (1, 17, -0.642_077_651_816_07),
//! (2, 0, 0.384_934_601_866_71),
//! (2, 2, -0.852_147_088_242_06),
//! (2, 6, 0.489_722_815_418_77e1),
//! (2, 7, -0.305_026_172_569_65e1),
//! (2, 22, 0.394_205_368_791_54e-1),
//! (2, 26, 0.125_584_084_243_08),
//! (3, 0, -0.279_993_296_987_10),
//! (3, 2, 0.138_997_995_694_60e1),
//! (3, 4, -0.201_899_150_235_70e1),
//! (3, 16, -0.821_476_371_739_63e-2),
//! (3, 26, -0.475_960_357_349_23),
//! (4, 0, 0.439_840_744_735_00e-1),
//! (4, 2, -0.444_764_354_287_39),
//! (4, 4, 0.905_720_707_197_33),
//! (4, 26, 0.705_224_500_879_67),
//! (5, 1, 0.107_705_126_263_32),
//! (5, 3, -0.329_136_232_589_54),
//! (5, 26, -0.508_710_620_411_58),
//! (6, 0, -0.221_754_008_730_96e-1),
//! (6, 2, 0.942_607_516_650_92e-1),
//! (6, 26, 0.164_362_784_479_61),
//! (7, 2, -0.135_033_722_413_48e-1),
//! (8, 26, -0.148_343_453_524_72e-1),
//! (9, 2, 0.579_229_536_280_84e-3),
//! (9, 26, 0.323_089_047_037_11e-2),
//! (10, 0, 0.809_648_029_962_15e-4),
//! (10, 1, -0.165_576_797_950_37e-3),
//! (11, 26, -0.449_238_990_618_15e-4),
//! ```
//!
//! The coefficients were typed by the seed author from memory; the generator checks them against
//! the verification values of the release (route T of the fixtures).
//!
//! `region3` checks its arguments and calls `eval`. `eval` has no checks (design point G5).

use crate::error::{Error, check, value};
use crate::float::Float;
use crate::series::{Term, series};
use crate::state::{R, State};

/// Leading coefficient `n1` of `ln(delta)` in the region 3 Helmholtz function.
pub(crate) const N1: f64 = 0.106_580_700_285_13e1;

/// The terms `(I, J, n)` of the region 3 Helmholtz function, sorted by `I` (39 terms).
pub(crate) const TABLE: [Term; 39] = [
    (0, 0, -0.157_328_452_902_39e2),
    (0, 1, 0.209_443_969_743_07e2),
    (0, 2, -0.768_677_078_787_16e1),
    (0, 7, 0.261_859_477_879_54e1),
    (0, 10, -0.280_807_811_486_20e1),
    (0, 12, 0.120_533_696_965_17e1),
    (0, 23, -0.845_668_128_125_02e-2),
    (1, 2, -0.126_543_154_777_14e1),
    (1, 6, -0.115_244_078_066_81e1),
    (1, 15, 0.885_210_439_843_18),
    (1, 17, -0.642_077_651_816_07),
    (2, 0, 0.384_934_601_866_71),
    (2, 2, -0.852_147_088_242_06),
    (2, 6, 0.489_722_815_418_77e1),
    (2, 7, -0.305_026_172_569_65e1),
    (2, 22, 0.394_205_368_791_54e-1),
    (2, 26, 0.125_584_084_243_08),
    (3, 0, -0.279_993_296_987_10),
    (3, 2, 0.138_997_995_694_60e1),
    (3, 4, -0.201_899_150_235_70e1),
    (3, 16, -0.821_476_371_739_63e-2),
    (3, 26, -0.475_960_357_349_23),
    (4, 0, 0.439_840_744_735_00e-1),
    (4, 2, -0.444_764_354_287_39),
    (4, 4, 0.905_720_707_197_33),
    (4, 26, 0.705_224_500_879_67),
    (5, 1, 0.107_705_126_263_32),
    (5, 3, -0.329_136_232_589_54),
    (5, 26, -0.508_710_620_411_58),
    (6, 0, -0.221_754_008_730_96e-1),
    (6, 2, 0.942_607_516_650_92e-1),
    (6, 26, 0.164_362_784_479_61),
    (7, 2, -0.135_033_722_413_48e-1),
    (8, 26, -0.148_343_453_524_72e-1),
    (9, 2, 0.579_229_536_280_84e-3),
    (9, 26, 0.323_089_047_037_11e-2),
    (10, 0, 0.809_648_029_962_15e-4),
    (10, 1, -0.165_576_797_950_37e-3),
    (11, 26, -0.449_238_990_618_15e-4),
];

/// The state of water in region 3 of IAPWS-IF97 at density `rho` (kg/m^3) and temperature `t`
/// (K), from the Helmholtz function `phi = n1 ln(delta) + sum n delta^I tau^J` with
/// `delta = rho / 322` and `tau = 647.096 / t`.
/// Use it to find all the properties of dense water near the critical point from a density
/// and a temperature.
///
/// The pressure `p` (`MPa`) is the pressure the equation gives. `rho` and `t` in the result are
/// the arguments. Range: `rho > 0` and `623.15 <= t <= 863.15` K, with the bounds rounded to
/// the type. The boundaries of region 3 (B23 and 100 `MPa`) and the two-phase states below the
/// critical temperature are not checked. The calculation is in `f64`; each field is rounded to
/// `T` at the end. See [`State`] for the units of the other properties.
///
/// # Usage
///
/// Use this for a known region 3 density: `rho > 0` kg/m^3 and
/// `623.15 <= t <= 863.15` K. Pressure is an output in `MPa`, not an input.
/// [`crate::state_pt`] handles pressure/temperature states outside region 3.
/// Region boundaries and two-phase states below the critical temperature are not checked.
/// Within 15 K of the critical temperature, results can be ill-conditioned; prefer
/// `f64` for more output precision. Both types compute in `f64` and round at the end.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `rho`, then `t`, is NaN, infinite or not greater than 0;
/// [`Error::OutOfRange`] when `t` is outside `623.15` K to `863.15` K; [`Error::NoValue`] when
/// a result, for example the speed of sound, is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region3;
/// let s = region3(500.0_f64, 650.0).unwrap();
/// assert!((s.p - 25.583_701_8).abs() < 1e-6); // `MPa`
/// ```
///
/// # How it fits
///
/// [`crate::region_of`] tells when a point is in region 3, and [`crate::b23_pressure`] gives
/// its lower border. [`region3_pt`] finds the density from a pressure. The equation is a
/// [Helmholtz free energy](https://en.wikipedia.org/wiki/Helmholtz_free_energy) formula.
///
/// # See also
///
/// [`crate::region_of`] identifies region 3 from pressure and temperature;
/// [`crate::state_pt`] evaluates the other regions; [`crate::b23_pressure`] gives its
/// boundary with region 2.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn region3<T: Float>(rho: T, t: T) -> Result<State<T>, Error> {
    let rho = check("rho", rho, 0.0, f64::INFINITY, false, "rho > 0 kg/m^3")?;
    let t = check("t", t, 623.15, 863.15, false, "623.15 K <= t <= 863.15 K")?;
    eval(rho, t)
}

/// The region 3 state at `(rho, t)` in kg/m^3 and K, without the input checks.
pub(crate) fn eval<T: Float>(rho: f64, t: f64) -> Result<State<T>, Error> {
    let delta = rho / 322.0;
    let tau = 647.096 / t;
    let d = series(&TABLE, delta, tau);
    let f = N1 * libm::log(delta) + d.f;
    let fd = N1 / delta + d.fx;
    let fdd = d.fxx - N1 / (delta * delta);
    let ft = d.fy;
    let ftt = d.fyy;
    let fdt = d.fxy;
    let rt = R * t;
    let tt = tau * tau;
    let b = delta * fd - delta * tau * fdt;
    let c = 2.0 * delta * fd + delta * delta * fdd;
    let p = rho * rt * (delta * fd) / 1000.0;
    let v = 1.0 / rho;
    let u = rt * (tau * ft);
    let h = rt * (tau * ft + delta * fd);
    let s = R * (tau * ft - f);
    let cp = R * (b * b / c - tt * ftt);
    let cv = -(R * (tt * ftt));
    let w = libm::sqrt(1000.0 * rt * (c - b * b / (tt * ftt)));
    Ok(State {
        p: value(p)?,
        t: value(t)?,
        rho: value(rho)?,
        v: value(v)?,
        u: value(u)?,
        h: value(h)?,
        s: value(s)?,
        cp: value(cp)?,
        cv: value(cv)?,
        w: value(w)?,
    })
}

/// Supercritical region 3 state at pressure `p` (`MPa`) and temperature `t` (K).
/// Use it to find the state of region 3 from a pressure and a temperature at or above the
/// critical temperature.
///
/// Range: `0 < p <= 100`, `647.096 <= t <= 863.15`, and `p >= B23(t)`.
/// Range bounds are rounded to `T`. Density is bracketed from 322 kg/m^3 by
/// factors of 1.25 (at most 40 steps), then bisected in `f64` to adjacent floats
/// (at most 200 steps). The lower density endpoint is evaluated and rounded to
/// `T`; the returned pressure is the equation's value. See [`State`] for units.
///
/// # Usage
///
/// Use this for pressure/temperature states at or above the critical temperature
/// within region 3. [`crate::b23_pressure`] gives the lower pressure boundary.
/// Both input types compute in `f64`; prefer `f64` near the critical point,
/// where density inversion and heat capacity can be ill-conditioned.
/// States below 647.096 K require a separate phase selection method.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `p`, then `t`;
/// [`Error::OutOfRange`] for `p > 100`, temperatures outside the range (including
/// the two-phase part below critical temperature), or pressure below B23.
/// [`Error::NoValue`] if bracketing or bisection fails or a result is nonfinite.
///
/// # Examples
///
/// ```
/// let st = ricemath_steam::region3::region3_pt(25.0_f64, 650.0)?;
/// assert!((st.p - 25.0).abs() < 1e-9);
/// # Ok::<(), ricemath_steam::Error>(())
/// ```
///
/// # How it fits
///
/// It searches for the density and then calls [`region3()`]. [`crate::state_pt`] refuses region
/// 3. See [Critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29).
///
/// # See also
///
/// [`region3()`] evaluates a known density and temperature;
/// [`crate::region_of`] identifies the region from pressure and temperature;
/// [`crate::state_pt`] evaluates pressure/temperature states outside region 3.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn region3_pt<T: Float>(p: T, t: T) -> Result<State<T>, Error> {
    let p = check("p", p, 0.0, 100.0, false, "0 < p <= 100 MPa")?;
    let t = check("t", t, 647.096, 863.15, false, "647.096 K <= t <= 863.15 K")?;
    if p < crate::b23::pressure(t) {
        return Err(Error::OutOfRange {
            name: "p",
            reason: "p >= B23(t) in region 3",
        });
    }
    let (mut lo, mut hi) = density_bracket(p, t)?;
    for _ in 0..200 {
        let mid = lo + (hi - lo) * 0.5;
        if mid <= lo || mid >= hi {
            return eval(lo, t);
        }
        if eval::<f64>(mid, t)?.p < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Err(Error::NoValue {
        reason: "density bisection did not converge",
    })
}

/// Find endpoints with pressure below and at least equal to the target.
fn density_bracket(p: f64, t: f64) -> Result<(f64, f64), Error> {
    let (mut lo, mut hi) = (322.0, 322.0);
    let upward = eval::<f64>(lo, t)?.p < p;
    for _ in 0..40 {
        if upward {
            hi *= 1.25;
            if eval::<f64>(hi, t)?.p >= p {
                return Ok((lo, hi));
            }
            lo = hi;
        } else {
            lo /= 1.25;
            if eval::<f64>(lo, t)?.p < p {
                return Ok((lo, hi));
            }
            hi = lo;
        }
    }
    Err(Error::NoValue {
        reason: "density root could not be bracketed",
    })
}

/// Saturated liquid at `t` (K) from the region 3 density root at the saturation pressure.
/// Use it for the liquid on the boiling line near the critical point.
///
/// The pressure `ps` is `crate::region4::pressure(t)` in `f64`. The root is the first sign
/// change of `eval(rho, t).p - ps` scanning from `rho = 765` down in steps of 2 to 322, then
/// bisected to adjacent `f64` densities; the lower end is evaluated and rounded to `T`.
/// Range: `623.15 <= t <= 647.0` K (the generator found both roots at 647.0 K and the
/// region 3 equation gives no root further up). The crate root does not re-export it.
///
/// # Usage
///
/// Use this for the liquid on the saturation line above 623.15 K, reached by the module path.
/// Below 623.15 K use [`crate::saturated_liquid`]. Prefer `f64` near the critical point.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `t` is NaN, infinite or not greater than 0;
/// [`Error::OutOfRange`] outside the range; [`Error::NoValue`] when no sign change exists
/// or a result is not finite.
///
/// # Examples
///
/// ```
/// let s = ricemath_steam::region3::saturated_liquid_region3(640.0_f64)?;
/// assert!(s.rho > 322.0);
/// # Ok::<(), ricemath_steam::Error>(())
/// ```
///
/// # How it fits
///
/// [`saturated_vapor_region3`] gives the vapor, and [`crate::saturated_liquid`] covers the
/// lower temperatures. [`crate::saturation_pressure`] gives the pressure of the line.
///
/// # See also
///
/// [`saturated_vapor_region3`] gives the vapor; [`crate::saturated_liquid`] covers
/// temperatures up to 623.15 K.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn saturated_liquid_region3<T: Float>(t: T) -> Result<State<T>, Error> {
    let t = check("t", t, 623.15, 647.0, false, "623.15 K <= t <= 647.0 K")?;
    let ps = crate::region4::pressure(t);
    let mut hi = 765.0;
    loop {
        let lo = hi - 2.0;
        if lo < 322.0 {
            return Err(NO_ROOT);
        }
        if eval::<f64>(lo, t)?.p - ps < 0.0 {
            return saturation_root(lo, hi, t, ps);
        }
        hi = lo;
    }
}

/// Saturated vapor at `t` (K) from the region 3 density root at the saturation pressure.
/// Use it for the steam on the boiling line near the critical point.
///
/// The pressure `ps` is `crate::region4::pressure(t)` in `f64`. The root is the first sign
/// change of `eval(rho, t).p - ps` scanning from `rho = 40` up in steps of 1, then bisected
/// to adjacent `f64` densities; the lower end is evaluated and rounded to `T`.
/// Range: `623.15 <= t <= 647.0` K (the generator found both roots at 647.0 K).
/// The crate root does not re-export it.
///
/// # Usage
///
/// Use this for the vapor on the saturation line above 623.15 K, reached by the module path.
/// Below 623.15 K use [`crate::saturated_vapor`]. Prefer `f64` near the critical point.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `t` is NaN, infinite or not greater than 0;
/// [`Error::OutOfRange`] outside the range; [`Error::NoValue`] when no sign change exists
/// or a result is not finite.
///
/// # Examples
///
/// ```
/// let s = ricemath_steam::region3::saturated_vapor_region3(640.0_f64)?;
/// assert!(s.rho < 322.0);
/// # Ok::<(), ricemath_steam::Error>(())
/// ```
///
/// # How it fits
///
/// [`saturated_liquid_region3`] gives the liquid, and [`crate::saturated_vapor`] covers the
/// lower temperatures. [`crate::saturation_pressure`] gives the pressure of the line.
///
/// # See also
///
/// [`saturated_liquid_region3`] gives the liquid; [`crate::saturated_vapor`] covers
/// temperatures up to 623.15 K.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn saturated_vapor_region3<T: Float>(t: T) -> Result<State<T>, Error> {
    let t = check("t", t, 623.15, 647.0, false, "623.15 K <= t <= 647.0 K")?;
    let ps = crate::region4::pressure(t);
    let mut lo = 40.0;
    while lo < 322.0 {
        let hi = lo + 1.0;
        if eval::<f64>(hi, t)?.p - ps >= 0.0 {
            return saturation_root(lo, hi, t, ps);
        }
        lo = hi;
    }
    Err(NO_ROOT)
}

const NO_ROOT: Error = Error::NoValue {
    reason: "no saturation density root found",
};

/// Bisect `p(rho) - ps` between `lo` (below zero) and `hi` (at least zero).
fn saturation_root<T: Float>(mut lo: f64, mut hi: f64, t: f64, ps: f64) -> Result<State<T>, Error> {
    for _ in 0..200 {
        let mid = lo + (hi - lo) * 0.5;
        if mid <= lo || mid >= hi {
            return eval(lo, t);
        }
        if eval::<f64>(mid, t)?.p - ps < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Err(NO_ROOT)
}

pub use crate::region3_5_u::{
    region3_propagate, region3_pt_propagate, region3_pt_u, region3_u,
    saturated_liquid_region3_propagate, saturated_liquid_region3_u,
    saturated_vapor_region3_propagate, saturated_vapor_region3_u,
};

#[rustfmt::skip]
#[path = "generated/region3.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{density_bracket, eval, region3_pt, saturation_root};
    use crate::error::Error;
    use crate::state::State;

    fn pressure_at(rho: f64, t: f64) -> Result<f64, Error> {
        Ok(eval::<f64>(rho, t)?.p)
    }

    /// `saturation_root`: a pressure equal to the one at the first midpoint puts the root
    /// below that midpoint.
    #[test]
    fn saturation_root_equal_pressure_at_midpoint() -> Result<(), Error> {
        let t = 800.0;
        let ps = pressure_at(400.0, t)?;
        let s: State<f64> = saturation_root(300.0, 500.0, t, ps)?;
        assert!(s.rho < 400.0);
        Ok(())
    }

    /// `density_bracket`: a target equal to the pressure at 322 gives the bracket below 322;
    /// a target equal to the pressure at 322 / 1.25 gives the bracket below that density.
    #[test]
    fn density_bracket_equal_pressure_at_the_first_probes() -> Result<(), Error> {
        let first = 322.0 / 1.25;
        for t in [650.0, 700.0, 800.0] {
            let (lo, hi) = density_bracket(pressure_at(322.0, t)?, t)?;
            assert!(lo < 322.0 && hi.to_bits() == 322.0_f64.to_bits(), "t = {t}");
            let (lo, hi) = density_bracket(pressure_at(first, t)?, t)?;
            assert!(lo < first && hi.to_bits() == first.to_bits(), "t = {t}");
        }
        Ok(())
    }

    /// `region3_pt`: a pressure equal to the one at the first midpoint (362.25) gives a
    /// density below that midpoint.
    #[test]
    fn region3_pt_equal_pressure_at_midpoint() -> Result<(), Error> {
        let mut tested = 0;
        for t in [650.0, 700.0, 750.0, 800.0, 850.0, 860.0] {
            let p = pressure_at(362.25, t)?;
            if p > 100.0 || p < crate::b23::pressure(t) {
                continue;
            }
            tested += 1;
            assert!(region3_pt::<f64>(p, t)?.rho < 362.25, "t = {t}");
        }
        assert!(tested > 0);
        Ok(())
    }
}
