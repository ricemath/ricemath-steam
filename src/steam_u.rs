//! The `_u` and `_propagate` forms of the state selectors (`select` and `region5`).
//!
//! The functions are re-exported from `select` and `region5`. The derivatives are exact: forward
//! mode through the Gibbs derivatives, and the implicit derivative of the solved equation for the
//! inverse functions. Seams are classified at run time, as `docs/uncertainty-scope.md` says.

use crate::dual::Dual;
use crate::error::Error;
use crate::float::Float;
use crate::region5::gamma_derivative;
use crate::select::{Region, region_at};
use crate::series::{Term, powi};
use crate::state::R;
use crate::uncertain::{
    Field, Measured, Propagated, Unavailable, UncertainError, Warning, WarningKind, check_inputs,
    finish, near_limit, std_dev_of,
};

/// The formula of one region.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reg {
    One,
    Two,
    Five,
    Meta,
}

/// The ten outputs of a state, each with its standard deviation or the reason it has none.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct UncertainState<T> {
    /// Pressure, `MPa`.
    pub p: Field<T>,
    /// Temperature, K.
    pub t: Field<T>,
    /// Density, kg/m³.
    pub rho: Field<T>,
    /// Specific volume, m³/kg.
    pub v: Field<T>,
    /// Internal energy, kJ/kg.
    pub u: Field<T>,
    /// Enthalpy, kJ/kg.
    pub h: Field<T>,
    /// Entropy, kJ/(kg K).
    pub s: Field<T>,
    /// Isobaric heat capacity, kJ/(kg K).
    pub cp: Field<T>,
    /// Isochoric heat capacity, kJ/(kg K).
    pub cv: Field<T>,
    /// Speed of sound, m/s.
    pub w: Field<T>,
}

/// One output of a `_propagate` function: the result with its gradient, or the reason it is
/// unavailable.
pub type PropField<T, const N: usize> = Result<Propagated<T, N>, Unavailable>;

fn falling_f(x: i32, k: i32) -> f64 {
    crate::region5::falling(x, k)
}

/// `d^a/dpi^a d^b/dtau^b` of the Gibbs function of region 1.
fn gamma1(a: i32, b: i32, pi: f64, tau: f64) -> f64 {
    let sign = if a % 2 == 0 { 1.0 } else { -1.0 };
    let mut sum = 0.0;
    for &(i, j, n) in &crate::region1::TABLE {
        sum += n
            * falling_f(i, a)
            * falling_f(j, b)
            * powi(7.1 - pi, i - a)
            * powi(tau - 1.222, j - b);
    }
    sign * sum
}

/// `d^a/dpi^a d^b/dtau^b` of the Gibbs function of region 2.
fn gamma2(a: i32, b: i32, pi: f64, tau: f64) -> f64 {
    gamma2_tables(
        &crate::region2::IDEAL,
        &crate::region2::RESIDUAL,
        a,
        b,
        pi,
        tau,
    )
}

fn gamma2_tables(ideal: &[Term], residual: &[Term], a: i32, b: i32, pi: f64, tau: f64) -> f64 {
    let mut sum = 0.0;
    if a == 0 {
        for &(_, j, n) in ideal {
            sum += n * falling_f(j, b) * powi(tau, j - b);
        }
        if b == 0 {
            sum += libm::log(pi);
        }
    } else if b == 0 {
        let sign = if a % 2 == 1 { 1.0 } else { -1.0 };
        sum += sign * falling_f(a - 1, a - 1) / powi(pi, a);
    }
    for &(i, j, n) in residual {
        sum += n * falling_f(i, a) * falling_f(j, b) * powi(pi, i - a) * powi(tau - 0.5, j - b);
    }
    sum
}

fn gamma(reg: Reg, a: i32, b: i32, pi: f64, tau: f64) -> f64 {
    match reg {
        Reg::One => gamma1(a, b, pi, tau),
        Reg::Two => gamma2(a, b, pi, tau),
        Reg::Meta => gamma2_tables(
            &crate::region2_metastable::IDEAL,
            &crate::region2_metastable::RESIDUAL,
            a,
            b,
            pi,
            tau,
        ),
        Reg::Five => gamma_derivative(a, b, pi, tau),
    }
}

