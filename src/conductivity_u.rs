//! The `_u` and `_propagate` forms of the thermal conductivity functions. The plain functions do
//! not use this module.
//!
//! The values come from the plain functions (same bits). The derivatives are exact: forward mode
//! through the formulas of the state, of the viscosity (its gradient, chained) and of the
//! conductivity. The four density rows of the reference susceptibility (seams C1 to C4) and the
//! seams of the state selector (S3, S4) are handled at run time as `docs/uncertainty-scope.md`
//! says: the step of the output at the seam and the gradient of the other side are computed, and
//! the corner or jump rule applies. The clamps and cut-offs C5 to C8 are followed on the branch
//! of the nominal point (the value and the slope of that branch).

use crate::conductivity::{L0, L1};
use crate::conductivity_critical::{A, CLAMP, R_RELEASE, RANGE};
use crate::dual::Dual;
use crate::float::Float;
use crate::select::{Region, region_at};
use crate::steam_u::{Reg, one_output, rd, reg_of, seam_pt, seam_warning, state_duals};
use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, Warning, WarningKind, check_inputs,
    near_limit, std_dev_of,
};

type D2 = Dual<2>;

fn stds<T: Float>(s: &[T; 2]) -> [f64; 2] {
    [s[0].to_f64(), s[1].to_f64()]
}

fn horner(coeffs: &[f64], x: D2) -> D2 {
    coeffs
        .iter()
        .rev()
        .fold(D2::c(0.0), |acc, &c| acc * x + D2::c(c))
}

fn exp_d(x: D2) -> D2 {
    let e = libm::exp(x.v);
    D2::chain2(e, e, x, 0.0, x)
}

fn atan_d(x: D2) -> D2 {
    D2::chain2(libm::atan(x.v), 1.0 / (1.0 + x.v * x.v), x, 0.0, x)
}

/// `x^e` for a constant exponent; the slope is not finite at `x = 0` (the caller checks it).
fn pow_d(x: D2, e: f64) -> D2 {
    let k = e * libm::pow(x.v, e - 1.0);
    D2::chain2(libm::pow(x.v, e), k, x, 0.0, x)
}

/// The background conductivity with derivatives.
fn background_d(rho: D2, t: D2) -> D2 {
    let tb = t / D2::c(647.096);
    let rinv = D2::c(647.096) / t;
    let dt = (D2::c(647.096) - t) / t;
    let d = rho / D2::c(322.0);
    let dm = d - D2::c(1.0);
    let den = horner(&L0, rinv);
    let zero = tb.sqrt() / den;
    let s = L1
        .iter()
        .rev()
        .fold(D2::c(0.0), |acc, row| acc * dt + horner(row, dm));
    D2::c(1e-3) * zero * exp_d(d * s)
}

fn clamp_d(v: D2) -> D2 {
    if v.v.is_nan() || !(0.0..=CLAMP).contains(&v.v) {
        D2::c(CLAMP)
    } else {
        v
    }
}

/// `1 / zeta_ref(d)`: `row` forces the polynomial, `at` evaluates it at a fixed density.
fn zeta_ref_d(d: D2, row: Option<usize>, at: Option<f64>) -> D2 {
    let j = row.unwrap_or_else(|| RANGE.iter().take_while(|&&b| d.v > b).count());
    let x = at.map_or(d, D2::c);
    let sum = horner(A.get(j).unwrap_or(&A[4]), x);
    D2::c(1.0) / sum
}

