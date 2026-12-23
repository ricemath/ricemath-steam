//! The `_u` and `_propagate` forms of `quality_ph`, `quality_ps` and `wet_properties_px`.
//!
//! The saturated phases depend on `p` through the saturation temperature, so the derivative of
//! each phase property is the total derivative along the saturation line. The mixture is linear
//! in `x`, and the quality is linear in `h` or `s`: no seam lies inside the range.

use super::{
    Dual, Float, Measured, PropField, Reg, UncertainError, check_inputs, near_limit, outputs, rd,
    state_duals,
};
use crate::uncertain::{Field, Propagated, Uncertain};

/// The saturated liquid and vapor duals `[v, u, h, s]` at pressure `p` (variable 0 of 2).
fn phases(p: f64, t: f64) -> ([Dual<2>; 4], [Dual<2>; 4]) {
    let pv = Dual::<2>::var(p, 0);
    let slope = crate::region4::pressure_slope(t);
    let tv = Dual::<2> {
        v: t,
        d: [1.0 / slope, 0.0],
    };
    let pick = |d: [Dual<2>; 10]| [d[3], d[4], d[5], d[6]];
    (
        pick(state_duals(Reg::One, pv, tv)),
        pick(state_duals(Reg::Two, pv, tv)),
    )
}

fn pressure_bounds<T: Float>() -> (f64, f64) {
    (
        rd::<T>(crate::region4::pressure(273.15)),
        rd::<T>(crate::region4::pressure(623.15)),
    )
}

fn quality_core<T: Float>(
    entropy: bool,
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let name = if entropy { "s" } else { "h" };
    let u = [std_dev[0].to_f64(), std_dev[1].to_f64()];
    check_inputs(&u, &["p", name], corr)?;
    let plain = if entropy {
        crate::select::quality_ps(value[0], value[1])?
    } else {
        crate::select::quality_ph(value[0], value[1])?
    };
    let (p, y) = (value[0].to_f64(), value[1].to_f64());
    let (liquid, vapor) = crate::select::wet_phases(p)?;
    let (lo, hi) = phases(p, liquid.t);
    let ([_, _, ha, sa], [_, _, hb, sb]) = (lo, hi);
    let (a, b) = if entropy { (sa, sb) } else { (ha, hb) };
    let q = (Dual::<2>::var(y, 1) - a) / (b - a);
    let (pmin, pmax) = pressure_bounds::<T>();
    let (ya, yb) = if entropy {
        (liquid.s, vapor.s)
    } else {
        (liquid.h, vapor.h)
    };
    let warning =
        near_limit("p", p, u[0], pmin, pmax).or_else(|| near_limit(name, y, u[1], ya, yb));
    let [r] = outputs::<T, 2, 1>(&[q], None, &[plain], &u, corr, warning, strict)?;
    r.map_err(UncertainError::Unavailable)
}

/// The vapor quality from pressure `p` (`MPa`) and enthalpy `h` (kJ/kg), with the uncertainty of
/// both inputs.
///
/// The value has the same bits as [`crate::select::quality_ph`]. A nominal point within 2
/// standard deviations of the pressure range or of an end of the two-phase range gives the
/// `near_limit` warning.
///
/// # Usage
///
/// Use this when `p` or `h` has an uncertainty; call [`crate::select::quality_ph`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`], [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
///
/// # See also
///
/// [`crate::select::quality_ph`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::quality_ph_u;
/// use ricemath_steam::uncertain::Measured;
/// let q = quality_ph_u(Measured::new(1.0_f64, 0.001)?, Measured::new(1500.0, 5.0)?)?;
/// assert!(q.std_dev > 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn quality_ph_u<T: Float>(
    p: Measured<T>,
    h: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let r = quality_core(
        false,
        &[p.value(), h.value()],
        &[p.std_dev(), h.std_dev()],
        None,
        false,
    )?;
    Ok(r.output)
}

/// The vapor quality from pressure and enthalpy, from arrays, with the gradient with respect to
/// `[p, h]`.
///
/// # Usage
///
/// Use this when `p` or `h` has an uncertainty; call [`crate::select::quality_ph`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::select::quality_ph`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::quality_ph_propagate;
/// let r = quality_ph_propagate(&[1.0_f64, 1500.0], &[0.0, 0.0], None)?;
/// assert!(r.gradient[1] > 0.0 && r.output.std_dev == 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn quality_ph_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    quality_core(false, value, std_dev, corr, true)
}

