//! The `_u` and `_propagate` forms of region 3 and region 5. The plain functions do not use this
//! module.
//!
//! The values come from the plain functions (same bits). The derivatives are exact: the third
//! derivatives of the region 3 Helmholtz function by term, forward mode through the formulas, and
//! the implicit derivative of the equation `p(rho, t) = p` (or `p(rho, t) = ps(t)`) for the
//! functions that solve for the density. Neither region has an interior formula seam
//! (`docs/uncertainty-scope.md`); the bracket changes and the bisection end of the root search
//! have no effect on the derivative. A nominal point within 2 standard deviations of a range
//! limit gives the `near_limit` warning.

use crate::dual::Dual;
use crate::float::Float;
use crate::region3::{N1, TABLE};
use crate::region5::falling;
use crate::series::powi;
use crate::state::R;
use crate::steam_u::{
    PropField, Reg, UncertainState, outputs, rd, state_array, state_duals, to_state,
};
use crate::uncertain::{Measured, UncertainError, check_inputs, near_limit};

type D1 = Dual<1>;
type D2 = Dual<2>;

fn stds<T: Float, const K: usize>(s: &[T; K]) -> [f64; K] {
    let mut u = [0.0; K];
    for (o, x) in u.iter_mut().zip(s) {
        *o = x.to_f64();
    }
    u
}

/// `d^a/ddelta^a d^b/dtau^b` of the region 3 Helmholtz function `f(delta, tau)`.
fn helm(a: i32, b: i32, delta: f64, tau: f64) -> f64 {
    let mut sum = 0.0;
    if b == 0 {
        sum += if a == 0 {
            N1 * libm::log(delta)
        } else {
            let sign = if a % 2 == 1 { 1.0 } else { -1.0 };
            sign * N1 * falling(a - 1, a - 1) / powi(delta, a)
        };
    }
    for &(i, j, n) in &TABLE {
        sum += n * falling(i, a) * falling(j, b) * powi(delta, i - a) * powi(tau, j - b);
    }
    sum
}

/// The ten state fields `[p, t, rho, v, u, h, s, cp, cv, w]` of region 3 with derivatives.
pub(crate) fn region3_duals<const N: usize>(rho: Dual<N>, t: Dual<N>) -> [Dual<N>; 10] {
    let delta = rho / Dual::c(322.0);
    let tau = Dual::c(647.096) / t;
    let h = |a: i32, b: i32| {
        Dual::chain2(
            helm(a, b, delta.v, tau.v),
            helm(a + 1, b, delta.v, tau.v),
            delta,
            helm(a, b + 1, delta.v, tau.v),
            tau,
        )
    };
    let (f, fd, fdd, ft, ftt, fdt) = (h(0, 0), h(1, 0), h(2, 0), h(0, 1), h(0, 2), h(1, 1));
    let rt = Dual::c(R) * t;
    let tt = tau * tau;
    let b = delta * fd - delta * tau * fdt;
    let c = Dual::c(2.0) * delta * fd + delta * delta * fdd;
    [
        rho * rt * (delta * fd) / Dual::c(1000.0),
        t,
        rho,
        Dual::c(1.0) / rho,
        rt * (tau * ft),
        rt * (tau * ft + delta * fd),
        Dual::c(R) * (tau * ft - f),
        Dual::c(R) * (b * b / c - tt * ftt),
        -(Dual::c(R) * (tt * ftt)),
        (Dual::c(1000.0) * rt * (c - b * b / (tt * ftt))).sqrt(),
    ]
}

fn region3_core<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["rho", "t"], corr)?;
    let plain = crate::region3::region3(value[0], value[1])?;
    let (rho, t) = (value[0].to_f64(), value[1].to_f64());
    let w = near_limit("rho", rho, u[0], 0.0, f64::INFINITY)
        .or_else(|| near_limit("t", t, u[1], rd::<T>(623.15), rd::<T>(863.15)));
    let nom = region3_duals(D2::var(rho, 0), D2::var(t, 1));
    outputs(&nom, None, &state_array(&plain), &u, corr, w, strict)
}