/// `pi`, `tau` and the six Gibbs derivatives `(g, g_pi, g_pipi, g_tau, g_tautau, g_pitau)`.
fn gibbs6<const N: usize>(reg: Reg, p: Dual<N>, t: Dual<N>) -> (Dual<N>, Dual<N>, [Dual<N>; 6]) {
    let (pdiv, ctau) = match reg {
        Reg::One => (16.53, 1386.0),
        Reg::Two | Reg::Meta => (1.0, 540.0),
        Reg::Five => (1.0, 1000.0),
    };
    let pi = p / Dual::c(pdiv);
    let tau = Dual::c(ctau) / t;
    let g = |a: i32, b: i32| {
        Dual::chain2(
            gamma(reg, a, b, pi.v, tau.v),
            gamma(reg, a + 1, b, pi.v, tau.v),
            pi,
            gamma(reg, a, b + 1, pi.v, tau.v),
            tau,
        )
    };
    (
        pi,
        tau,
        [g(0, 0), g(1, 0), g(2, 0), g(0, 1), g(0, 2), g(1, 1)],
    )
}

/// The ten state fields `[p, t, rho, v, u, h, s, cp, cv, w]` with derivatives.
pub(crate) fn state_duals<const N: usize>(reg: Reg, p: Dual<N>, t: Dual<N>) -> [Dual<N>; 10] {
    let (pi, tau, [g, gp, gpp, gt, gtt, gpt]) = gibbs6(reg, p, t);
    let r = Dual::c(R);
    let rt = r * t;
    let v = rt * (pi * gp) / (p * Dual::c(1000.0));
    let tt = tau * tau;
    let a = gp - tau * gpt;
    let w = (Dual::c(1000.0) * rt * (gp * gp) / (a * a / (tt * gtt) - gpp)).sqrt();
    [
        p,
        t,
        Dual::c(1.0) / v,
        v,
        rt * (tau * gt - pi * gp),
        rt * (tau * gt),
        r * (tau * gt - g),
        -(r * (tt * gtt)),
        r * (a * a / gpp - tt * gtt),
        w,
    ]
}

/// `[alpha, kappa, mu]` with derivatives, in regions 1 and 2 (the formulas of the plain call).
fn coef_duals<const N: usize>(reg: Reg, p: Dual<N>, t: Dual<N>) -> [Dual<N>; 3] {
    let (pi, tau, [_, g1, g2, _, g4, g5]) = gibbs6(reg, p, t);
    let one = Dual::c(1.0);
    let alpha = (one - tau * g5 / g1) / t;
    let kappa = -(pi * g2 / g1) / p;
    let v = (Dual::c(R) * t) * (pi * g1) / (p * Dual::c(1000.0));
    let cp = -(Dual::c(R) * ((tau * tau) * g4));
    let mu = Dual::c(1000.0) * v * (t * alpha - one) / cp;
    [alpha, kappa, mu]
}

/// The other side of a seam: its gradients at the nominal point and the steps at the seam.
pub(crate) struct Other<const N: usize, const K: usize> {
    grad: [Dual<N>; K],
    step: [f64; K],
    reason: &'static str,
}

