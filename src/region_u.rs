//! The `_u` and `_propagate` forms of regions 1, 2 and 4, the metastable steam, the refractive
//! index and the dielectric constant. The plain functions do not use this module.
//!
//! The values come from the plain functions (same bits). The derivatives are exact: forward
//! mode through the formulas, and for the saturation line the derivative of the slope formula.
//! None of these functions has an interior formula seam (`docs/uncertainty-scope.md`); a
//! nominal point within 2 standard deviations of a range limit gives the `near_limit` warning.

use crate::dual::Dual;
use crate::float::Float;
use crate::region4::{N, pressure, pressure_slope};
use crate::state::State;
use crate::steam_u::{
    PropField, Reg, UncertainState, one_output, outputs, rd, state_array, state_duals, to_state,
};
use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, Warning, check_inputs, near_limit,
};

type D1 = Dual<1>;
type D2 = Dual<2>;
type D3 = Dual<3>;

fn c1(x: f64) -> D1 {
    D1::c(x)
}

/// `x^e` with its derivative, for a constant exponent (the callers keep `x >= 0`).
fn dpow<const K: usize>(x: Dual<K>, e: f64) -> Dual<K> {
    let k = if e == 0.0 {
        0.0
    } else {
        e * libm::pow(x.v, e - 1.0)
    };
    let mut d = x.d;
    for y in &mut d {
        *y *= k;
    }
    Dual {
        v: libm::pow(x.v, e),
        d,
    }
}

/// One output with the gradient `grad` (no seam).
fn scalar<T: Float, const K: usize>(
    plain: T,
    grad: [f64; K],
    u: &[f64; K],
    corr: Option<&[[f64; K]; K]>,
    warning: Option<Warning>,
    strict: bool,
) -> Result<Propagated<T, K>, UncertainError> {
    one_output(
        Dual { v: 0.0, d: grad },
        None,
        plain,
        u,
        corr,
        warning,
        strict,
    )
    .map_err(UncertainError::Unavailable)
}

fn stds<T: Float, const K: usize>(s: &[T; K]) -> [f64; K] {
    let mut u = [0.0; K];
    for (o, x) in u.iter_mut().zip(s) {
        *o = x.to_f64();
    }
    u
}

fn state_core<T: Float>(
    reg: Reg,
    plain: &State<T>,
    pt: [f64; 2],
    u: &[f64; 2],
    corr: Option<&[[f64; 2]; 2]>,
    warning: Option<Warning>,
    strict: bool,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    let nom = state_duals(reg, D2::var(pt[0], 0), D2::var(pt[1], 1));
    outputs(&nom, None, &state_array(plain), u, corr, warning, strict)
}

fn region1_core<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["p", "t"], corr)?;
    let plain = crate::region1::region1(value[0], value[1])?;
    let (p, t) = (value[0].to_f64(), value[1].to_f64());
    let w = near_limit("p", p, u[0], 0.0, rd::<T>(100.0))
        .or_else(|| near_limit("t", t, u[1], rd::<T>(273.15), rd::<T>(623.15)));
    state_core(Reg::One, &plain, [p, t], &u, corr, w, strict)
}

fn region2_core<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["p", "t"], corr)?;
    let plain = crate::region2::region2(value[0], value[1])?;
    let (p, t) = (value[0].to_f64(), value[1].to_f64());
    let w = near_limit("p", p, u[0], 0.0, rd::<T>(100.0))
        .or_else(|| near_limit("t", t, u[1], rd::<T>(273.15), rd::<T>(1073.15)));
    state_core(Reg::Two, &plain, [p, t], &u, corr, w, strict)
}

fn meta_core<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["p", "t"], corr)?;
    let plain = crate::region2_metastable::region2_metastable(value[0], value[1])?;
    let (p, t) = (value[0].to_f64(), value[1].to_f64());
    let ts = crate::region4::saturation_temperature::<f64>(p)?;
    let lo = crate::region2_metastable::lower_temperature(p, ts)?;
    let w = near_limit("p", p, u[0], rd::<T>(0.000_611_657), rd::<T>(10.0))
        .or_else(|| near_limit("t", t, u[1], rd::<T>(lo), rd::<T>(ts)));
    state_core(Reg::Meta, &plain, [p, t], &u, corr, w, strict)
}