fn region3_pt_core<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["p", "t"], corr)?;
    let plain = crate::region3::region3_pt(value[0], value[1])?;
    let (p, t) = (value[0].to_f64(), value[1].to_f64());
    let rho = crate::region3::region3_pt::<f64>(p, t)?.rho;
    // Implicit derivative of p(rho, t) = p: drho/dp = 1/p_rho, drho/dt = -p_t/p_rho.
    let pd = region3_duals(D2::var(rho, 0), D2::var(t, 1))[0];
    let (p_rho, p_t) = (pd.d[0], pd.d[1]);
    let rho_d = D2 {
        v: rho,
        d: [1.0 / p_rho, -p_t / p_rho],
    };
    let tv = D2::var(t, 1);
    let mut nom = region3_duals(rho_d, tv);
    nom[0] = D2::var(p, 0);
    let lo = crate::b23::pressure(t).max(0.0);
    let w = near_limit("p", p, u[0], rd::<T>(lo), rd::<T>(100.0))
        .or_else(|| near_limit("t", t, u[1], rd::<T>(647.096), rd::<T>(863.15)));
    outputs(&nom, None, &state_array(&plain), &u, corr, w, strict)
}

fn saturated_core<T: Float>(
    value: &[T; 1],
    std_dev: &[T; 1],
    liquid: bool,
    strict: bool,
) -> Result<[PropField<T, 1>; 10], UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["t"], None)?;
    let plain = if liquid {
        crate::region3::saturated_liquid_region3(value[0])?
    } else {
        crate::region3::saturated_vapor_region3(value[0])?
    };
    let t = value[0].to_f64();
    let rho = if liquid {
        crate::region3::saturated_liquid_region3::<f64>(t)?.rho
    } else {
        crate::region3::saturated_vapor_region3::<f64>(t)?.rho
    };
    // Implicit derivative of p(rho, t) = ps(t): drho/dt = (ps' - p_t)/p_rho.
    let pd = region3_duals(D2::var(rho, 0), D2::var(t, 1))[0];
    let slope = crate::region4::pressure_slope(t);
    let rho_d = D1 {
        v: rho,
        d: [(slope - pd.d[1]) / pd.d[0]],
    };
    let mut nom = region3_duals(rho_d, D1::var(t, 0));
    nom[0] = D1 {
        v: crate::region4::pressure(t),
        d: [slope],
    };
    let w = near_limit("t", t, u[0], rd::<T>(623.15), rd::<T>(647.0));
    outputs(&nom, None, &state_array(&plain), &u, None, w, strict)
}

fn region5_core<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["p", "t"], corr)?;
    let plain = crate::region5::region5(value[0], value[1])?;
    let (p, t) = (value[0].to_f64(), value[1].to_f64());
    let w = near_limit("p", p, u[0], 0.0, rd::<T>(50.0))
        .or_else(|| near_limit("t", t, u[1], rd::<T>(1073.15), rd::<T>(2273.15)));
    let nom = state_duals(Reg::Five, D2::var(p, 0), D2::var(t, 1));
    outputs(&nom, None, &state_array(&plain), &u, corr, w, strict)
}

/// State of water in region 3 from the density `rho` (kg/m³) and the temperature `t` (K), with the
/// uncertainty of both inputs.
///
/// Gives all ten fields of [`crate::region3::region3`], each with its standard deviation. The values
/// have the same bits as the plain call. A nominal point within 2 standard deviations of a range
/// limit (`rho > 0`, `623.15 <= t <= 863.15`) gives the `near_limit` warning. Near the critical
/// point an output whose slope is not finite is unavailable.
///
/// # Usage
///
/// Use this when `rho` or `t` has an uncertainty; call [`crate::region3::region3`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::region3::region3`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region3::region3_u;
/// use ricemath_steam::uncertain::Measured;
/// let s = region3_u(Measured::new(500.0_f64, 1.0)?, Measured::new(650.0, 0.5)?)?;
/// assert!(s.h.is_ok_and(|x| x.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region3_u<T: Float>(
    rho: Measured<T>,
    t: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let r = region3_core(
        &[rho.value(), t.value()],
        &[rho.std_dev(), t.std_dev()],
        None,
        false,
    )?;
    Ok(to_state(r))
}