/// The vapor quality from pressure `p` (`MPa`) and entropy `s` (kJ/(kg K)), with the uncertainty
/// of both inputs.
///
/// Same method as [`quality_ph_u`], for [`crate::select::quality_ps`].
///
/// # Usage
///
/// Use this when `p` or `s` has an uncertainty; call [`crate::select::quality_ps`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`], [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
///
/// # See also
///
/// [`crate::select::quality_ps`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::quality_ps_u;
/// use ricemath_steam::uncertain::Measured;
/// let q = quality_ps_u(Measured::new(1.0_f64, 0.001)?, Measured::new(4.0, 0.01)?)?;
/// assert!(q.std_dev > 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn quality_ps_u<T: Float>(
    p: Measured<T>,
    s: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let r = quality_core(
        true,
        &[p.value(), s.value()],
        &[p.std_dev(), s.std_dev()],
        None,
        false,
    )?;
    Ok(r.output)
}

/// The vapor quality from pressure and entropy, from arrays, with the gradient with respect to
/// `[p, s]`.
///
/// # Usage
///
/// Use this when `p` or `s` has an uncertainty; call [`crate::select::quality_ps`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::select::quality_ps`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::quality_ps_propagate;
/// let r = quality_ps_propagate(&[1.0_f64, 4.0], &[0.0, 0.0], None)?;
/// assert!(r.gradient[1] > 0.0 && r.output.std_dev == 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn quality_ps_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    quality_core(true, value, std_dev, corr, true)
}

fn wet_core<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<[PropField<T, 2>; 4], UncertainError> {
    let u = [std_dev[0].to_f64(), std_dev[1].to_f64()];
    check_inputs(&u, &["p", "x"], corr)?;
    let plain = crate::select::wet_properties_px(value[0], value[1])?;
    let (p, x) = (value[0].to_f64(), value[1].to_f64());
    let (liquid, _) = crate::select::wet_phases(p)?;
    let (lo, hi) = phases(p, liquid.t);
    let xv = Dual::<2>::var(x, 1);
    let mut nom = lo;
    for ((n, a), b) in nom.iter_mut().zip(lo).zip(hi) {
        *n = a + xv * (b - a);
    }
    let (pmin, pmax) = pressure_bounds::<T>();
    let warning =
        near_limit("p", p, u[0], pmin, pmax).or_else(|| near_limit("x", x, u[1], 0.0, 1.0));
    outputs::<T, 2, 4>(&nom, None, &plain, &u, corr, warning, strict)
}

/// The specific volume, internal energy, enthalpy and entropy of wet steam at pressure `p` (`MPa`)
/// and quality `x`, with the uncertainty of both inputs.
///
/// The result is `[v, u, h, s]` as in [`crate::select::wet_properties_px`], each with its
/// standard deviation. The derivative with respect to `p` follows the saturation line.
///
/// # Usage
///
/// Use this when `p` or `x` has an uncertainty; call [`crate::select::wet_properties_px`] when
/// not.
///
/// # Errors
///
/// [`UncertainError::Plain`], [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
///
/// # See also
///
/// [`crate::select::wet_properties_px`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::wet_properties_px_u;
/// use ricemath_steam::uncertain::Measured;
/// let r = wet_properties_px_u(Measured::new(1.0_f64, 0.001)?, Measured::new(0.5, 0.01)?)?;
/// assert!(r[2].is_ok_and(|h| h.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn wet_properties_px_u<T: Float>(
    p: Measured<T>,
    x: Measured<T>,
) -> Result<[Field<T>; 4], UncertainError> {
    let r = wet_core(
        &[p.value(), x.value()],
        &[p.std_dev(), x.std_dev()],
        None,
        false,
    )?;
    Ok(r.map(|f| f.map(|o| o.output)))
}

/// Wet steam properties from arrays, with the gradient with respect to `[p, x]`.
///
/// # Usage
///
/// Use this when `p` or `x` has an uncertainty; call [`crate::select::wet_properties_px`] when
/// not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::select::wet_properties_px`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::wet_properties_px_propagate;
/// let r = wet_properties_px_propagate(&[1.0_f64, 0.5], &[0.0, 0.0], None)?;
/// assert!(r[2].as_ref().is_ok_and(|h| h.gradient[1] > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn wet_properties_px_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<[PropField<T, 2>; 4], UncertainError> {
    wet_core(value, std_dev, corr, true)
}
