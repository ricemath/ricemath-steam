//! The static dielectric constant of water and steam (IAPWS R8-97, Fernandez et al. 1997).
//!
//! The function takes temperature in K and mass density in kg/m^3 (the units of
//! [`crate::State`]). The release gives pressure only through the IAPWS-95 equation of state, which
//! this crate does not hold; get the density from [`crate::state_pt`] (IF97) or another equation.
//!
//! ```text
//! pub fn dielectric_constant<T: Float>(t: T, rho: T) -> Result<T, Error>
//! ```
//!
//! Method (release equations 3, 4, 5, 7 and Tables 1 and 2, read directly from
//! `docs/sources/iapws-r8-97-dielectric.pdf`): the g factor
//! `g = 1 + sum N_h (rho/rho_c)^i_h (T_c/T)^j_h + N_12 (rho/rho_c) (T/228 - 1)^-1.2`, then
//! `A = N_A mu^2 rho g / (eps_0 k T)`, `B = N_A alpha rho / (3 eps_0)` and
//! `eps = (1 + A + 5B + sqrt(9 + 2A + 18B + A^2 + 10AB + 9B^2)) / (4 - 4B)`.

use crate::dual::Dual;
use crate::{Error, Float};

const T_C: f64 = 647.096;
const MOLAR_MASS: f64 = 0.018_015_268;
const AVOGADRO: f64 = 6.022_136_7e23;
const BOLTZMANN: f64 = 1.380_658e-23;
const ALPHA: f64 = 1.636e-40;
const MU: f64 = 6.138e-30;
const C_LIGHT: f64 = 299_792_458.0;
const PI: f64 = core::f64::consts::PI;

/// Coefficients `N_h`, exponents `i_h` and `j_h` of release Table 2, `h = 1..=11`.
const TABLE: [(f64, f64, f64); 11] = [
    (0.978_224_486_826, 1.0, 0.25),
    (-0.957_771_379_375, 1.0, 1.0),
    (0.237_511_794_148, 1.0, 2.5),
    (0.714_692_244_396, 2.0, 1.5),
    (-0.298_217_036_956, 3.0, 1.5),
    (-0.108_863_472_196, 3.0, 2.5),
    (0.949_327_488_264e-1, 4.0, 2.0),
    (-0.980_469_816_509e-2, 5.0, 2.0),
    (0.165_167_634_970e-4, 6.0, 5.0),
    (0.937_359_795_772e-4, 7.0, 0.5),
    (-0.123_179_218_720e-9, 10.0, 10.0),
];
const N12: f64 = 0.196_096_504_426e-2;

/// Returns the static dielectric constant (relative permittivity, dimensionless) of water.
/// Use it to find how strongly water weakens an electric field, compared with a vacuum.
///
/// `t` is in K and `rho` is the mass density in kg/m^3. The valid range of this function is
/// `238 <= t <= 873` K and `0 <= rho <= 1300` kg/m^3. The release is valid from 238 K to 873 K and
/// up to 1000 `MPa`; the density limit of 1300 kg/m^3 is the crate bound that covers that
/// pressure range (the densest state in the release tables is 1258 kg/m^3).
///
/// # Usage
///
/// Use it with a density from [`crate::state_pt`]. The release states IAPWS-95 for the
/// pressure to density step; IF97 density differs by a small amount, so the result differs a
/// little from the release check values. Pass a temperature in K, not in degrees Celsius.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `t` or `rho` for a nonfinite, nonpositive `t` or
/// negative `rho`, [`Error::OutOfRange`] with that name outside the range, and
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// Release Table 4: 300 K and 55.31735 mol/dm^3 give 77.74735.
///
/// ```
/// use ricemath_steam::dielectric_constant;
/// let rho = 55.317_35 * 18.015_268;
/// let eps = dielectric_constant(300.0_f64, rho)?;
/// assert!((eps - 77.747_35).abs() <= 1e-4);
/// # Ok::<(), ricemath_steam::Error>(())
/// ```
///
/// # How it fits
///
/// Get the density from [`crate::state_pt`] when the point is outside region 3, or from
/// [`crate::region3()`]. [`crate::refractive_index`] gives the optical partner. See [Relative
/// permittivity](https://en.wikipedia.org/wiki/Relative_permittivity).
///
/// # See also
///
/// [`crate::refractive_index`] gives the refractive index; [`crate::state_pt`] gives the density.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and the result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn dielectric_constant<T: Float>(t: T, rho: T) -> Result<T, Error> {
    let t = crate::error::check("t", t, 238.0, 873.0, false, "238 <= t <= 873 K")?;
    let rho = crate::error::check("rho", rho, 0.0, 1300.0, true, "0 <= rho <= 1300 kg/m^3")?;
    let eps0 = 1.0 / (4.0e-7 * PI * C_LIGHT * C_LIGHT);
    let rho_c = 322.0 / MOLAR_MASS;
    let molar = rho / MOLAR_MASS;
    let delta = molar / rho_c;
    let tau = T_C / t;
    let mut g = 1.0;
    for (n, i, j) in TABLE {
        g += n * libm::pow(delta, i) * libm::pow(tau, j);
    }
    g += N12 * delta * libm::pow(t / 228.0 - 1.0, -1.2);
    let a = AVOGADRO * MU * MU * molar * g / (eps0 * BOLTZMANN * t);
    let b = AVOGADRO * ALPHA * molar / (3.0 * eps0);
    let root = libm::sqrt(9.0 + 2.0 * a + 18.0 * b + a * a + 10.0 * a * b + 9.0 * b * b);
    crate::error::value((1.0 + a + 5.0 * b + root) / (4.0 - 4.0 * b))
}

/// The dielectric constant with derivatives for `(t, rho)` (crate-internal; the `_u` forms
/// use it). The formula is the one of [`dielectric_constant`].
pub(crate) fn eps_dual<const K: usize>(t: Dual<K>, rho: Dual<K>) -> Dual<K> {
    let c = Dual::<K>::c;
    let eps0 = 1.0 / (4.0e-7 * PI * C_LIGHT * C_LIGHT);
    let rho_c = 322.0 / MOLAR_MASS;
    let molar = rho / c(MOLAR_MASS);
    let delta = molar / c(rho_c);
    let tau = c(T_C) / t;
    let mut g = c(1.0);
    for (n, i, j) in TABLE {
        g = g + c(n) * pow_d(delta, i) * pow_d(tau, j);
    }
    g = g + c(N12) * delta * pow_d(t / c(228.0) - c(1.0), -1.2);
    let a = c(AVOGADRO * MU * MU / (eps0 * BOLTZMANN)) * molar * g / t;
    let b = c(AVOGADRO * ALPHA / (3.0 * eps0)) * molar;
    let root =
        (c(9.0) + c(2.0) * a + c(18.0) * b + a * a + c(10.0) * a * b + c(9.0) * b * b).sqrt();
    (c(1.0) + a + c(5.0) * b + root) / (c(4.0) - c(4.0) * b)
}

/// `x^e` with its derivative for a constant exponent.
fn pow_d<const K: usize>(x: Dual<K>, e: f64) -> Dual<K> {
    let k = e * libm::pow(x.v, e - 1.0);
    let mut d = x.d;
    for y in &mut d {
        *y *= k;
    }
    Dual {
        v: libm::pow(x.v, e),
        d,
    }
}

pub use crate::region_u::{dielectric_constant_propagate, dielectric_constant_u};

#[rustfmt::skip]
#[path = "generated/dielectric.rs"]
mod forms;
pub use forms::*;