/// State of water in region 3 from arrays of values and standard deviations of `[rho, t]`, with the
/// gradient of each field with respect to `[rho, t]` (also for an exact input).
///
/// # Usage
///
/// Use this when `rho` or `t` has an uncertainty; call [`crate::region3::region3`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::region3::region3`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region3::region3_propagate;
/// let r = region3_propagate(&[500.0_f64, 650.0], &[0.0, 0.0], None)?;
/// assert!(r[5].as_ref().is_ok_and(|x| x.gradient[1] != 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region3_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    region3_core(value, std_dev, corr, true)
}

/// Supercritical state of water in region 3 from the pressure `p` (`MPa`) and the temperature `t`
/// (K), with the uncertainty of both inputs.
///
/// The density has the implicit derivative of the equation that the root search solves. A nominal
/// point within 2 standard deviations of a range limit (`0 < p <= 100`, `p >= B23(t)`,
/// `647.096 <= t <= 863.15`) gives the `near_limit` warning. At the critical point the slope of the
/// density is not finite and the outputs that need it are unavailable.
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`crate::region3::region3_pt`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::region3::region3_pt`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region3::region3_pt_u;
/// use ricemath_steam::uncertain::Measured;
/// let s = region3_pt_u(Measured::new(100.0_f64, 0.1)?, Measured::new(700.0, 1.0)?)?;
/// assert!(s.rho.is_ok_and(|x| x.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region3_pt_u<T: Float>(
    p: Measured<T>,
    t: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let r = region3_pt_core(
        &[p.value(), t.value()],
        &[p.std_dev(), t.std_dev()],
        None,
        false,
    )?;
    Ok(to_state(r))
}

/// Supercritical state in region 3 from arrays of values and standard deviations of `[p, t]`, with
/// the gradient of each field with respect to `[p, t]` (also for an exact input).
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`crate::region3::region3_pt`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::region3::region3_pt`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region3::region3_pt_propagate;
/// let r = region3_pt_propagate(&[100.0_f64, 700.0], &[0.0, 0.0], None)?;
/// assert!(r[2].as_ref().is_ok_and(|x| x.gradient[0] != 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region3_pt_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    region3_pt_core(value, std_dev, corr, true)
}

/// Saturated liquid in region 3 at the temperature `t` (K), with its uncertainty.
///
/// The density has the implicit derivative of `p(rho, t) = ps(t)`. A nominal point within 2 standard
/// deviations of `623.15 <= t <= 647.0` gives the `near_limit` warning. Near 647 K the slope of the
/// density is not finite and the outputs that need it are unavailable.
///
/// # Usage
///
/// Use this when `t` has an uncertainty; call [`crate::region3::saturated_liquid_region3`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::region3::saturated_liquid_region3`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region3::saturated_liquid_region3_u;
/// use ricemath_steam::uncertain::Measured;
/// let s = saturated_liquid_region3_u(Measured::new(640.0_f64, 0.1)?)?;
/// assert!(s.rho.is_ok_and(|x| x.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturated_liquid_region3_u<T: Float>(
    t: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let r = saturated_core(&[t.value()], &[t.std_dev()], true, false)?;
    Ok(to_state(r))
}