/// The critical enhancement `lambda2` with derivatives; `mu` is the viscosity in micro Pa s.
fn lambda2_d(st: &[D2; 10], mu: D2, row: Option<usize>, at: Option<f64>) -> D2 {
    let (t, rho, cp, cv, w) = (st[1], st[2], st[7], st[8], st[9]);
    if rho.v <= 0.0 {
        return D2::c(0.0);
    }
    let d = rho / D2::c(322.0);
    let tb = t / D2::c(647.096);
    let zeta = clamp_d(D2::c(1e6) * cp / (cv * w * w));
    let cpc = clamp_d(cp);
    let ps = D2::c(22.064 / 322.0);
    let inner = d * (ps * zeta - zeta_ref_d(d, row, at) * D2::c(1.5) / tb);
    let dchi = if inner.v > 0.0 { inner } else { D2::c(0.0) };
    if dchi.v == 0.0 {
        return D2::c(0.0);
    }
    let xi = D2::c(0.13) * pow_d(dchi / D2::c(0.06), 0.630 / 1.239);
    let y = xi / D2::c(0.40);
    if y.v < 1.2e-7 {
        return D2::c(0.0);
    }
    let kappa = cp / cv;
    let one = D2::c(1.0);
    let ker = (one - one / kappa) * atan_d(y) + y / kappa;
    let cut = one - exp_d(-(one / (one / y + y * y / (D2::c(3.0) * d * d))));
    let z = D2::c(2.0 / core::f64::consts::PI) / y * (ker - cut);
    D2::c(1e-3 * 177.8514) * d * (cpc / D2::c(R_RELEASE)) * tb / mu * z
}

/// The viscosity in micro Pa s with derivatives.
fn mu_d(st: &[D2; 10]) -> Result<D2, UncertainError> {
    let (rho, t) = (st[2], st[1]);
    let r = crate::viscosity::viscosity_propagate::<f64>(&[rho.v, t.v], &[0.0; 2], None)?;
    let (g0, g1) = (r.gradient[0], r.gradient[1]);
    Ok(D2::chain2(r.output.value * 1e6, g0 * 1e6, rho, g1 * 1e6, t))
}

/// The total conductivity: background plus enhancement.
fn total_d(st: &[D2; 10], mu: D2, row: Option<usize>, at: Option<f64>) -> D2 {
    background_d(st[2], st[1]) + lambda2_d(st, mu, row, at)
}

