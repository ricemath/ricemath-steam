//! Region 5 of IAPWS-IF97: steam at high temperature (1073.15 K to 2273.15 K).
//!
//! The specification is in spec/region5.yaml and the tests are in tests/region5.rs.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes). Units of IF97: p in `MPa`, t in K, rho in kg/m^3 (see `crate::State`).
//!
//! ```text
//! pub fn region5<T: Float>(p: T, t: T) -> Result<State<T>, Error>
//! ```
//!
//! Input rules (checked first, in the order of the signature, with `crate::error::check(name, v,
//! lo, hi, zero_ok, range_text)`, which takes the argument in `T`, rounds the bounds to `T` and
//! returns the `f64` value): `p`: 0 < p <= 50; `t`: 1073.15 <= t <= 2273.15. Results go through
//! `crate::state::from_gibbs` or `crate::error::value` (NaN or infinite gives `Error::NoValue`).
//!
//! Compute in `f64` (convert each argument with `to_f64`) and round the results to `T` only at the
//! end (design point G2 of `PLAN.md`). Keep the order of operations below: the tolerance factors of
//! the fixture rows were measured for it with a float mirror (`tools/oracle/mirror.py`).
//!
//! Region 5 has the form of region 2 with `tau = 1000.0 / t` and no shift of `tau` in the residual
//! part (the 2007 revision of the release):
//!
//! ```text
//! pi = p / 1.0;  tau = 1000.0 / t
//! d = crate::series::series(&RESIDUAL, pi, tau)
//! (i0, i1, i2) = crate::series::sums(&IDEAL, tau)
//! g = (ln(pi) + i0 + d.f,  1.0 / pi + d.fx,  d.fxx - 1.0 / (pi * pi),
//!      i1 + d.fy,  i2 + d.fyy,  d.fxy)
//! state = crate::state::from_gibbs(p, t, pi, tau, g)
//! ```
//!
//! Write the computation as `pub(crate) fn eval<T: Float>(p: f64, t: f64) -> Result<State<T>,
//! Error>` (no checks), and let `region5` check its arguments and call it, as `src/region1.rs` does
//! (the row of `src/select.rs` calls `eval`).
//!
//! The ideal-gas part `(J, n)`, as terms `(0, J, n)` (6 terms):
//!
//! ```text
//! (0, -0.131_799_836_742_01e2),
//! (1, 0.685_408_416_344_34e1),
//! (-3, -0.248_051_489_334_66e-1),
//! (-2, 0.369_015_349_803_33),
//! (-1, -0.311_613_182_139_25e1),
//! (2, -0.329_616_265_389_17),
//! ```
//!
//! The residual part `(I, J, n)` (6 terms):
//!
//! ```text
//! (1, 1, 0.157_364_048_552_59e-2),
//! (1, 2, 0.901_537_616_739_44e-3),
//! (1, 3, -0.502_700_776_776_48e-2),
//! (2, 3, 0.224_400_374_094_85e-5),
//! (2, 9, -0.411_632_754_534_71e-5),
//! (3, 7, 0.379_194_548_229_55e-7),
//! ```

use crate::error::{Error, check, value};
use crate::float::Float;
use crate::series::{Term, series, sums};
use crate::state::{Gibbs, State, from_gibbs};
pub use crate::steam_u::{region5_ph_propagate, region5_ph_u, region5_ps_propagate, region5_ps_u};
use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, check_inputs, finish, near_limit,
};

/// Ideal-gas terms `(0, J, n)` of the 2007 region 5 equation, in release order.
pub(crate) const IDEAL: [Term; 6] = [
    (0, 0, -0.131_799_836_742_01e2),
    (0, 1, 0.685_408_416_344_34e1),
    (0, -3, -0.248_051_489_334_66e-1),
    (0, -2, 0.369_015_349_803_33),
    (0, -1, -0.311_613_182_139_25e1),
    (0, 2, -0.329_616_265_389_17),
];