/// Saturated liquid in region 3 from arrays of value and standard deviation of `[t]`, with the
/// gradient of each field with respect to `[t]` (also for an exact input).
///
/// # Usage
///
/// Use this when `t` has an uncertainty; call [`crate::region3::saturated_liquid_region3`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`] or the plain error.
///
/// # See also
///
/// [`crate::region3::saturated_liquid_region3`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region3::saturated_liquid_region3_propagate;
/// let r = saturated_liquid_region3_propagate(&[640.0_f64], &[0.0])?;
/// assert!(r[2].as_ref().is_ok_and(|x| x.gradient[0] < 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturated_liquid_region3_propagate<T: Float>(
    value: &[T; 1],
    std_dev: &[T; 1],
) -> Result<[PropField<T, 1>; 10], UncertainError> {
    saturated_core(value, std_dev, true, true)
}

/// Saturated vapor in region 3 at the temperature `t` (K), with its uncertainty.
///
/// The density has the implicit derivative of `p(rho, t) = ps(t)`. A nominal point within 2 standard
/// deviations of `623.15 <= t <= 647.0` gives the `near_limit` warning. Near 647 K the slope of the
/// density is not finite and the outputs that need it are unavailable.
///
/// # Usage
///
/// Use this when `t` has an uncertainty; call [`crate::region3::saturated_vapor_region3`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::region3::saturated_vapor_region3`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region3::saturated_vapor_region3_u;
/// use ricemath_steam::uncertain::Measured;
/// let s = saturated_vapor_region3_u(Measured::new(640.0_f64, 0.1)?)?;
/// assert!(s.rho.is_ok_and(|x| x.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturated_vapor_region3_u<T: Float>(
    t: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let r = saturated_core(&[t.value()], &[t.std_dev()], false, false)?;
    Ok(to_state(r))
}

/// Saturated vapor in region 3 from arrays of value and standard deviation of `[t]`, with the
/// gradient of each field with respect to `[t]` (also for an exact input).
///
/// # Usage
///
/// Use this when `t` has an uncertainty; call [`crate::region3::saturated_vapor_region3`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`] or the plain error.
///
/// # See also
///
/// [`crate::region3::saturated_vapor_region3`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region3::saturated_vapor_region3_propagate;
/// let r = saturated_vapor_region3_propagate(&[640.0_f64], &[0.0])?;
/// assert!(r[2].as_ref().is_ok_and(|x| x.gradient[0] > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturated_vapor_region3_propagate<T: Float>(
    value: &[T; 1],
    std_dev: &[T; 1],
) -> Result<[PropField<T, 1>; 10], UncertainError> {
    saturated_core(value, std_dev, false, true)
}

/// State of steam in region 5 with the uncertainty of `p` (`MPa`) and `t` (K).
///
/// Gives all ten fields of [`crate::region5::region5`], each with its standard deviation. The values
/// have the same bits as the plain call. A nominal point within 2 standard deviations of a range
/// limit (`0 < p <= 50`, `1073.15 <= t <= 2273.15`) gives the `near_limit` warning.
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`crate::region5::region5`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::region5::region5`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region5::region5_u;
/// use ricemath_steam::uncertain::Measured;
/// let s = region5_u(Measured::new(1.0_f64, 0.01)?, Measured::new(1500.0, 1.0)?)?;
/// assert!(s.h.is_ok_and(|x| x.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region5_u<T: Float>(
    p: Measured<T>,
    t: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let r = region5_core(
        &[p.value(), t.value()],
        &[p.std_dev(), t.std_dev()],
        None,
        false,
    )?;
    Ok(to_state(r))
}

/// State of steam in region 5 from arrays of values and standard deviations of `[p, t]`, with the
/// gradient of each field with respect to `[p, t]` (also for an exact input).
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`crate::region5::region5`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::region5::region5`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region5::region5_propagate;
/// let r = region5_propagate(&[1.0_f64, 1500.0], &[0.0, 0.0], None)?;
/// assert!(r[5].as_ref().is_ok_and(|x| x.gradient[1] != 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region5_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    region5_core(value, std_dev, corr, true)
}