/// What the other side of a region seam gives: its gradient, the step and the reason.
type Side = Option<(D2, f64, &'static str)>;

/// The density-row seams near the nominal point: the other gradient with the step.
fn density_seam(
    st: &[D2; 10],
    mu: D2,
    u: &[f64; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> (Side, Option<usize>) {
    let rho = st[2];
    let sd = std_dev_of(&rho.d, u, corr) / 322.0;
    let d = rho.v / 322.0;
    if sd.is_nan() || sd <= 0.0 {
        return (None, None);
    }
    let near: [bool; 4] = RANGE.map(|b| (d - b).abs() <= 2.0 * sd);
    let at = |k: usize| near.get(k).copied().unwrap_or(false);
    let (Some(lo), Some(hi)) = (
        (0..4).find(|&k| at(k)),
        (0..4).rev().find(|&k| at(k)),
    ) else {
        return (None, None);
    };
    let mut step = 0.0;
    for (k, &bound) in RANGE.iter().enumerate().filter(|(k, _)| at(*k)) {
        let a = total_d(st, mu, Some(k), Some(bound)).v;
        let b = total_d(st, mu, Some(k + 1), Some(bound)).v;
        step += (a - b).abs();
    }
    let nominal = RANGE.iter().take_while(|&&b| d > b).count();
    let mut best: Option<(D2, f64)> = None;
    for row in lo..=hi + 1 {
        if row == nominal {
            continue;
        }
        let g = total_d(st, mu, Some(row), None);
        let s = std_dev_of(&g.d, u, corr);
        if best.is_none_or(|(_, bs)| s > bs) {
            best = Some((g, s));
        }
    }
    let input = usize::from((rho.d[0] * u[0]).abs() < (rho.d[1] * u[1]).abs());
    (
        best.map(|(g, _)| {
            (
                g,
                step,
                "jump at a density row of the reference susceptibility",
            )
        }),
        Some(input),
    )
}

/// The inputs of one call: standard deviations, correlation, names, and the strict flag.
struct Call<'a> {
    u: [f64; 2],
    corr: Option<&'a [[f64; 2]; 2]>,
    names: [&'static str; 2],
    strict: bool,
}

fn finish_cond<T: Float>(
    st: &[D2; 10],
    plain: T,
    cx: &Call<'_>,
    base: Option<Warning>,
    region_side: Side,
    enhance: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (u, corr, names, strict) = (&cx.u, cx.corr, cx.names, cx.strict);
    let mu = if enhance { mu_d(st)? } else { D2::c(1.0) };
    let nom = if enhance {
        total_d(st, mu, None, None)
    } else {
        background_d(st[2], st[1])
    };
    let mut warning = base;
    let mut other = region_side;
    if other.is_none() && enhance {
        let (side, input) = density_seam(st, mu, u, corr);
        if let (Some(_), Some(i)) = (&side, input) {
            warning = warning.or(Some(Warning {
                kind: WarningKind::NearLimit,
                input: if i == 0 { names[0] } else { names[1] },
            }));
        }
        other = side;
    }
    one_output(nom, other, plain, u, corr, warning, strict).map_err(UncertainError::Unavailable)
}

fn background_core<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["rho", "t"], corr)?;
    let plain = crate::conductivity::thermal_conductivity_background(value[0], value[1])?;
    let (rho, t) = (value[0].to_f64(), value[1].to_f64());
    let w = near_limit("rho", rho, u[0], 0.0, f64::INFINITY)
        .or_else(|| near_limit("t", t, u[1], rd::<T>(273.15), rd::<T>(1173.15)));
    let (rv, tv) = (D2::var(rho, 0), D2::var(t, 1));
    let mut st = [D2::c(0.0); 10];
    st[1] = tv;
    st[2] = rv;
    finish_cond(
        &st,
        plain,
        &Call {
            u,
            corr,
            names: ["rho", "t"],
            strict,
        },
        w,
        None,
        false,
    )
}

fn rho_t_core<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["rho", "t"], corr)?;
    let plain = crate::conductivity_critical::thermal_conductivity_rho_t(value[0], value[1])?;
    let (rho, t) = (value[0].to_f64(), value[1].to_f64());
    let w = near_limit("rho", rho, u[0], 0.0, f64::INFINITY)
        .or_else(|| near_limit("t", t, u[1], rd::<T>(623.15), rd::<T>(863.15)));
    let st = crate::region3_5_u::region3_duals(D2::var(rho, 0), D2::var(t, 1));
    finish_cond(
        &st,
        plain,
        &Call {
            u,
            corr,
            names: ["rho", "t"],
            strict,
        },
        w,
        None,
        true,
    )
}

/// The conductivity of the formula of region `reg` at the pressure and temperature given.
fn cond_at(reg: Reg, p: D2, t: D2) -> Result<D2, UncertainError> {
    let st = state_duals(reg, p, t);
    if reg == Reg::Five {
        Ok(background_d(st[2], st[1]))
    } else {
        Ok(total_d(&st, mu_d(&st)?, None, None))
    }
}