/// The saturation pressure formula in forward mode.
fn pressure_dual(t: f64) -> D1 {
    let c = c1;
    let [n1, n2, n3, n4, n5, n6, n7, n8, n9, n10] = N;
    let tv = D1::var(t, 0);
    let th = tv + c(n9) / (tv - c(n10));
    let a = (th + c(n1)) * th + c(n2);
    let b = (c(n3) * th + c(n4)) * th + c(n5);
    let cc = (c(n6) * th + c(n7)) * th + c(n8);
    let x = c(2.0) * cc / (-b + (b * b - c(4.0) * a * cc).sqrt());
    let x2 = x * x;
    x2 * x2
}

/// The slope `dp/dT` of the saturation line as a function of `t`, with its derivative (the
/// analytic slope formula differentiated once more).
fn slope_dual(t: f64) -> D1 {
    let c = c1;
    let [n1, n2, n3, n4, n5, n6, n7, _, n9, n10] = N;
    let tv = D1::var(t, 0);
    let dt = tv - c(n10);
    let th = tv + c(n9) / dt;
    let thp = c(1.0) - c(n9) / (dt * dt);
    let a = (th + c(n1)) * th + c(n2);
    let b = (c(n3) * th + c(n4)) * th + c(n5);
    let ap = (c(2.0) * th + c(n1)) * thp;
    let bp = (c(2.0 * n3) * th + c(n4)) * thp;
    let cp = (c(2.0 * n6) * th + c(n7)) * thp;
    let beta = dpow(dpow(pressure_dual(t), 0.5), 0.5);
    let betap = -(ap * beta * beta + bp * beta + cp) / (c(2.0) * a * beta + b);
    c(4.0) * beta * beta * beta * betap
}

fn t_limits<T: Float>(t: f64, s: f64, hi: f64) -> Option<Warning> {
    near_limit("t", t, s, rd::<T>(273.15), rd::<T>(hi))
}

fn p_limits<T: Float>(p: f64, s: f64) -> Option<Warning> {
    near_limit("p", p, s, rd::<T>(0.000_611_212), rd::<T>(22.064))
}

fn vap_one<T: Float>(
    value: &[T; 1],
    std_dev: &[T; 1],
    corr: Option<&[[f64; 1]; 1]>,
    strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["t"], corr)?;
    let plain = crate::region4::vaporization_enthalpy(value[0])?;
    let t = value[0].to_f64();
    let pv = D1 {
        v: pressure(t),
        d: [pressure_slope(t)],
    };
    let tv = D1::var(t, 0);
    let g = state_duals(Reg::Two, pv, tv)[5] - state_duals(Reg::One, pv, tv)[5];
    scalar(plain, g.d, &u, corr, t_limits::<T>(t, u[0], 623.15), strict)
}

fn sat_p_one<T: Float>(
    value: &[T; 1],
    std_dev: &[T; 1],
    corr: Option<&[[f64; 1]; 1]>,
    strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["t"], corr)?;
    let plain = crate::region4::saturation_pressure(value[0])?;
    let t = value[0].to_f64();
    let w = t_limits::<T>(t, u[0], 647.096);
    scalar(plain, [pressure_slope(t)], &u, corr, w, strict)
}

fn sat_ps_one<T: Float>(
    value: &[T; 1],
    std_dev: &[T; 1],
    corr: Option<&[[f64; 1]; 1]>,
    strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["t"], corr)?;
    let plain = crate::region4::saturation_pressure_slope(value[0])?;
    let t = value[0].to_f64();
    let w = t_limits::<T>(t, u[0], 647.096);
    scalar(plain, slope_dual(t).d, &u, corr, w, strict)
}

fn sat_t_one<T: Float>(
    value: &[T; 1],
    std_dev: &[T; 1],
    corr: Option<&[[f64; 1]; 1]>,
    strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["p"], corr)?;
    let plain = crate::region4::saturation_temperature(value[0])?;
    let p = value[0].to_f64();
    // Implicit derivative of p(T) = p: dT/dp = 1 / p'(T).
    let ts = crate::region4::saturation_temperature::<f64>(p)?;
    let w = p_limits::<T>(p, u[0]);
    scalar(plain, [1.0 / pressure_slope(ts)], &u, corr, w, strict)
}