/// One output: the plain value with the gradient, the corner rule or the jump rule.
pub(crate) fn one_output<T: Float, const N: usize>(
    nom: Dual<N>,
    other: Option<(Dual<N>, f64, &'static str)>,
    plain: T,
    u: &[f64; N],
    corr: Option<&[[f64; N]; N]>,
    warning: Option<Warning>,
    strict: bool,
) -> PropField<T, N> {
    let mut gradient = nom.d;
    if let Some((o, s, reason)) = other {
        let (sa, sb) = (std_dev_of(&nom.d, u, corr), std_dev_of(&o.d, u, corr));
        let (big, g) = if sb > sa { (sb, o.d) } else { (sa, nom.d) };
        if s.is_nan() || s > 0.01 * big {
            return Err(Unavailable { reason });
        }
        gradient = g;
        if big > 0.0 {
            let k = (big + s) / big;
            for x in &mut gradient {
                *x *= k;
            }
        }
    }
    for (x, ui) in gradient.iter_mut().zip(u) {
        if !x.is_finite() {
            if strict || *ui > 0.0 {
                return Err(Unavailable {
                    reason: "the slope is not finite at this point",
                });
            }
            *x = 0.0;
        }
    }
    Ok(finish(plain, gradient, u, corr, warning))
}

pub(crate) fn outputs<T: Float, const N: usize, const K: usize>(
    nom: &[Dual<N>; K],
    other: Option<&Other<N, K>>,
    plain: &[T; K],
    u: &[f64; N],
    corr: Option<&[[f64; N]; N]>,
    warning: Option<Warning>,
    strict: bool,
) -> Result<[PropField<T, N>; K], UncertainError> {
    let mut out = [Err(Unavailable { reason: "" }); K];
    for (k, o) in out.iter_mut().enumerate() {
        let (Some(n), Some(pl)) = (nom.get(k), plain.get(k)) else {
            continue;
        };
        let oth = other.and_then(|x| Some((*x.grad.get(k)?, *x.step.get(k)?, x.reason)));
        *o = one_output(*n, oth, *pl, u, corr, warning, strict);
    }
    if out.iter().all(Result::is_err) {
        let reason = out
            .iter()
            .find_map(|x| x.as_ref().err())
            .map_or("no output", |e| e.reason);
        return Err(UncertainError::Unavailable(Unavailable { reason }));
    }
    Ok(out)
}

pub(crate) fn rd<T: Float>(x: f64) -> f64 {
    T::from_f64(x).to_f64()
}

pub(crate) fn state_array<T: Float>(s: &crate::state::State<T>) -> [T; 10] {
    [s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w]
}

pub(crate) fn to_state<T: Float, const N: usize>(a: [PropField<T, N>; 10]) -> UncertainState<T> {
    let [p, t, rho, v, u, h, s, cp, cv, w] = a.map(|x| x.map(|r| r.output));
    UncertainState {
        p,
        t,
        rho,
        v,
        u,
        h,
        s,
        cp,
        cv,
        w,
    }
}

pub(crate) fn reg_of(r: Region) -> Result<Reg, UncertainError> {
    match r {
        Region::One => Ok(Reg::One),
        Region::Two => Ok(Reg::Two),
        Region::Five => Ok(Reg::Five),
        _ => Err(UncertainError::Plain(Error::NoValue {
            reason: "region 3 has no pressure and temperature form",
        })),
    }
}

/// The seam near the nominal point of `state_pt` and `thermal_coefficients_pt`, if any:
/// the other formula and the point on the seam.
pub(crate) fn seam_pt(
    reg: Reg,
    p: f64,
    t: f64,
    u: &[f64; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Option<(Reg, f64, f64)> {
    if u.iter().all(|x| *x == 0.0) {
        return None;
    }
    if t <= 623.15 {
        let ps = crate::region4::pressure(t);
        let dps = crate::region4::pressure_slope(t);
        let sd = std_dev_of(&[1.0, -dps], u, corr);
        if sd > 0.0 && (p - ps).abs() <= 2.0 * sd {
            let other = if reg == Reg::One { Reg::Two } else { Reg::One };
            return Some((other, ps, t));
        }
    } else if p <= 50.0 && u[1] > 0.0 && (t - 1073.15).abs() <= 2.0 * u[1] {
        let other = if reg == Reg::Five {
            Reg::Two
        } else {
            Reg::Five
        };
        return Some((other, p, 1073.15));
    }
    None
}

pub(crate) fn seam_warning(t: f64) -> Warning {
    Warning {
        kind: WarningKind::NearLimit,
        input: if t <= 623.15 { "p" } else { "t" },
    }
}

fn state_pt_core<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    let u = [std_dev[0].to_f64(), std_dev[1].to_f64()];
    check_inputs(&u, &["p", "t"], corr)?;
    let plain = crate::select::state_pt(value[0], value[1])?;
    let (p, t) = (value[0].to_f64(), value[1].to_f64());
    let reg = reg_of(region_at(p, t))?;
    let hi = if t > 1073.15 { 50.0 } else { 100.0 };
    let mut warning = near_limit("p", p, u[0], 0.0, hi)
        .or_else(|| near_limit("t", t, u[1], rd::<T>(273.15), rd::<T>(2273.15)));
    let (pv, tv) = (Dual::<2>::var(p, 0), Dual::<2>::var(t, 1));
    let nom = state_duals(reg, pv, tv);
    let other = seam_pt(reg, p, t, &u, corr).map(|(oreg, sp, st)| {
        let (a, b) = (Dual::<2>::c(sp), Dual::<2>::c(st));
        let (na, ob) = (state_duals(reg, a, b), state_duals(oreg, a, b));
        let mut step = [0.0; 10];
        for ((s, x), y) in step.iter_mut().zip(na).zip(ob) {
            *s = (x.v - y.v).abs();
        }
        warning = warning.or(Some(seam_warning(t)));
        Other {
            grad: state_duals(oreg, pv, tv),
            step,
            reason: "jump at a region seam: this output changes by more than 1% of its std_dev",
        }
    });
    outputs(
        &nom,
        other.as_ref(),
        &state_array(&plain),
        &u,
        corr,
        warning,
        strict,
    )
}

/// The state at pressure `p` (`MPa`) and temperature `t` (K), with the uncertainty of both inputs.
///
/// Gives all ten fields of [`crate::select::state_pt`], each with its standard deviation. The
/// values have the same bits as the plain call. A nominal point within 2 standard deviations of
/// the saturation line (regions 1 and 2) or of 1073.15 K (regions 2 and 5) gives the `near_limit`
/// warning when the step of an output is at most 1% of its standard deviation (a corner), and
/// that output is unavailable when the step is larger (a jump).
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`crate::select::state_pt`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`] or
/// [`UncertainError::BadCorrelation`].
///
/// # See also
///
/// [`crate::select::state_pt`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::state_pt_u;
/// use ricemath_steam::uncertain::Measured;
/// let s = state_pt_u(Measured::new(10.0_f64, 0.01)?, Measured::new(500.0, 1.0)?)?;
/// assert!(s.h.is_ok_and(|x| x.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn state_pt_u<T: Float>(
    p: Measured<T>,
    t: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let r = state_pt_core(
        &[p.value(), t.value()],
        &[p.std_dev(), t.std_dev()],
        None,
        false,
    )?;
    Ok(to_state(r))
}

/// The state at `(p, t)` from arrays of values and standard deviations, with the gradient of each
/// field with respect to `[p, t]` (also for an exact input).
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`crate::select::state_pt`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::select::state_pt`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::state_pt_propagate;
/// let r = state_pt_propagate(&[10.0_f64, 500.0], &[0.0, 0.0], None)?;
/// assert!(r[5].as_ref().is_ok_and(|x| x.gradient[1] > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn state_pt_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    state_pt_core(value, std_dev, corr, true)
}

fn coef_core<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<[PropField<T, 2>; 3], UncertainError> {
    let u = [std_dev[0].to_f64(), std_dev[1].to_f64()];
    check_inputs(&u, &["p", "t"], corr)?;
    let plain = crate::select::thermal_coefficients_pt(value[0], value[1])?;
    let (p, t) = (value[0].to_f64(), value[1].to_f64());
    let reg = reg_of(region_at(p, t))?;
    let mut warning = near_limit("p", p, u[0], 0.0, 100.0)
        .or_else(|| near_limit("t", t, u[1], rd::<T>(273.15), rd::<T>(1073.15)));
    let (pv, tv) = (Dual::<2>::var(p, 0), Dual::<2>::var(t, 1));
    let nom = coef_duals(reg, pv, tv);
    let other = seam_pt(reg, p, t, &u, corr)
        .filter(|(o, _, _)| *o != Reg::Five)
        .map(|(oreg, sp, st)| {
            let (a, b) = (Dual::<2>::c(sp), Dual::<2>::c(st));
            let (na, ob) = (coef_duals(reg, a, b), coef_duals(oreg, a, b));
            let mut step = [0.0; 3];
            for ((s, x), y) in step.iter_mut().zip(na).zip(ob) {
                *s = (x.v - y.v).abs();
            }
            warning = warning.or(Some(seam_warning(t)));
            Other {
                grad: coef_duals(oreg, pv, tv),
                step,
                reason: "jump at the saturation line: this output changes by more than 1% of its std_dev",
            }
        });
    outputs(&nom, other.as_ref(), &plain, &u, corr, warning, strict)
}

/// Thermal coefficients `[alpha, kappa, mu]` in regions 1 and 2, with the uncertainty of `p`
/// (`MPa`) and `t` (K).
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`crate::select::thermal_coefficients_pt`]
/// when not. At the saturation line an output with a jump is unavailable.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`],
/// [`UncertainError::BadCorrelation`] or [`UncertainError::Unavailable`] when no output is left.
///
/// # See also
///
/// [`crate::select::thermal_coefficients_pt`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::thermal_coefficients_pt_u;
/// use ricemath_steam::uncertain::Measured;
/// let r = thermal_coefficients_pt_u(Measured::new(10.0_f64, 0.01)?, Measured::new(500.0, 1.0)?)?;
/// assert!(r[0].is_ok_and(|x| x.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn thermal_coefficients_pt_u<T: Float>(
    p: Measured<T>,
    t: Measured<T>,
) -> Result<[Field<T>; 3], UncertainError> {
    let r = coef_core(
        &[p.value(), t.value()],
        &[p.std_dev(), t.std_dev()],
        None,
        false,
    )?;
    Ok(r.map(|x| x.map(|y| y.output)))
}