/// Residual terms `(I, J, n)` of the 2007 region 5 equation, sorted by `I`.
pub(crate) const RESIDUAL: [Term; 6] = [
    (1, 1, 0.157_364_048_552_59e-2),
    (1, 2, 0.901_537_616_739_44e-3),
    (1, 3, -0.502_700_776_776_48e-2),
    (2, 3, 0.224_400_374_094_85e-5),
    (2, 9, -0.411_632_754_534_71e-5),
    (3, 7, 0.379_194_548_229_55e-7),
];

/// The state of steam in region 5 of IAPWS-IF97 at pressure `p` (`MPa`) and
/// temperature `t` (K), using the 2007 Gibbs equation and its analytic derivatives.
/// Use it to find all the properties of very hot steam from a pressure and a temperature.
///
/// Range: `0 < p <= 50` `MPa` and `1073.15 <= t <= 2273.15` K, including
/// the bounds rounded to the input type. Calculations use `f64`; each field is
/// rounded to `T` at the end. See [`State`] for the output units.
///
/// # Usage
///
/// Use this for hot steam with `0 < p <= 50` `MPa` and
/// `1073.15 <= t <= 2273.15` K; use [`crate::region2()`] for cooler vapor.
/// [`crate::state_pt`] selects the region automatically from pressure and temperature.
/// Do not use the 100 `MPa` limit of region 2 here, or pass Celsius instead of kelvin.
/// Both float types compute in `f64`; bounds and final results are rounded to the type.
///
/// # Errors
///
/// [`Error::InvalidInput`] when an argument is NaN, infinite or not greater than
/// zero; [`Error::OutOfRange`] when it is outside the range. Inputs are checked
/// in signature order (`p`, then `t`). [`Error::NoValue`] when a result is not
/// finite in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region5;
/// let s = region5(0.5_f64, 1500.0).unwrap();
/// // Energy balance in kJ/kg, with an absolute error below 1e-9.
/// assert!((s.h - s.u - 1000.0 * s.p * s.v).abs() < 1e-9);
/// assert!(s.cp > s.cv && s.cv > 0.0);
/// ```
///
/// # How it fits
///
/// [`crate::state_pt`] calls it for you above 1073.15 K, and [`crate::region2()`] covers cooler
/// steam. The equation is a [Gibbs free
/// energy](https://en.wikipedia.org/wiki/Gibbs_free_energy) formula.
///
/// # See also
///
/// [`crate::region2()`] covers cooler vapor; [`crate::state_pt`] selects a region;
/// [`crate::region_of`] returns only the region classification.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn region5<T: Float>(p: T, t: T) -> Result<State<T>, Error> {
    let p = check("p", p, 0.0, 50.0, false, "p <= 50 MPa")?;
    let t = check(
        "t",
        t,
        1073.15,
        2273.15,
        false,
        "1073.15 K <= t <= 2273.15 K",
    )?;
    eval(p, t)
}

/// The region 5 state from Gibbs derivatives, without input checks (for selection).
pub(crate) fn eval<T: Float>(p: f64, t: f64) -> Result<State<T>, Error> {
    let (pi, tau, g) = gibbs(p, t);
    from_gibbs(p, t, pi, tau, g)
}

/// Reduced variables and Gibbs derivatives, preserving the state evaluation order.
fn gibbs(p: f64, t: f64) -> (f64, f64, Gibbs) {
    let pi = p / 1.0;
    let tau = 1000.0 / t;
    let d = series(&RESIDUAL, pi, tau);
    let (i0, i1, i2) = sums(&IDEAL, tau);
    let g = (
        libm::log(pi) + i0 + d.f,
        1.0 / pi + d.fx,
        d.fxx - 1.0 / (pi * pi),
        i1 + d.fy,
        i2 + d.fyy,
        d.fxy,
    );
    (pi, tau, g)
}