fn sat_ts_one<T: Float>(
    value: &[T; 1],
    std_dev: &[T; 1],
    corr: Option<&[[f64; 1]; 1]>,
    strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["p"], corr)?;
    let plain = crate::region4::saturation_temperature_slope(value[0])?;
    let p = value[0].to_f64();
    // s(p) = 1 / p'(T(p)): ds/dp = -p''(T) / p'(T)^3.
    let ts = crate::region4::saturation_temperature::<f64>(p)?;
    let s1 = pressure_slope(ts);
    let s2 = slope_dual(ts).d[0];
    let w = p_limits::<T>(p, u[0]);
    scalar(plain, [-s2 / (s1 * s1 * s1)], &u, corr, w, strict)
}

fn dielectric_core<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["t", "rho"], corr)?;
    let plain = crate::dielectric::dielectric_constant(value[0], value[1])?;
    let (t, rho) = (value[0].to_f64(), value[1].to_f64());
    let w = near_limit("t", t, u[0], rd::<T>(238.0), rd::<T>(873.0))
        .or_else(|| near_limit("rho", rho, u[1], 0.0, rd::<T>(1300.0)));
    let g = crate::dielectric::eps_dual(D2::var(t, 0), D2::var(rho, 1)).d;
    scalar(plain, g, &u, corr, w, strict)
}

fn refractive_core<T: Float>(
    value: &[T; 3],
    std_dev: &[T; 3],
    corr: Option<&[[f64; 3]; 3]>,
    strict: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["t", "rho", "wavelength"], corr)?;
    let plain = crate::refractive::refractive_index(value[0], value[1], value[2])?;
    let (t, rho, lam) = (value[0].to_f64(), value[1].to_f64(), value[2].to_f64());
    let w = near_limit("t", t, u[0], rd::<T>(261.15), rd::<T>(773.15))
        .or_else(|| near_limit("rho", rho, u[1], 0.0, rd::<T>(1060.0)))
        .or_else(|| near_limit("wavelength", lam, u[2], rd::<T>(0.2), rd::<T>(1.1)));
    let g = crate::refractive::n_dual(D3::var(t, 0), D3::var(rho, 1), D3::var(lam, 2)).d;
    scalar(plain, g, &u, corr, w, strict)
}

/// State of liquid water in region 1 with the uncertainty of `p` (`MPa`) and `t` (K).
///
/// Gives all ten fields of [`crate::region1::region1`], each with its standard deviation. The values
/// have the same bits as the plain call. A nominal point within 2 standard deviations of a range limit (`0 < p <= 100`, `273.15 <= t <= 623.15`) gives the `near_limit` warning.
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`crate::region1::region1`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::region1::region1`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region1::region1_u;
/// use ricemath_steam::uncertain::Measured;
/// let s = region1_u(Measured::new(10.0_f64, 0.01)?, Measured::new(500.0, 1.0)?)?;
/// assert!(s.h.is_ok_and(|x| x.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region1_u<T: Float>(
    p: Measured<T>,
    t: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let r = region1_core(
        &[p.value(), t.value()],
        &[p.std_dev(), t.std_dev()],
        None,
        false,
    )?;
    Ok(to_state(r))
}

/// State of liquid water in region 1 from arrays of values and standard deviations, with the gradient of each field with
/// respect to `[p, t]` (also for an exact input).
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`crate::region1::region1`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::region1::region1`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region1::region1_propagate;
/// let r = region1_propagate(&[10.0_f64, 500.0], &[0.0, 0.0], None)?;
/// assert!(r[5].as_ref().is_ok_and(|x| x.gradient[1] != 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region1_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    region1_core(value, std_dev, corr, true)
}