/// Thermal coefficients from arrays of values and standard deviations, with the gradient with
/// respect to `[p, t]`.
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call [`crate::select::thermal_coefficients_pt`]
/// when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::select::thermal_coefficients_pt`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::thermal_coefficients_pt_propagate;
/// let r = thermal_coefficients_pt_propagate(&[10.0_f64, 500.0], &[0.0, 0.0], None)?;
/// assert!(r[0].as_ref().is_ok_and(|x| x.output.std_dev == 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn thermal_coefficients_pt_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<[PropField<T, 2>; 3], UncertainError> {
    coef_core(value, std_dev, corr, true)
}

fn sat_core<T: Float>(
    liquid: bool,
    value: &[T; 1],
    std_dev: &[T; 1],
    strict: bool,
) -> Result<[PropField<T, 1>; 10], UncertainError> {
    let u = [std_dev[0].to_f64()];
    check_inputs(&u, &["t"], None)?;
    let plain = if liquid {
        crate::select::saturated_liquid(value[0])?
    } else {
        crate::select::saturated_vapor(value[0])?
    };
    let t = value[0].to_f64();
    let warning = near_limit("t", t, u[0], rd::<T>(273.15), rd::<T>(623.15));
    let tv = Dual::<1>::var(t, 0);
    let pv = Dual {
        v: crate::region4::pressure(t),
        d: [crate::region4::pressure_slope(t)],
    };
    let reg = if liquid { Reg::One } else { Reg::Two };
    let nom = state_duals(reg, pv, tv);
    outputs(&nom, None, &state_array(&plain), &u, None, warning, strict)
}

