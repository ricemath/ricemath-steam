//! The `_u` and `_propagate` forms of `state_ph` and `state_ps`.
//!
//! The temperature is the root of `f(p, T) = x` with `f` the enthalpy or the entropy. Its derivative
//! is the implicit one: `dT/dp = -f_p / f_T` and `dT/dx = 1 / f_T`. The gradient of each output
//! follows by the chain rule through the forward-mode derivatives of the region formula.

use super::{
    Dual, Float, Measured, PropField, UncertainError, UncertainState, Warning, check_inputs,
    near_limit, outputs, reg_of, region_at, state_array, state_duals, to_state,
};

/// Nearness of the enthalpy or entropy `x` to the two ends of the gap between the phases.
fn gap_warning(p: f64, x: f64, u: f64, by_s: bool) -> Option<Warning> {
    let name = if by_s { "s" } else { "h" };
    let low = p <= crate::region4::pressure(623.15);
    let (liquid_end, vapor_start) = if low {
        if p < crate::region4::pressure(273.15) {
            return None;
        }
        let ts = crate::region4::saturation_temperature(p).ok()?;
        (ts, ts)
    } else {
        (623.15, crate::b23::b23_temperature(p).ok()?)
    };
    let prop = |st: crate::state::State<f64>| if by_s { st.s } else { st.h };
    let a = crate::region1::eval::<f64>(p, liquid_end).ok().map(prop)?;
    let b = crate::region2::eval::<f64>(p, vapor_start).ok().map(prop)?;
    near_limit(name, x, u, a, b)
}

fn inverse_core<T: Float>(
    by_s: bool,
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    let u = [std_dev[0].to_f64(), std_dev[1].to_f64()];
    check_inputs(&u, &["p", if by_s { "s" } else { "h" }], corr)?;
    let plain = if by_s {
        crate::select::state_ps(value[0], value[1])?
    } else {
        crate::select::state_ph(value[0], value[1])?
    };
    let (p0, x0) = (value[0].to_f64(), value[1].to_f64());
    let exact = if by_s {
        crate::select::state_ps::<f64>(p0, x0)?
    } else {
        crate::select::state_ph::<f64>(p0, x0)?
    };
    let (p, x, t) = (value[0].to_f64(), value[1].to_f64(), exact.t);
    let reg = reg_of(region_at(p, t))?;
    let d = state_duals(reg, Dual::<2>::var(p, 0), Dual::<2>::var(t, 1));
    let [_, _, _, _, _, fh, fs, _, _, _] = d;
    let fx = if by_s { fs } else { fh };
    let tdual = Dual::<2> {
        v: t,
        d: [-fx.d[0] / fx.d[1], 1.0 / fx.d[1]],
    };
    let nom = state_duals(reg, Dual::<2>::var(p, 0), tdual);
    let warning = near_limit("p", p, u[0], 0.0, 100.0).or_else(|| gap_warning(p, x, u[1], by_s));
    outputs::<T, 2, 10>(&nom, None, &state_array(&plain), &u, corr, warning, strict)
}

/// The state at pressure `p` (`MPa`) and enthalpy `h` (kJ/kg), with the uncertainty of both.
///
/// Gives all ten fields of [`crate::select::state_ph`], each with its standard deviation, from
/// the implicit derivative of the equation that the plain call solves for the temperature.
///
/// # Usage
///
/// Use this when `p` or `h` has an uncertainty; call [`crate::select::state_ph`] when not. A
/// nominal point within 2 standard deviations of the gap between the phases gives `near_limit`.
///
/// # Errors
///
/// [`UncertainError::Plain`], [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
///
/// # See also
///
/// [`crate::select::state_ph`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::state_ph_u;
/// use ricemath_steam::uncertain::Measured;
/// let s = state_ph_u(Measured::new(10.0_f64, 0.01)?, Measured::new(2000.0, 5.0)?)?;
/// assert!(s.t.is_ok_and(|x| x.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn state_ph_u<T: Float>(
    p: Measured<T>,
    h: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let v = [p.value(), h.value()];
    let s = [p.std_dev(), h.std_dev()];
    Ok(to_state(inverse_core(false, &v, &s, None, false)?))
}

/// The state from `(p, h)` as arrays, with the gradient with respect to `[p, h]`.
///
/// # Usage
///
/// Use this when `p` or `h` has an uncertainty; call [`crate::select::state_ph`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::select::state_ph`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::state_ph_propagate;
/// let r = state_ph_propagate(&[10.0_f64, 2000.0], &[0.0, 0.0], None)?;
/// assert!(r[1].as_ref().is_ok_and(|x| x.gradient[1] > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn state_ph_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    inverse_core(false, value, std_dev, corr, true)
}

/// The state at pressure `p` (`MPa`) and entropy `s` (kJ/(kg K)), with the uncertainty of both.
///
/// Same method as [`state_ph_u`], for [`crate::select::state_ps`].
///
/// # Usage
///
/// Use this when `p` or `s` has an uncertainty; call [`crate::select::state_ps`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`], [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
///
/// # See also
///
/// [`crate::select::state_ps`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::state_ps_u;
/// use ricemath_steam::uncertain::Measured;
/// let s = state_ps_u(Measured::new(10.0_f64, 0.01)?, Measured::new(5.5, 0.01)?)?;
/// assert!(s.t.is_ok_and(|x| x.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn state_ps_u<T: Float>(
    p: Measured<T>,
    s: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let v = [p.value(), s.value()];
    let sd = [p.std_dev(), s.std_dev()];
    Ok(to_state(inverse_core(true, &v, &sd, None, false)?))
}

/// The state from `(p, s)` as arrays, with the gradient with respect to `[p, s]`.
///
/// # Usage
///
/// Use this when `p` or `s` has an uncertainty; call [`crate::select::state_ps`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::select::state_ps`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::state_ps_propagate;
/// let r = state_ps_propagate(&[10.0_f64, 5.5], &[0.0, 0.0], None)?;
/// assert!(r[1].as_ref().is_ok_and(|x| x.gradient[1] > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn state_ps_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    inverse_core(true, value, std_dev, corr, true)
}