/// Isobaric expansion (1/K), isothermal compressibility (1/MPa), and
/// Joule-Thomson coefficient (K/MPa), in that order, for region 5.
/// Use it to find how region 5 steam expands, compresses and cools when it is throttled.
///
/// # Usage
///
/// Use pressure in `MPa` and temperature in K within the bounds of [`region5`].
/// Calculations use `f64`; each coefficient rounds to `T` at the end.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive inputs, checked in signature order.
/// [`Error::OutOfRange`] for pressure above 50 `MPa` or temperature outside
/// 1073.15 to 2273.15 K, with bounds rounded to `T`.
/// [`Error::NoValue`] for a nonfinite coefficient in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region5::region5_thermal_coefficients;
/// let [alpha, kappa, _] = region5_thermal_coefficients(0.001_f64, 1500.0).unwrap();
/// assert!((1500.0 * alpha - 1.0).abs() < 1e-3);
/// assert!((0.001 * kappa - 1.0).abs() < 1e-3);
/// ```
///
/// # How it fits
///
/// [`region5`] gives the state. The three values are the [thermal
/// expansion](https://en.wikipedia.org/wiki/Thermal_expansion) coefficient, the
/// [compressibility](https://en.wikipedia.org/wiki/Compressibility) and the [Joule-Thomson
/// coefficient](https://en.wikipedia.org/wiki/Joule%E2%80%93Thomson_effect).
/// [`crate::select::thermal_coefficients_pt`] covers regions 1 and 2.
///
/// # See also
///
/// [`region5`] gives the state; [`crate::select::thermal_coefficients_pt`] covers regions 1 and 2.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn region5_thermal_coefficients<T: Float>(p: T, t: T) -> Result<[T; 3], Error> {
    let p = check("p", p, 0.0, 50.0, false, "p <= 50 MPa")?;
    let t = check(
        "t",
        t,
        1073.15,
        2273.15,
        false,
        "1073.15 K <= t <= 2273.15 K",
    )?;
    let (pi, tau, g) = gibbs(p, t);
    let alpha = (1.0 - tau * g.5 / g.1) / t;
    let kappa = -(pi * g.2 / g.1) / p;
    let v = (crate::state::R * t) * (pi * g.1) / (p * 1000.0);
    let cp = -(crate::state::R * ((tau * tau) * g.4));
    let mu = 1000.0 * v * (t * alpha - 1.0) / cp;
    Ok([value(alpha)?, value(kappa)?, value(mu)?])
}

/// State from pressure (`MPa`) and enthalpy (kJ/kg) in region 5.
/// Use it to find a region 5 state when you know the pressure and the enthalpy.
///
/// Bisects in `f64` to adjacent temperatures, returning the lower end.
/// Range: `0 < p <= 50`; `1073.15 <= t <= 2273.15` K.
///
/// # Usage
///
/// Use with known pressure and enthalpy of hot steam. Results round to `T` at the end.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid pressure or nonfinite enthalpy, in argument order.
/// [`Error::OutOfRange`] for pressure above 50 or enthalpy outside the forward endpoint values.
/// [`Error::NoValue`] for nonfinite results or failure to converge.
///
/// # Examples
///
/// ```
/// let a = ricemath_steam::region5(0.5_f64, 1500.0).unwrap();
/// let b = ricemath_steam::region5::region5_ph(a.p, a.h).unwrap();
/// assert!((b.t - a.t).abs() < 1e-9);
/// ```
///
/// # How it fits
///
/// [`region5_ps`] starts from entropy, and [`region5`] starts from temperature. See
/// [Enthalpy](https://en.wikipedia.org/wiki/Enthalpy).
///
/// # See also
///
/// [`region5_ps`] uses entropy; [`region5`] uses temperature.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn region5_ph<T: Float>(p: T, h: T) -> Result<State<T>, Error> {
    inverse(p, h, "h")
}