fn pt_core<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let u = stds(std_dev);
    check_inputs(&u, &["p", "t"], corr)?;
    let plain = crate::conductivity_critical::thermal_conductivity(value[0], value[1])?;
    let (p, t) = (value[0].to_f64(), value[1].to_f64());
    let hi = if t > 1073.15 { 50.0 } else { 100.0 };
    let mut w = near_limit("p", p, u[0], 0.0, hi)
        .or_else(|| near_limit("t", t, u[1], rd::<T>(273.15), rd::<T>(1173.15)));
    let region = region_at(p, t);
    let (pv, tv) = (D2::var(p, 0), D2::var(t, 1));
    if region == Region::Three {
        let mut st = region3_pt_duals(p, t)?;
        st[0] = pv;
        if let Some(lw) = near_limit("p", p, u[0], crate::b23::pressure(t), 100.0) {
            w = w.or(Some(lw));
        }
        return finish_cond(
            &st,
            plain,
            &Call {
                u,
                corr,
                names: ["p", "t"],
                strict,
            },
            w,
            None,
            true,
        );
    }
    let reg = reg_of(region)?;
    let st = state_duals(reg, pv, tv);
    let side = seam_pt(reg, p, t, &u, corr).map(|(oreg, sp, st_)| {
        w = w.or(Some(seam_warning(t)));
        let (a, b) = (D2::c(sp), D2::c(st_));
        let step = match (cond_at(reg, a, b), cond_at(oreg, a, b)) {
            (Ok(x), Ok(y)) => (x.v - y.v).abs(),
            _ => f64::NAN,
        };
        let grad = cond_at(oreg, pv, tv).unwrap_or_else(|_| D2::c(f64::NAN));
        (
            grad,
            step,
            "jump at a region seam: the conductivity changes by more than 1% of its std_dev",
        )
    });
    let cx = Call {
        u,
        corr,
        names: ["p", "t"],
        strict,
    };
    finish_cond(&st, plain, &cx, w, side, reg != Reg::Five)
}

/// The region 3 state at `(p, t)` with the implicit derivative of the density.
fn region3_pt_duals(p: f64, t: f64) -> Result<[D2; 10], UncertainError> {
    let rho = crate::region3::region3_pt::<f64>(p, t)?.rho;
    let pd = crate::region3_5_u::region3_duals(D2::var(rho, 0), D2::var(t, 1))[0];
    let rho_d = D2 {
        v: rho,
        d: [1.0 / pd.d[0], -pd.d[1] / pd.d[0]],
    };
    Ok(crate::region3_5_u::region3_duals(rho_d, D2::var(t, 1)))
}

fn unc<T: Float>(r: Propagated<T, 2>) -> Uncertain<T> {
    r.output
}

/// Background thermal conductivity with the uncertainty of the density `rho` (kg/m³) and the
/// temperature `t` (K), in W/(m K).
///
/// The value has the same bits as the plain call. A nominal point within 2 standard deviations of
/// `rho >= 0` or `273.15 <= t <= 1173.15` gives the `near_limit` warning. The formula has no
/// interior seam.
///
/// # Usage
///
/// Use this when `rho` or `t` has an uncertainty; call
/// [`crate::conductivity::thermal_conductivity_background`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`].
///
/// # See also
///
/// [`crate::conductivity::thermal_conductivity_background`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::conductivity::thermal_conductivity_background_u;
/// use ricemath_steam::uncertain::Measured;
/// let k = thermal_conductivity_background_u(Measured::new(998.0_f64, 1.0)?, Measured::new(300.0, 0.5)?)?;
/// assert!(k.std_dev > 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn thermal_conductivity_background_u<T: Float>(
    rho: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    background_core(
        &[rho.value(), t.value()],
        &[rho.std_dev(), t.std_dev()],
        None,
        false,
    )
    .map(unc)
}

/// Background thermal conductivity from arrays of values and standard deviations of `[rho, t]`, with
/// the gradient with respect to `[rho, t]` (also for an exact input).
///
/// # Usage
///
/// Use this when `rho` or `t` has an uncertainty; call
/// [`crate::conductivity::thermal_conductivity_background`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`crate::conductivity::thermal_conductivity_background`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::conductivity::thermal_conductivity_background_propagate;
/// let r = thermal_conductivity_background_propagate(&[998.0_f64, 300.0], &[0.0, 0.0], None)?;
/// assert!(r.gradient[1] != 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn thermal_conductivity_background_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    background_core(value, std_dev, corr, true)
}

