//! States from pairs other than `(p, t)`, `(p, h)` and `(p, s)`.
//!
//! Units of IF97: pressure in `MPa`, temperature in K, specific volume in m^3/kg, density in
//! kg/m^3, enthalpy in kJ/kg, entropy in kJ/(kg K). Each function returns a [`State`]. The
//! single-phase result is consistent with [`state_pt`]: the solver
//! finds the missing variable of `(p, t)` by a scan for sign changes and a Brent step on the
//! forward equations, with the relative tolerance `1e-10` and at most 100 steps.
//!
//! A two-phase state has `p`, `t`, `v`, `rho`, `u`, `h` and `s` of the mixture. Its `cp`, `cv`
//! and `w` are NaN: they are not defined for a mixture. The ends `x = 0` and `x = 1` are the
//! full saturated states. Region 3 (the dense fluid between 623.15 K and the line B23) is not
//! covered, as in `state_pt`: a pair that needs it gives an error.

use crate::error::{Error, check, value};
use crate::float::Float;
use crate::select::{state_ps, state_pt, wet_phases};
use crate::state::State;

const T_MIN: f64 = 273.15;
const T_SAT_MAX: f64 = 623.15;
const P_MAX: f64 = 100.0;
const P_MIN: f64 = 1.0e-6;
const SCAN_TOL: f64 = 1.0e-10;
/// A residual this small at the first or last grid point is a root on the edge.
const EDGE_TOL: f64 = 1.0e-12;
const MAX_STEPS: usize = 100;

/// The scan found no root, or more than one.
fn out(name: &'static str, reason: &'static str) -> Error {
    Error::OutOfRange { name, reason }
}