/// State of steam in region 2 with the uncertainty of `p` (`MPa`) and `t` (K).
///
/// Gives all ten fields of [`crate::region2::region2`], each with its standard deviation. The values
/// have the same bits as the plain call. A nominal point within 2 standard deviations of a range limit (`0 < p <= 100`, `273.15 <= t <= 1073.15`) gives the `near_limit` warning.
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`crate::region2::region2`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::region2::region2`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region2::region2_u;
/// use ricemath_steam::uncertain::Measured;
/// let s = region2_u(Measured::new(1.0_f64, 0.01)?, Measured::new(500.0, 1.0)?)?;
/// assert!(s.h.is_ok_and(|x| x.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region2_u<T: Float>(
    p: Measured<T>,
    t: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let r = region2_core(
        &[p.value(), t.value()],
        &[p.std_dev(), t.std_dev()],
        None,
        false,
    )?;
    Ok(to_state(r))
}

/// State of steam in region 2 from arrays of values and standard deviations, with the gradient of each field with
/// respect to `[p, t]` (also for an exact input).
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`crate::region2::region2`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::region2::region2`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region2::region2_propagate;
/// let r = region2_propagate(&[1.0_f64, 500.0], &[0.0, 0.0], None)?;
/// assert!(r[5].as_ref().is_ok_and(|x| x.gradient[1] != 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region2_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    region2_core(value, std_dev, corr, true)
}

/// State of metastable steam with the uncertainty of `p` (`MPa`) and `t` (K).
///
/// Gives all ten fields of [`crate::region2_metastable::region2_metastable`], each with its standard deviation. The values
/// have the same bits as the plain call. The warning `near_limit` names `p` or `t` when it is within 2 standard deviations of its range; the limits of `t` are those at the nominal `p` (the 5% moisture line and saturation).
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`crate::region2_metastable::region2_metastable`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::region2_metastable::region2_metastable`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region2_metastable::region2_metastable_u;
/// use ricemath_steam::uncertain::Measured;
/// let s = region2_metastable_u(Measured::new(1.0_f64, 0.01)?, Measured::new(450.0, 1.0)?)?;
/// assert!(s.h.is_ok_and(|x| x.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region2_metastable_u<T: Float>(
    p: Measured<T>,
    t: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let r = meta_core(
        &[p.value(), t.value()],
        &[p.std_dev(), t.std_dev()],
        None,
        false,
    )?;
    Ok(to_state(r))
}

/// State of metastable steam from arrays of values and standard deviations, with the gradient of each field with
/// respect to `[p, t]` (also for an exact input).
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`crate::region2_metastable::region2_metastable`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::region2_metastable::region2_metastable`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region2_metastable::region2_metastable_propagate;
/// let r = region2_metastable_propagate(&[1.0_f64, 450.0], &[0.0, 0.0], None)?;
/// assert!(r[5].as_ref().is_ok_and(|x| x.gradient[1] != 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region2_metastable_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    meta_core(value, std_dev, corr, true)
}

/// Saturation pressure with the uncertainty of `t` (K).
///
/// The value has the same bits as [`crate::region4::saturation_pressure`]. A warning `near_limit` names `t` when `t` plus or minus 2 standard deviations leaves 273.15 K to 647.096 K.
///
/// # Usage
///
/// Use this when `t` has an uncertainty; call [`crate::region4::saturation_pressure`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::region4::saturation_pressure`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region4::saturation_pressure_u;
/// use ricemath_steam::uncertain::Measured;
/// let r = saturation_pressure_u(Measured::new(373.15_f64, 0.01)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturation_pressure_u<T: Float>(t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let r = sat_p_one(&[t.value()], &[t.std_dev()], None, false)?;
    Ok(r.output)
}

/// Saturation pressure from arrays of values and standard deviations, with the gradient.
///
/// # Usage
///
/// Use this when `t` has an uncertainty; call [`crate::region4::saturation_pressure`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::region4::saturation_pressure`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region4::saturation_pressure_propagate;
/// let r = saturation_pressure_propagate(&[373.15_f64], &[0.0], None)?;
/// assert!(r.gradient[0] != 0.0 && r.output.std_dev == 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturation_pressure_propagate<T: Float>(
    value: &[T; 1],
    std_dev: &[T; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    sat_p_one(value, std_dev, corr, true)
}

/// Saturation pressure slope with the uncertainty of `t` (K).
///
/// The value has the same bits as [`crate::region4::saturation_pressure_slope`]. A warning `near_limit` names `t` when `t` plus or minus 2 standard deviations leaves 273.15 K to 647.096 K. The formula has no seam at 595 K: both sides are the same equation.
///
/// # Usage
///
/// Use this when `t` has an uncertainty; call [`crate::region4::saturation_pressure_slope`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::region4::saturation_pressure_slope`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region4::saturation_pressure_slope_u;
/// use ricemath_steam::uncertain::Measured;
/// let r = saturation_pressure_slope_u(Measured::new(373.15_f64, 0.01)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturation_pressure_slope_u<T: Float>(
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let r = sat_ps_one(&[t.value()], &[t.std_dev()], None, false)?;
    Ok(r.output)
}