/// Thermal conductivity in region 3 from the density `rho` (kg/m³) and the temperature `t` (K), with
/// their uncertainty, in W/(m K).
///
/// The value has the same bits as the plain call. A nominal point within 2 standard deviations of a
/// density row of the reference susceptibility gives the `near_limit` warning when the step is at
/// most 1% of the standard deviation (a corner), and the result is unavailable when it is larger.
///
/// # Usage
///
/// Use this when `rho` or `t` has an uncertainty; call
/// [`crate::conductivity_critical::thermal_conductivity_rho_t`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`],
/// [`UncertainError::Unavailable`] for a jump or a slope that is not finite.
///
/// # See also
///
/// [`crate::conductivity_critical::thermal_conductivity_rho_t`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::conductivity_critical::thermal_conductivity_rho_t_u;
/// use ricemath_steam::uncertain::Measured;
/// let k = thermal_conductivity_rho_t_u(Measured::new(500.0_f64, 1.0)?, Measured::new(650.0, 0.5)?)?;
/// assert!(k.std_dev > 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn thermal_conductivity_rho_t_u<T: Float>(
    rho: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    rho_t_core(
        &[rho.value(), t.value()],
        &[rho.std_dev(), t.std_dev()],
        None,
        false,
    )
    .map(unc)
}

/// Thermal conductivity in region 3 from arrays of values and standard deviations of `[rho, t]`, with
/// the gradient with respect to `[rho, t]` (also for an exact input).
///
/// # Usage
///
/// Use this when `rho` or `t` has an uncertainty; call
/// [`crate::conductivity_critical::thermal_conductivity_rho_t`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Unavailable`]
/// or the plain error.
///
/// # See also
///
/// [`crate::conductivity_critical::thermal_conductivity_rho_t`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::conductivity_critical::thermal_conductivity_rho_t_propagate;
/// let r = thermal_conductivity_rho_t_propagate(&[500.0_f64, 650.0], &[0.0, 0.0], None)?;
/// assert!(r.gradient[0] != 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn thermal_conductivity_rho_t_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    rho_t_core(value, std_dev, corr, true)
}

/// Thermal conductivity at the pressure `p` (`MPa`) and temperature `t` (K), with their
/// uncertainty, in W/(m K).
///
/// The value has the same bits as the plain call. Near the saturation line (regions 1 and 2), near
/// 1073.15 K (regions 2 and 5) or at a density row of the reference susceptibility the corner rule
/// gives the `near_limit` warning, and the jump rule makes the result unavailable.
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call
/// [`crate::conductivity_critical::thermal_conductivity`] when not.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the plain errors, [`UncertainError::BadStdDev`],
/// [`UncertainError::Unavailable`] for a jump or a slope that is not finite.
///
/// # See also
///
/// [`crate::conductivity_critical::thermal_conductivity`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::conductivity_critical::thermal_conductivity_u;
/// use ricemath_steam::uncertain::Measured;
/// let k = thermal_conductivity_u(Measured::new(10.0_f64, 0.01)?, Measured::new(500.0, 1.0)?)?;
/// assert!(k.std_dev > 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn thermal_conductivity_u<T: Float>(
    p: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    pt_core(
        &[p.value(), t.value()],
        &[p.std_dev(), t.std_dev()],
        None,
        false,
    )
    .map(unc)
}

/// Thermal conductivity from arrays of values and standard deviations of `[p, t]`, with the gradient
/// with respect to `[p, t]` (also for an exact input).
///
/// # Usage
///
/// Use this when `p` or `t` has an uncertainty; call
/// [`crate::conductivity_critical::thermal_conductivity`] when not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Unavailable`]
/// or the plain error.
///
/// # See also
///
/// [`crate::conductivity_critical::thermal_conductivity`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_steam::conductivity_critical::thermal_conductivity_propagate;
/// let r = thermal_conductivity_propagate(&[10.0_f64, 500.0], &[0.0, 0.0], None)?;
/// assert!(r.gradient[1] != 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn thermal_conductivity_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    pt_core(value, std_dev, corr, true)
}