/// The saturated liquid at temperature `t` (K), with the uncertainty of `t`.
///
/// # Usage
///
/// Use this when `t` has an uncertainty; call [`crate::select::saturated_liquid`] when not.
/// The pressure follows the saturation line, so its derivative is the saturation slope.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::select::saturated_liquid`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::saturated_liquid_u;
/// use ricemath_steam::uncertain::Measured;
/// let s = saturated_liquid_u(Measured::new(400.0_f64, 0.5)?)?;
/// assert!(s.p.is_ok_and(|x| x.std_dev == 0.0) || s.h.is_ok());
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturated_liquid_u<T: Float>(t: Measured<T>) -> Result<UncertainState<T>, UncertainError> {
    Ok(to_state(sat_core(
        true,
        &[t.value()],
        &[t.std_dev()],
        false,
    )?))
}

/// The saturated liquid from arrays, with the gradient with respect to `[t]`.
///
/// # Usage
///
/// Use this when `t` has an uncertainty; call [`crate::select::saturated_liquid`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::select::saturated_liquid`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::saturated_liquid_propagate;
/// let r = saturated_liquid_propagate(&[400.0_f64], &[0.0])?;
/// assert!(r[1].as_ref().is_ok_and(|x| x.gradient[0] == 1.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturated_liquid_propagate<T: Float>(
    value: &[T; 1],
    std_dev: &[T; 1],
) -> Result<[PropField<T, 1>; 10], UncertainError> {
    sat_core(true, value, std_dev, true)
}