/// Saturation pressure slope from arrays of values and standard deviations, with the gradient.
///
/// # Usage
///
/// Use this when `t` has an uncertainty; call [`crate::region4::saturation_pressure_slope`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::region4::saturation_pressure_slope`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region4::saturation_pressure_slope_propagate;
/// let r = saturation_pressure_slope_propagate(&[373.15_f64], &[0.0], None)?;
/// assert!(r.gradient[0] != 0.0 && r.output.std_dev == 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturation_pressure_slope_propagate<T: Float>(
    value: &[T; 1],
    std_dev: &[T; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    sat_ps_one(value, std_dev, corr, true)
}

/// Saturation temperature with the uncertainty of `p` (`MPa`).
///
/// The value has the same bits as [`crate::region4::saturation_temperature`]. A warning `near_limit` names `p` when `p` plus or minus 2 standard deviations leaves 0.000611212 to 22.064 `MPa`. The slope is the implicit derivative `1 / (dp/dT)`.
///
/// # Usage
///
/// Use this when `p` has an uncertainty; call [`crate::region4::saturation_temperature`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::region4::saturation_temperature`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region4::saturation_temperature_u;
/// use ricemath_steam::uncertain::Measured;
/// let r = saturation_temperature_u(Measured::new(0.1_f64, 0.01)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturation_temperature_u<T: Float>(p: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let r = sat_t_one(&[p.value()], &[p.std_dev()], None, false)?;
    Ok(r.output)
}

/// Saturation temperature from arrays of values and standard deviations, with the gradient.
///
/// # Usage
///
/// Use this when `p` has an uncertainty; call [`crate::region4::saturation_temperature`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::region4::saturation_temperature`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region4::saturation_temperature_propagate;
/// let r = saturation_temperature_propagate(&[0.1_f64], &[0.0], None)?;
/// assert!(r.gradient[0] != 0.0 && r.output.std_dev == 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturation_temperature_propagate<T: Float>(
    value: &[T; 1],
    std_dev: &[T; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    sat_t_one(value, std_dev, corr, true)
}

/// Saturation temperature slope with the uncertainty of `p` (`MPa`).
///
/// The value has the same bits as [`crate::region4::saturation_temperature_slope`]. A warning `near_limit` names `p` when `p` plus or minus 2 standard deviations leaves 0.000611212 to 22.064 `MPa`.
///
/// # Usage
///
/// Use this when `p` has an uncertainty; call [`crate::region4::saturation_temperature_slope`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::region4::saturation_temperature_slope`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region4::saturation_temperature_slope_u;
/// use ricemath_steam::uncertain::Measured;
/// let r = saturation_temperature_slope_u(Measured::new(0.1_f64, 0.01)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturation_temperature_slope_u<T: Float>(
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let r = sat_ts_one(&[p.value()], &[p.std_dev()], None, false)?;
    Ok(r.output)
}

/// Saturation temperature slope from arrays of values and standard deviations, with the gradient.
///
/// # Usage
///
/// Use this when `p` has an uncertainty; call [`crate::region4::saturation_temperature_slope`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::region4::saturation_temperature_slope`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region4::saturation_temperature_slope_propagate;
/// let r = saturation_temperature_slope_propagate(&[0.1_f64], &[0.0], None)?;
/// assert!(r.gradient[0] != 0.0 && r.output.std_dev == 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturation_temperature_slope_propagate<T: Float>(
    value: &[T; 1],
    std_dev: &[T; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    sat_ts_one(value, std_dev, corr, true)
}