/// State from pressure (`MPa`) and entropy (kJ/(kg K)) in region 5.
/// Use it to find a region 5 state when you know the pressure and the entropy.
///
/// Bisects in `f64` to adjacent temperatures, returning the lower end.
/// Range: `0 < p <= 50`; `1073.15 <= t <= 2273.15` K.
///
/// # Usage
///
/// Use with known pressure and entropy of hot steam. Results round to `T` at the end.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid pressure or nonfinite entropy, in argument order.
/// [`Error::OutOfRange`] for pressure above 50 or entropy outside the forward endpoint values.
/// [`Error::NoValue`] for nonfinite results or failure to converge.
///
/// # Examples
///
/// ```
/// let a = ricemath_steam::region5(30.0_f64, 2000.0).unwrap();
/// let b = ricemath_steam::region5::region5_ps(a.p, a.s).unwrap();
/// assert!((b.t - a.t).abs() < 1e-9);
/// ```
///
/// # How it fits
///
/// [`region5_ph`] starts from enthalpy, and [`region5`] starts from temperature. See
/// [Entropy](https://en.wikipedia.org/wiki/Entropy).
///
/// # See also
///
/// [`region5_ph`] uses enthalpy; [`region5`] uses temperature.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn region5_ps<T: Float>(p: T, s: T) -> Result<State<T>, Error> {
    inverse(p, s, "s")
}

/// Invert a monotone region 5 property with pressure checked before the property.
fn inverse<T: Float>(p: T, x: T, name: &'static str) -> Result<State<T>, Error> {
    let p = check("p", p, 0.0, 50.0, false, "p <= 50 MPa")?;
    let x = x.to_f64();
    if !x.is_finite() {
        return Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        });
    }
    let value = |t| eval::<f64>(p, t).map(|st| if name == "h" { st.h } else { st.s });
    let (mut lo, mut hi) = (1073.15, 2273.15);
    let low = value(lo)?;
    let high = value(hi)?;
    if x < low || x > high {
        return Err(Error::OutOfRange {
            name,
            reason: "1073.15 K <= t <= 2273.15 K",
        });
    }
    if x <= low {
        return eval(p, lo);
    }
    if x >= high {
        return eval(p, hi);
    }
    for _ in 0..200 {
        let mid = lo + (hi - lo) * 0.5;
        if mid <= lo || mid >= hi {
            return eval(p, lo);
        }
        if value(mid)? <= x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Err(Error::NoValue {
        reason: "temperature root did not converge",
    })
}

/// Value with its partial derivatives for `p` and `t` (private forward-mode type).
#[derive(Clone, Copy)]
struct Dual {
    v: f64,
    d: [f64; 2],
}

impl Dual {
    fn c(v: f64) -> Self {
        Self { v, d: [0.0; 2] }
    }
    fn sub(self, o: Self) -> Self {
        Self {
            v: self.v - o.v,
            d: [self.d[0] - o.d[0], self.d[1] - o.d[1]],
        }
    }
    fn mul(self, o: Self) -> Self {
        Self {
            v: self.v * o.v,
            d: [
                self.d[0] * o.v + self.v * o.d[0],
                self.d[1] * o.v + self.v * o.d[1],
            ],
        }
    }
    fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        Self {
            v: q,
            d: [
                (self.d[0] - q * o.d[0]) / o.v,
                (self.d[1] - q * o.d[1]) / o.v,
            ],
        }
    }
}

/// Falling factorial `x (x-1) ... (x-k+1)`.
pub(crate) fn falling(x: i32, k: i32) -> f64 {
    (0..k).fold(1.0, |a, i| a * f64::from(x - i))
}

/// `d^a/dpi^a d^b/dtau^b` of the dimensionless Gibbs energy, for `a + b <= 3`.
pub(crate) fn gamma_derivative(a: i32, b: i32, pi: f64, tau: f64) -> f64 {
    let mut sum = 0.0;
    if a == 0 {
        for &(_, j, n) in &IDEAL {
            sum += n * falling(j, b) * crate::series::powi(tau, j - b);
        }
        if b == 0 {
            sum += libm::log(pi);
        }
    } else if b == 0 {
        // d^a/dpi^a ln(pi) = (-1)^(a-1) (a-1)! / pi^a
        let sign = if a % 2 == 1 { 1.0 } else { -1.0 };
        sum += sign * falling(a - 1, a - 1) / crate::series::powi(pi, a);
    }
    for &(i, j, n) in &RESIDUAL {
        sum += n
            * falling(i, a)
            * falling(j, b)
            * crate::series::powi(pi, i - a)
            * crate::series::powi(tau, j - b);
    }
    sum
}