/// The saturated vapor at temperature `t` (K), with the uncertainty of `t`.
///
/// # Usage
///
/// Use this when `t` has an uncertainty; call [`crate::select::saturated_vapor`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::select::saturated_vapor`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::saturated_vapor_u;
/// use ricemath_steam::uncertain::Measured;
/// let s = saturated_vapor_u(Measured::new(400.0_f64, 0.5)?)?;
/// assert!(s.h.is_ok_and(|x| x.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturated_vapor_u<T: Float>(t: Measured<T>) -> Result<UncertainState<T>, UncertainError> {
    Ok(to_state(sat_core(
        false,
        &[t.value()],
        &[t.std_dev()],
        false,
    )?))
}

/// The saturated vapor from arrays, with the gradient with respect to `[t]`.
///
/// # Usage
///
/// Use this when `t` has an uncertainty; call [`crate::select::saturated_vapor`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::select::saturated_vapor`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::select::saturated_vapor_propagate;
/// let r = saturated_vapor_propagate(&[400.0_f64], &[0.0])?;
/// assert!(r[1].as_ref().is_ok_and(|x| x.gradient[0] == 1.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn saturated_vapor_propagate<T: Float>(
    value: &[T; 1],
    std_dev: &[T; 1],
) -> Result<[PropField<T, 1>; 10], UncertainError> {
    sat_core(false, value, std_dev, true)
}

fn region5_inv_core<T: Float>(
    entropy: bool,
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    let name = if entropy { "s" } else { "h" };
    let u = [std_dev[0].to_f64(), std_dev[1].to_f64()];
    check_inputs(&u, &["p", name], corr)?;
    let plain = if entropy {
        crate::region5::region5_ps(value[0], value[1])?
    } else {
        crate::region5::region5_ph(value[0], value[1])?
    };
    let (p, x) = (value[0].to_f64(), value[1].to_f64());
    let t = if entropy {
        crate::region5::region5_ps(p, x)?.t
    } else {
        crate::region5::region5_ph(p, x)?.t
    };
    let idx = if entropy { 6 } else { 5 };
    let f = state_duals(Reg::Five, Dual::<2>::var(p, 0), Dual::<2>::var(t, 1));
    let g = f.get(idx).map_or([0.0, 1.0], |d| d.d);
    // Implicit derivative of X(p, t) = x: dt/dp = -X_p / X_t, dt/dx = 1 / X_t.
    let tn = Dual {
        v: t,
        d: [-g[0] / g[1], 1.0 / g[1]],
    };
    let nom = state_duals(Reg::Five, Dual::var(p, 0), tn);
    let prop = |tt: f64| -> Result<f64, Error> {
        let s = crate::region5::eval::<f64>(p, tt)?;
        Ok(if entropy { s.s } else { s.h })
    };
    let (lo, hi) = (prop(1073.15)?, prop(2273.15)?);
    let warning = near_limit("p", p, u[0], 0.0, 50.0).or_else(|| near_limit(name, x, u[1], lo, hi));
    outputs(&nom, None, &state_array(&plain), &u, corr, warning, strict)
}