fn finite<T: Float>(name: &'static str, y: T) -> Result<f64, Error> {
    let y = y.to_f64();
    if y.is_finite() {
        Ok(y)
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

/// Brent's method on `[a, b]` with `f(a)` and `f(b)` of different sign (or zero).
fn brent<F: FnMut(f64) -> Result<f64, Error>>(
    f: &mut F,
    mut a: f64,
    mut b: f64,
    mut fa: f64,
    mut fb: f64,
) -> Result<f64, Error> {
    if fa == 0.0 {
        return Ok(a);
    }
    if fb == 0.0 {
        return Ok(b);
    }
    let (mut c, mut fc) = (a, fa);
    let (mut d, mut e) = (b - a, b - a);
    for _ in 0..MAX_STEPS {
        if (fb > 0.0) == (fc > 0.0) {
            c = a;
            fc = fa;
            d = b - a;
            e = d;
        }
        if fc.abs() < fb.abs() {
            a = b;
            b = c;
            c = a;
            fa = fb;
            fb = fc;
            fc = fa;
        }
        let tol = 2.0 * f64::EPSILON * b.abs() + 0.5 * SCAN_TOL * b.abs();
        let m = 0.5 * (c - b);
        if m.abs() <= tol || fb == 0.0 {
            return Ok(b);
        }
        if e.abs() < tol || fa.abs() <= fb.abs() {
            d = m;
            e = m;
        } else {
            let s = fb / fa;
            let (mut p, mut q) = if a.to_bits() == c.to_bits() {
                (2.0 * m * s, 1.0 - s)
            } else {
                let q = fa / fc;
                let r = fb / fc;
                (
                    s * (2.0 * m * q * (q - r) - (b - a) * (r - 1.0)),
                    (q - 1.0) * (r - 1.0) * (s - 1.0),
                )
            };
            if p > 0.0 {
                q = -q;
            } else {
                p = -p;
            }
            if 2.0 * p < (3.0 * m * q - (tol * q).abs()).min((e * q).abs()) {
                e = d;
                d = p / q;
            } else {
                d = m;
                e = m;
            }
        }
        a = b;
        fa = fb;
        b += if d.abs() > tol {
            d
        } else if m > 0.0 {
            tol
        } else {
            -tol
        };
        fb = f(b)?;
    }
    Err(out("solver", "no convergence in 100 steps"))
}

fn push(roots: &mut [f64; 3], count: &mut usize, r: f64) {
    if let Some(slot) = roots.get_mut(*count) {
        *slot = r;
    }
    *count += 1;
}

/// Up to two roots of `f` on the grid `x(i)`, `i = 0..n`. Cells where `f` gives an error are
/// skipped. Returns the roots and their number (4 means "four or more").
fn scan<G, F>(x: G, n: u32, f: &mut F) -> Result<([f64; 3], usize), Error>
where
    G: Fn(u32) -> f64,
    F: FnMut(f64) -> Result<f64, Error>,
{
    let mut roots = [0.0; 3];
    let mut count = 0;
    let mut prev: Option<(f64, f64)> = None;
    let mut before: Option<(f64, f64)> = None;
    for i in 0..=n {
        let xi = x(i);
        let Ok(fi) = f(xi) else {
            prev = None;
            before = None;
            continue;
        };
        if let (Some((xb, fb)), Some((_, fp))) = (before, prev) {
            let same = (fb < 0.0) == (fp < 0.0) && (fp < 0.0) == (fi < 0.0);
            if same && fp.abs() < fb.abs() && fp.abs() < fi.abs() && fp.abs() < 1.0e-3 {
                // A flat extremum of the residual that may cross zero between grid points:
                // golden-section search for its point, then a root on each side.
                let sign = if fp < 0.0 { -1.0 } else { 1.0 };
                let (mut lo, mut hi) = (xb, xi);
                let g = 0.381_966_011_250_105;
                for _ in 0..60 {
                    let (a, b) = (lo + g * (hi - lo), hi - g * (hi - lo));
                    if sign * f(a)? < sign * f(b)? {
                        hi = b;
                    } else {
                        lo = a;
                    }
                }
                let xm = lo.midpoint(hi);
                let fm = f(xm)?;
                if (fm < 0.0) != (fp < 0.0) {
                    for (a, fa, b, fbv) in [(xb, fb, xm, fm), (xm, fm, xi, fi)] {
                        let r = brent(f, a, b, fa, fbv)?;
                        push(&mut roots, &mut count, r);
                    }
                }
            }
        }
        let edge = (i == 0 || i == n) && fi.abs() <= EDGE_TOL;
        if edge && prev.is_none_or(|(_, fp)| (fp < 0.0) == (fi < 0.0)) {
            push(&mut roots, &mut count, xi);
        } else if let Some((xp, fp)) = prev {
            if (fp < 0.0) != (fi < 0.0) {
                let r = brent(f, xp, xi, fp, fi)?;
                push(&mut roots, &mut count, r);
            }
        }
        before = prev;
        prev = Some((xi, fi));
    }
    Ok((roots, count.min(4)))
}

fn one_root(name: &'static str, found: ([f64; 3], usize)) -> Result<f64, Error> {
    match found.1 {
        0 => Err(out(
            name,
            "no state with this value in the supported regions",
        )),
        1 => Ok(found.0[0]),
        _ => Err(out(name, "ambiguous: two or more states have this value")),
    }
}

/// The highest pressure at temperature `t`: 50 `MPa` above 1073.15 K.
fn p_top(t: f64) -> f64 {
    if t > 1073.15 { 50.0 } else { P_MAX }
}

fn geometric(lo: f64, hi: f64, n: u32) -> impl Fn(u32) -> f64 {
    let ratio = hi / lo;
    move |i| {
        if i >= n {
            hi
        } else {
            lo * libm::pow(ratio, f64::from(i) / f64::from(n))
        }
    }
}

/// The temperature grid: 0.5 K steps to 1073.15 K, then 5 K steps to 2273.15 K.
fn t_grid(i: u32) -> f64 {
    if i <= 1600 {
        T_MIN + 0.5 * f64::from(i)
    } else {
        1073.15 + 5.0 * f64::from(i - 1600)
    }
}
const T_GRID_N: u32 = 1600 + 240;

fn pt(p: f64, t: f64) -> Result<State<f64>, Error> {
    state_pt(p, t)
}

fn round<T: Float>(s: State<f64>) -> Result<State<T>, Error> {
    Ok(State {
        p: value(s.p)?,
        t: value(s.t)?,
        rho: value(s.rho)?,
        v: value(s.v)?,
        u: value(s.u)?,
        h: value(s.h)?,
        s: value(s.s)?,
        cp: T::from_f64(s.cp),
        cv: T::from_f64(s.cv),
        w: T::from_f64(s.w),
    })
}

/// The mixture of the saturated liquid and vapor with quality `x`.
fn mix(liquid: State<f64>, vapor: State<f64>, x: f64) -> State<f64> {
    if x <= 0.0 {
        return liquid;
    }
    if x >= 1.0 {
        return vapor;
    }
    let m = |a: f64, b: f64| a + x * (b - a);
    let v = m(liquid.v, vapor.v);
    State {
        p: liquid.p,
        t: liquid.t,
        rho: 1.0 / v,
        v,
        u: m(liquid.u, vapor.u),
        h: m(liquid.h, vapor.h),
        s: m(liquid.s, vapor.s),
        cp: f64::NAN,
        cv: f64::NAN,
        w: f64::NAN,
    }
}

/// The quality of `y` between the end values, with a 1e-12 relative slack at each end.
fn quality(y: f64, lo: f64, hi: f64, floor: f64) -> Option<f64> {
    let slack = |e: f64| 1.0e-12 * e.abs().max(floor);
    if y >= lo - slack(lo) && y <= hi + slack(hi) {
        Some(((y - lo) / (hi - lo)).clamp(0.0, 1.0))
    } else {
        None
    }
}

/// State from pressure (`MPa`) and vapor quality `x` on the saturation line.
///
/// Range: saturation pressure at 273.15 K to saturation pressure at 623.15 K, `0 <= x <= 1`.
///
/// # Usage
///
/// Use it when a pressure and a quality on the saturation line are known. Units: `MPa`, K, m^3/kg, kJ/kg, kJ/(kg K).
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite argument, `p` first; [`Error::OutOfRange`] for `p`
/// outside the range or `x` outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// let s = ricemath_steam::state_pairs::state_px(1.0_f64, 0.5).unwrap();
/// assert!((s.t - 453.03).abs() < 0.01);
/// ```
///
/// # See also
///
/// [`state_tx`], [`crate::select::wet_properties_px`].
pub fn state_px<T: Float>(p: T, x: T) -> Result<State<T>, Error> {
    let p = check(
        "p",
        p,
        crate::region4::pressure(T_MIN),
        crate::region4::pressure(T_SAT_MAX),
        false,
        "saturation pressure at 273.15 K <= p <= saturation pressure at 623.15 K",
    )?;
    let x = finite("x", x)?;
    if !(0.0..=1.0).contains(&x) {
        return Err(out("x", "0 <= x <= 1"));
    }
    let (l, v) = wet_phases(p)?;
    round(mix(l, v, x))
}

/// State from temperature (K) and vapor quality `x` on the saturation line.
///
/// Range: `273.15 <= t <= 623.15`, `0 <= x <= 1`.
///
/// # Usage
///
/// Use it when a temperature and a quality on the saturation line are known. Units: `MPa`, K, m^3/kg, kJ/kg, kJ/(kg K).
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite argument, `t` first; [`Error::OutOfRange`] for `t`
/// or `x` outside the range.
///
/// # Examples
///
/// ```
/// let s = ricemath_steam::state_pairs::state_tx(373.15_f64, 1.0).unwrap();
/// assert!((s.p - 0.101_418).abs() < 1e-5);
/// ```
///
/// # See also
///
/// [`state_px`], [`crate::select::saturated_liquid`].
pub fn state_tx<T: Float>(t: T, x: T) -> Result<State<T>, Error> {
    let t = check("t", t, T_MIN, T_SAT_MAX, false, "273.15 K <= t <= 623.15 K")?;
    let x = finite("x", x)?;
    if !(0.0..=1.0).contains(&x) {
        return Err(out("x", "0 <= x <= 1"));
    }
    let p = crate::region4::pressure(t);
    let l = crate::region1::eval::<f64>(p, t)?;
    let v = crate::region2::eval::<f64>(p, t)?;
    round(mix(l, v, x))
}

/// The saturated liquid and vapor.
type Pair = (State<f64>, State<f64>);

/// Saturated states at `t`, or `None` above 623.15 K.
fn sat_t(t: f64) -> Result<Option<Pair>, Error> {
    if t > T_SAT_MAX {
        return Ok(None);
    }
    let p = crate::region4::pressure(t);
    Ok(Some((
        crate::region1::eval::<f64>(p, t)?,
        crate::region2::eval::<f64>(p, t)?,
    )))
}

/// The pressures (`MPa`) of the single-phase states with entropy `s` at temperature `t`.
/// The second is `None` when there is one state; two states occur for liquid below 277.2 K.
///
/// # Usage
///
/// Use it to see both pressures when `state_ts` says "ambiguous". Units: `MPa`, K, m^3/kg, kJ/kg, kJ/(kg K).
///
/// # Errors
///
/// As [`state_ts`], except that two roots are the result and not an error.
///
/// # Examples
///
/// ```
/// let st = ricemath_steam::region1(2.0_f64, 275.0).unwrap();
/// let (a, b) = ricemath_steam::state_pairs::pressures_ts(275.0_f64, st.s).unwrap();
/// assert!((a - 2.0).abs() < 1e-6 && b.is_some_and(|b| b > a));
/// ```
///
/// # See also
///
/// [`state_ts`].
pub fn pressures_ts<T: Float>(t: T, s: T) -> Result<(T, Option<T>), Error> {
    let t = check("t", t, T_MIN, 2273.15, false, "273.15 K <= t <= 2273.15 K")?;
    let s = finite("s", s)?;
    let mut f = |p: f64| pt(p, t).map(|st| (st.s - s) / s.abs().max(0.461_526));
    let (found, n) = scan(geometric(P_MIN, p_top(t), 600), 600, &mut f)?;
    // The jump of the entropy at the saturation pressure is not a root.
    let ps = crate::region4::pressure(t);
    let mut roots = [0.0; 3];
    let mut n_ok = 0;
    for r in found.iter().take(n.min(3)) {
        if t > T_SAT_MAX || (r - ps).abs() > 1.0e-8 * ps {
            push(&mut roots, &mut n_ok, *r);
        }
    }
    let n = if n > 3 { 3 } else { n_ok };
    match n {
        0 => Err(out(
            "s",
            "no state with this entropy in the supported regions",
        )),
        1 => Ok((T::from_f64(roots[0]), None)),
        2 => Ok((T::from_f64(roots[0]), Some(T::from_f64(roots[1])))),
        _ => Err(out(
            "s",
            "ambiguous: three or more states have this entropy",
        )),
    }
}

/// State from temperature (K) and entropy (kJ/(kg K)).
///
/// Wet state when `t <= 623.15` and `s` is between the saturated entropies at `t`. Else the
/// pressure is found from `s(p, t) = s`. Two roots (liquid below 277.2 K) give
/// [`Error::OutOfRange`] with the reason "ambiguous"; [`pressures_ts`] gives both pressures.
///
/// # Usage
///
/// Use it when a temperature and an entropy are known, for example in a cycle with a temperature limit. Units: `MPa`, K, m^3/kg, kJ/kg, kJ/(kg K).
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite argument, `t` first; [`Error::OutOfRange`] for `t`
/// outside `273.15..=2273.15`, for no state, and for two states.
///
/// # Examples
///
/// ```
/// let a = ricemath_steam::region2(1.0_f64, 700.0).unwrap();
/// let b = ricemath_steam::state_pairs::state_ts(a.t, a.s).unwrap();
/// assert!((b.p - 1.0).abs() < 1e-8);
/// ```
///
/// # See also
///
/// [`pressures_ts`], [`crate::select::state_ps`].
pub fn state_ts<T: Float>(t: T, s: T) -> Result<State<T>, Error> {
    let t = check("t", t, T_MIN, 2273.15, false, "273.15 K <= t <= 2273.15 K")?;
    let s = finite("s", s)?;
    if let Some((l, v)) = sat_t(t)? {
        if let Some(x) = quality(s, l.s, v.s, 0.461_526) {
            return round(mix(l, v, x));
        }
    }
    let mut f = |p: f64| pt(p, t).map(|st| (st.s - s) / s.abs().max(0.461_526));
    let found = scan(geometric(P_MIN, p_top(t), 600), 600, &mut f)?;
    let p = one_root("s", found)?;
    round(state_pt(p, t)?)
}

/// State from temperature (K) and specific volume (m^3/kg).
///
/// Wet state when `t <= 623.15` and `v` is between the saturated volumes at `t`; else the
/// pressure is found from `v(p, t) = v`. Region 3 is not covered.
///
/// # Usage
///
/// Use it when a temperature and a specific volume are known. Units: `MPa`, K, m^3/kg, kJ/kg, kJ/(kg K).
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite or nonpositive argument, `t` first;
/// [`Error::OutOfRange`] for `t` outside `273.15..=2273.15` or for no state.
///
/// # Examples
///
/// ```
/// let a = ricemath_steam::region1(10.0_f64, 300.0).unwrap();
/// let b = ricemath_steam::state_pairs::state_tv(a.t, a.v).unwrap();
/// assert!((b.p - 10.0).abs() < 1e-7);
/// ```
///
/// # See also
///
/// [`state_trho`], [`state_pv`].
pub fn state_tv<T: Float>(t: T, v: T) -> Result<State<T>, Error> {
    let t = check("t", t, T_MIN, 2273.15, false, "273.15 K <= t <= 2273.15 K")?;
    let v = check("v", v, 0.0, f64::MAX, false, "v > 0")?;
    if let Some((l, g)) = sat_t(t)? {
        if let Some(x) = quality(v, l.v, g.v, 0.0) {
            return round(mix(l, g, x));
        }
    }
    let mut f = |p: f64| pt(p, t).map(|st| st.v / v - 1.0);
    let found = scan(geometric(P_MIN, p_top(t), 600), 600, &mut f)?;
    let p = one_root("v", found)?;
    round(state_pt(p, t)?)
}

/// State from temperature (K) and density (kg/m^3); the same as [`state_tv`] with `v = 1/rho`.
///
/// # Usage
///
/// Use it when a temperature and a density are known. Units: `MPa`, K, m^3/kg, kJ/kg, kJ/(kg K).
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite or nonpositive argument, `t` first; else as
/// [`state_tv`].
///
/// # Examples
///
/// ```
/// let a = ricemath_steam::region1(10.0_f64, 300.0).unwrap();
/// let b = ricemath_steam::state_pairs::state_trho(a.t, a.rho).unwrap();
/// assert!((b.p - 10.0).abs() < 1e-7);
/// ```
///
/// # See also
///
/// [`state_tv`], [`state_pv`].
pub fn state_trho<T: Float>(t: T, rho: T) -> Result<State<T>, Error> {
    let r = check("rho", rho, 0.0, f64::MAX, false, "rho > 0")?;
    state_tv(t, T::from_f64(1.0 / r))
}

/// State from pressure (`MPa`) and specific volume (m^3/kg).
///
/// Wet state when `p` is in the saturation range and `v` is between the saturated volumes at
/// `p`; else the temperature is found from `v(p, t) = v` for `273.15 <= t <= 2273.15`. Near 4
/// degrees Celsius a liquid volume can have two temperatures: that is [`Error::OutOfRange`]
/// ("ambiguous"). Region 3 is not covered.
///
/// # Usage
///
/// Use it when a pressure and a specific volume are known. Units: `MPa`, K, m^3/kg, kJ/kg, kJ/(kg K).
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite or nonpositive argument, `p` first;
/// [`Error::OutOfRange`] for `p > 100`, for no state and for two states.
///
/// # Examples
///
/// ```
/// let a = ricemath_steam::region2(1.0_f64, 700.0).unwrap();
/// let b = ricemath_steam::state_pairs::state_pv(a.p, a.v).unwrap();
/// assert!((b.t - 700.0).abs() < 1e-7);
/// ```
///
/// # See also
///
/// [`state_tv`], [`crate::select::state_ph`].
pub fn state_pv<T: Float>(p: T, v: T) -> Result<State<T>, Error> {
    let p = check("p", p, 0.0, P_MAX, false, "p <= 100 MPa")?;
    let v = check("v", v, 0.0, f64::MAX, false, "v > 0")?;
    if p >= crate::region4::pressure(T_MIN) && p <= crate::region4::pressure(T_SAT_MAX) {
        let (l, g) = wet_phases(p)?;
        if let Some(x) = quality(v, l.v, g.v, 0.0) {
            return round(mix(l, g, x));
        }
    }
    let mut f = |t: f64| pt(p, t).map(|st| st.v / v - 1.0);
    let found = scan(t_grid, T_GRID_N, &mut f)?;
    let t = one_root("v", found)?;
    round(state_pt(p, t)?)
}

/// State from enthalpy (kJ/kg) and entropy (kJ/(kg K)).
///
/// Along a line of constant entropy the enthalpy rises with pressure, so the pressure is the
/// root of `h(p, s) = h`. The two-phase part of the line is the mixture at the quality that
/// gives `s`. Region 3 is not covered: a pair whose isentrope root lies there gives an error.
///
/// # Usage
///
/// Use it for a turbine or compressor, when the enthalpy and the entropy are known. Units: `MPa`, K, m^3/kg, kJ/kg, kJ/(kg K).
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite argument, `h` first; [`Error::OutOfRange`] when no
/// state in the supported regions has this pair.
///
/// # Examples
///
/// ```
/// let a = ricemath_steam::region2(1.0_f64, 700.0).unwrap();
/// let b = ricemath_steam::state_pairs::state_hs(a.h, a.s).unwrap();
/// assert!((b.p - 1.0).abs() < 1e-8);
/// ```
///
/// # See also
///
/// [`crate::select::state_ph`], [`crate::select::state_ps`].
pub fn state_hs<T: Float>(h: T, s: T) -> Result<State<T>, Error> {
    let h = finite("h", h)?;
    let s = finite("s", s)?;
    let isentrope = |p: f64| -> Result<State<f64>, Error> {
        if p >= crate::region4::pressure(T_MIN) && p <= crate::region4::pressure(T_SAT_MAX) {
            let (l, g) = wet_phases(p)?;
            if let Some(x) = quality(s, l.s, g.s, 0.461_526) {
                return Ok(mix(l, g, x));
            }
        }
        state_ps(p, s)
    };
    let mut f = |p: f64| isentrope(p).map(|st| (st.h - h) / h.abs().max(126.0));
    let found = scan(geometric(P_MIN, P_MAX, 48), 48, &mut f)?;
    let p = one_root("h", found)?;
    round(isentrope(p)?)
}

#[rustfmt::skip]
#[path = "generated/state_pairs.rs"]
mod forms;
pub use forms::*;