/// Thermal coefficients of region 5 with the uncertainty of `p` (`MPa`) and `t` (K).
///
/// Gives the three outputs `[alpha, kappa, mu]` of [`region5_thermal_coefficients`], each with
/// its standard deviation. The values have the same bits as the plain call; the derivatives
/// are exact (forward mode through the Gibbs derivatives). A nominal point within 2 standard
/// deviations of a range limit gives the `near_limit` warning.
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`region5_thermal_coefficients`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`] or
/// [`UncertainError::BadCorrelation`].
///
/// # See also
///
/// [`region5_thermal_coefficients`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region5::region5_thermal_coefficients_u;
/// use ricemath_steam::uncertain::Measured;
/// let r = region5_thermal_coefficients_u(Measured::new(0.5_f64, 0.01)?, Measured::new(1500.0, 2.0)?)?;
/// assert!(r[0].std_dev > 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region5_thermal_coefficients_u<T: Float>(
    p: Measured<T>,
    t: Measured<T>,
) -> Result<[Uncertain<T>; 3], UncertainError> {
    let r = region5_thermal_coefficients_propagate(
        &[p.value(), t.value()],
        &[p.std_dev(), t.std_dev()],
        None,
    )?;
    Ok([r[0].output, r[1].output, r[2].output])
}

/// Thermal coefficients of region 5 from arrays of values and standard deviations, with the
/// gradient of each output with respect to `[p, t]` (also for an exact input).
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`region5_thermal_coefficients`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`region5_thermal_coefficients`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region5::region5_thermal_coefficients_propagate;
/// let r = region5_thermal_coefficients_propagate(&[0.5_f64, 1500.0], &[0.0, 0.0], None)?;
/// assert!(r[0].gradient[1] != 0.0 && r[0].output.std_dev == 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region5_thermal_coefficients_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<[Propagated<T, 2>; 3], UncertainError> {
    let u = [std_dev[0].to_f64(), std_dev[1].to_f64()];
    check_inputs(&u, &["p", "t"], corr)?;
    let plain = region5_thermal_coefficients(value[0], value[1])?;
    let (p, t) = (value[0].to_f64(), value[1].to_f64());
    let warning = near_limit("p", p, u[0], 0.0, 50.0)
        .or_else(|| near_limit("t", t, u[1], 1073.15, T::from_f64(2273.15).to_f64()));
    let pi = p;
    let tau = 1000.0 / t;
    let pv = Dual {
        v: p,
        d: [1.0, 0.0],
    };
    let tv = Dual {
        v: t,
        d: [0.0, 1.0],
    };
    // g(a, b): Gibbs derivative as a function of (p, t); pi = p, tau = 1000 / t.
    let g = |a: i32, b: i32| Dual {
        v: gamma_derivative(a, b, pi, tau),
        d: [
            gamma_derivative(a + 1, b, pi, tau),
            -gamma_derivative(a, b + 1, pi, tau) * 1000.0 / (t * t),
        ],
    };
    let one = Dual::c(1.0);
    let tau_d = Dual::c(1000.0).div(tv);
    let (g1, g2, g4, g5) = (g(1, 0), g(2, 0), g(0, 2), g(1, 1));
    let pi_d = pv;
    let alpha = one.sub(tau_d.mul(g5).div(g1)).div(tv);
    let kappa = Dual::c(0.0).sub(pi_d.mul(g2).div(g1)).div(pv);
    let r = Dual::c(crate::state::R);
    let v = r.mul(tv).mul(pi_d.mul(g1)).div(pv.mul(Dual::c(1000.0)));
    let cp = Dual::c(0.0).sub(r.mul(tau_d.mul(tau_d).mul(g4)));
    let mu = Dual::c(1000.0).mul(v).mul(tv.mul(alpha).sub(one)).div(cp);
    let mk = |x: Dual, plain: T| finish(plain, x.d, &u, corr, warning);
    Ok([mk(alpha, plain[0]), mk(kappa, plain[1]), mk(mu, plain[2])])
}
pub use crate::region3_5_u::{region5_propagate, region5_u};

#[rustfmt::skip]
#[path = "generated/region5.rs"]
mod forms;
pub use forms::*;