/// The region 5 state from pressure and enthalpy, with the uncertainty of both inputs.
///
/// The derivative is the implicit derivative of the equation `h(p, t) = h` that the plain call
/// solves, not a derivative of its bisection.
///
/// # Usage
///
/// Use this when `p` or `h` has an uncertainty; call [`crate::region5::region5_ph`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`] or
/// [`UncertainError::BadCorrelation`].
///
/// # See also
///
/// [`crate::region5::region5_ph`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region5::{region5, region5_ph_u};
/// use ricemath_steam::uncertain::Measured;
/// let a = region5(0.5_f64, 1500.0).unwrap();
/// let b = region5_ph_u(Measured::new(0.5, 0.01)?, Measured::new(a.h, 1.0)?)?;
/// assert!(b.t.is_ok_and(|x| x.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region5_ph_u<T: Float>(
    p: Measured<T>,
    h: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let r = region5_inv_core(
        false,
        &[p.value(), h.value()],
        &[p.std_dev(), h.std_dev()],
        None,
        false,
    )?;
    Ok(to_state(r))
}

/// The region 5 state from pressure and enthalpy, from arrays, with the gradient with respect to
/// `[p, h]`.
///
/// # Usage
///
/// Use this when `p` or `h` has an uncertainty; call [`crate::region5::region5_ph`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::region5::region5_ph`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region5::{region5, region5_ph_propagate};
/// let a = region5(0.5_f64, 1500.0).unwrap();
/// let r = region5_ph_propagate(&[0.5, a.h], &[0.0, 0.0], None)?;
/// assert!(r[1].as_ref().is_ok_and(|x| x.gradient[1] > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region5_ph_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    region5_inv_core(false, value, std_dev, corr, true)
}

/// The region 5 state from pressure and entropy, with the uncertainty of both inputs.
///
/// The derivative is the implicit derivative of the equation `s(p, t) = s` that the plain call
/// solves, not a derivative of its bisection.
///
/// # Usage
///
/// Use this when `p` or `s` has an uncertainty; call [`crate::region5::region5_ps`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`] or
/// [`UncertainError::BadCorrelation`].
///
/// # See also
///
/// [`crate::region5::region5_ps`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region5::{region5, region5_ps_u};
/// use ricemath_steam::uncertain::Measured;
/// let a = region5(30.0_f64, 2000.0).unwrap();
/// let b = region5_ps_u(Measured::new(30.0, 0.1)?, Measured::new(a.s, 0.001)?)?;
/// assert!(b.t.is_ok_and(|x| x.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region5_ps_u<T: Float>(
    p: Measured<T>,
    s: Measured<T>,
) -> Result<UncertainState<T>, UncertainError> {
    let r = region5_inv_core(
        true,
        &[p.value(), s.value()],
        &[p.std_dev(), s.std_dev()],
        None,
        false,
    )?;
    Ok(to_state(r))
}

/// The region 5 state from pressure and entropy, from arrays, with the gradient with respect to
/// `[p, s]`.
///
/// # Usage
///
/// Use this when `p` or `s` has an uncertainty; call [`crate::region5::region5_ps`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::region5::region5_ps`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region5::{region5, region5_ps_propagate};
/// let a = region5(30.0_f64, 2000.0).unwrap();
/// let r = region5_ps_propagate(&[30.0, a.s], &[0.0, 0.0], None)?;
/// assert!(r[1].as_ref().is_ok_and(|x| x.gradient[1] > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn region5_ps_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<[PropField<T, 2>; 10], UncertainError> {
    region5_inv_core(true, value, std_dev, corr, true)
}

mod inverse;
pub use inverse::{state_ph_propagate, state_ph_u, state_ps_propagate, state_ps_u};
mod wet;
pub use wet::{
    quality_ph_propagate, quality_ph_u, quality_ps_propagate, quality_ps_u,
    wet_properties_px_propagate, wet_properties_px_u,
};