/// Vaporization enthalpy with the uncertainty of `t` (K).
///
/// The value has the same bits as [`crate::region4::vaporization_enthalpy`]. A warning `near_limit` names `t` when `t` plus or minus 2 standard deviations leaves 273.15 K to 623.15 K. The pressure follows the saturation line.
///
/// # Usage
///
/// Use this when `t` has an uncertainty; call [`crate::region4::vaporization_enthalpy`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::region4::vaporization_enthalpy`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region4::vaporization_enthalpy_u;
/// use ricemath_steam::uncertain::Measured;
/// let r = vaporization_enthalpy_u(Measured::new(373.15_f64, 0.01)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn vaporization_enthalpy_u<T: Float>(t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let r = vap_one(&[t.value()], &[t.std_dev()], None, false)?;
    Ok(r.output)
}

/// Vaporization enthalpy from arrays of values and standard deviations, with the gradient.
///
/// # Usage
///
/// Use this when `t` has an uncertainty; call [`crate::region4::vaporization_enthalpy`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::region4::vaporization_enthalpy`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region4::vaporization_enthalpy_propagate;
/// let r = vaporization_enthalpy_propagate(&[373.15_f64], &[0.0], None)?;
/// assert!(r.gradient[0] != 0.0 && r.output.std_dev == 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn vaporization_enthalpy_propagate<T: Float>(
    value: &[T; 1],
    std_dev: &[T; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    vap_one(value, std_dev, corr, true)
}

/// Dielectric constant with the uncertainty of `t` (K) and `rho` (kg/m^3).
///
/// The value has the same bits as [`crate::dielectric::dielectric_constant`]. A warning `near_limit` names the
/// input that is within 2 standard deviations of its range.
///
/// # Usage
///
/// Use this when an input has an uncertainty; call [`crate::dielectric::dielectric_constant`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::dielectric::dielectric_constant`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::dielectric::dielectric_constant_u;
/// use ricemath_steam::uncertain::Measured;
/// let r = dielectric_constant_u(Measured::new(298.15_f64, 0.1)?, Measured::new(997.0, 1.0)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn dielectric_constant_u<T: Float>(
    t: Measured<T>,
    rho: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let r = dielectric_core(
        &[t.value(), rho.value()],
        &[t.std_dev(), rho.std_dev()],
        None,
        false,
    )?;
    Ok(r.output)
}

/// Dielectric constant from arrays of values and standard deviations, with the gradient with respect to
/// `[t, rho]`.
///
/// # Usage
///
/// Use this when an input has an uncertainty; call [`crate::dielectric::dielectric_constant`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::dielectric::dielectric_constant`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::dielectric::dielectric_constant_propagate;
/// let r = dielectric_constant_propagate(&[298.15_f64, 997.0], &[0.0; 2], None)?;
/// assert!(r.gradient[1] > 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn dielectric_constant_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    dielectric_core(value, std_dev, corr, true)
}

/// Refractive index with the uncertainty of `t` (K), `rho` (kg/m^3) and `wavelength` (um).
///
/// The value has the same bits as [`crate::refractive::refractive_index`]. A warning `near_limit` names the
/// input that is within 2 standard deviations of its range.
///
/// # Usage
///
/// Use this when an input has an uncertainty; call [`crate::refractive::refractive_index`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::refractive::refractive_index`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::refractive::refractive_index_u;
/// use ricemath_steam::uncertain::Measured;
/// let r = refractive_index_u(Measured::new(298.15_f64, 0.1)?, Measured::new(997.0, 1.0)?, Measured::new(0.589, 0.001)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn refractive_index_u<T: Float>(
    t: Measured<T>,
    rho: Measured<T>,
    wavelength: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let r = refractive_core(
        &[t.value(), rho.value(), wavelength.value()],
        &[t.std_dev(), rho.std_dev(), wavelength.std_dev()],
        None,
        false,
    )?;
    Ok(r.output)
}

/// Refractive index from arrays of values and standard deviations, with the gradient with respect to
/// `[t, rho, wavelength]`.
///
/// # Usage
///
/// Use this when an input has an uncertainty; call [`crate::refractive::refractive_index`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::refractive::refractive_index`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::refractive::refractive_index_propagate;
/// let r = refractive_index_propagate(&[298.15_f64, 997.0, 0.589], &[0.0; 3], None)?;
/// assert!(r.gradient[1] > 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn refractive_index_propagate<T: Float>(
    value: &[T; 3],
    std_dev: &[T; 3],
    corr: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    refractive_core(value, std_dev, corr, true)
}
