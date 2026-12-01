//! The state of water or steam: the result type of the region functions.
//!
//! Design point G5 (`PLAN.md`). Units of IF97: pressure in `MPa`, temperature in K, density in
//! kg/m^3, specific volume in m^3/kg, energies in kJ/kg, entropy and heat capacities in
//! kJ/(kg K), speed of sound in m/s.

use crate::error::{Error, value};
use crate::float::Float;

/// The specific gas constant of IF97, kJ/(kg K).
pub(crate) const R: f64 = 0.461_526;

/// A state of water or steam and its properties.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct State<T> {
    /// Pressure, `MPa`.
    pub p: T,
    /// Temperature, K.
    pub t: T,
    /// Density, kg/m^3.
    pub rho: T,
    /// Specific volume, m^3/kg.
    pub v: T,
    /// Specific internal energy, kJ/kg.
    pub u: T,
    /// Specific enthalpy, kJ/kg.
    pub h: T,
    /// Specific entropy, kJ/(kg K).
    pub s: T,
    /// Specific isobaric heat capacity, kJ/(kg K).
    pub cp: T,
    /// Specific isochoric heat capacity, kJ/(kg K).
    pub cv: T,
    /// Speed of sound, m/s.
    pub w: T,
}

/// The derivatives of a dimensionless Gibbs function `g(pi, tau)`: `(g, g_pi, g_pipi, g_tau,
/// g_tautau, g_pitau)`.
pub(crate) type Gibbs = (f64, f64, f64, f64, f64, f64);

/// The state at `(p, t)` from the reduced pressure `pi`, the inverse reduced temperature
/// `tau` and the derivatives of the Gibbs function (regions 1, 2 and 5).
///
/// The order of operations (kept by `tools/oracle/mirror.py`): `rt = R t`;
/// `v = rt (pi g_pi) / (p 1000)`; `rho = 1 / v`; `u = rt (tau g_tau - pi g_pi)`;
/// `h = rt (tau g_tau)`; `s = R (tau g_tau - g)`; `cp = -(R (tau^2 g_tautau))`;
/// `a = g_pi - tau g_pitau`; `cv = R (a a / g_pipi - tau^2 g_tautau)`;
/// `w = sqrt(1000 rt (g_pi g_pi) / (a a / (tau^2 g_tautau) - g_pipi))`, `tau^2 = tau tau`.
pub(crate) fn from_gibbs<T: Float>(
    p: f64,
    t: f64,
    pi: f64,
    tau: f64,
    d: Gibbs,
) -> Result<State<T>, Error> {
    let (g, gp, gpp, gt, gtt, gpt) = d;
    let rt = R * t;
    let v = rt * (pi * gp) / (p * 1000.0);
    let tt = tau * tau;
    let a = gp - tau * gpt;
    Ok(State {
        p: value(p)?,
        t: value(t)?,
        rho: value(1.0 / v)?,
        v: value(v)?,
        u: value(rt * (tau * gt - pi * gp))?,
        h: value(rt * (tau * gt))?,
        s: value(R * (tau * gt - g))?,
        cp: value(-(R * (tt * gtt)))?,
        cv: value(R * (a * a / gpp - tt * gtt))?,
        w: value(libm::sqrt(
            1000.0 * rt * (gp * gp) / (a * a / (tt * gtt) - gpp),
        ))?,
    })
}
