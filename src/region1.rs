//! Region 1 of IAPWS-IF97: compressed and saturated liquid water.
//!
//! The specification is in spec/region1.yaml.
//!
//! Signature (the `signatures` key of `spec/region1.yaml`):
//!
//! ```text
//! pub fn region1<T: Float>(p: T, t: T) -> Result<State<T>, Error>
//! ```
//!
//! The dimensionless Gibbs function of region 1, with `pi = p / 16.53 MPa` and
//! `tau = 1386 K / T`:
//!
//! ```text
//! g(pi, tau) = sum n_i (7.1 - pi)^I_i (tau - 1.222)^J_i     (34 terms, table TABLE)
//! ```
//!
//! Method: the sum and its derivatives by `crate::series::series` with `x = 7.1 - pi` and
//! `y = tau - 1.222`; then `g_pi = -f_x`, `g_pipi = f_xx`, `g_tau = f_y`, `g_tautau = f_yy`,
//! `g_pitau = -f_xy`, and the state by `crate::state::from_gibbs`. The coefficients were typed
//! by the seed author from memory; the generator checks them against the verification values
//! of the release (route T of the fixtures).

use crate::error::{Error, check};
use crate::float::Float;
use crate::series::{Term, series};
use crate::state::{Gibbs, State, from_gibbs};

/// The terms `(I, J, n)` of the Gibbs function of region 1 (IAPWS-IF97), sorted by `I`.
pub(crate) const TABLE: [Term; 34] = [
    (0, -2, 0.146_329_712_131_67),
    (0, -1, -0.845_481_871_691_14),
    (0, 0, -0.375_636_036_720_40e1),
    (0, 1, 0.338_551_691_683_85e1),
    (0, 2, -0.957_919_633_878_72),
    (0, 3, 0.157_720_385_132_28),
    (0, 4, -0.166_164_171_995_01e-1),
    (0, 5, 0.812_146_299_835_68e-3),
    (1, -9, 0.283_190_801_238_04e-3),
    (1, -7, -0.607_063_015_658_74e-3),
    (1, -1, -0.189_900_682_184_19e-1),
    (1, 0, -0.325_297_487_705_05e-1),
    (1, 1, -0.218_417_171_754_14e-1),
    (1, 3, -0.528_383_579_699_30e-4),
    (2, -3, -0.471_843_210_732_67e-3),
    (2, 0, -0.300_017_807_930_26e-3),
    (2, 1, 0.476_613_939_069_87e-4),
    (2, 3, -0.441_418_453_308_46e-5),
    (2, 17, -0.726_949_962_975_94e-15),
    (3, -4, -0.316_796_448_450_54e-4),
    (3, 0, -0.282_707_979_853_12e-5),
    (3, 6, -0.852_051_281_201_03e-9),
    (4, -5, -0.224_252_819_080_00e-5),
    (4, -2, -0.651_712_228_956_01e-6),
    (4, 10, -0.143_417_299_379_24e-12),
    (5, -8, -0.405_169_968_601_17e-6),
    (8, -11, -0.127_343_017_416_41e-8),
    (8, -6, -0.174_248_712_306_34e-9),
    (21, -29, -0.687_621_312_955_31e-18),
    (23, -31, 0.144_783_078_285_21e-19),
    (29, -38, 0.263_357_816_627_95e-22),
    (30, -39, -0.119_476_226_400_71e-22),
    (31, -40, 0.182_280_945_814_04e-23),
    (32, -41, -0.935_370_872_924_58e-25),
];

/// The state of liquid water in region 1 of IAPWS-IF97 at the pressure `p` (`MPa`) and the
/// temperature `t` (K).
/// Use it to find all the properties of liquid water from a pressure and a temperature.
///
/// Range: `0 < p <= 100` `MPa` and `273.15 <= t <= 623.15` K. The region is the liquid side of
/// the saturation line (`p >= saturation_pressure(t)`); the function does not check the
/// side, so a point slightly below the saturation pressure gives the metastable liquid.
///
/// # Usage
///
/// Use this for a known liquid state with `0 < p <= 100` `MPa` and
/// `273.15 <= t <= 623.15` K; use [`crate::state_pt`] for automatic selection.
/// The saturation side is not checked: a slightly lower pressure gives metastable liquid.
/// Use [`crate::saturated_liquid`] for liquid at equilibrium with vapor.
/// Pass `MPa` and kelvin, not Pa and Celsius. Both float types compute in `f64`,
/// with bounds rounded to the input type and results rounded at the end.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`p`, then `t`) when an argument is NaN, infinite or not greater
/// than 0; [`Error::OutOfRange`] when it is outside the range; [`Error::NoValue`] when a
/// result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region1;
/// let s = region1(3.0_f64, 300.0).unwrap();
/// assert!((s.h - 115.331_273).abs() < 1e-6); // kJ/kg
/// assert!((s.v - 0.001_002_151_68).abs() < 1e-11); // m^3/kg
/// ```
///
/// # How it fits
///
/// [`crate::state_pt`] calls it for you for liquid points. [`crate::saturated_liquid`] uses it
/// on the boiling line, and [`crate::region2()`] covers steam. The equation is a [Gibbs free
/// energy](https://en.wikipedia.org/wiki/Gibbs_free_energy) formula.
///
/// # See also
///
/// [`crate::state_pt`] selects a region; [`crate::region2()`] evaluates vapor;
/// [`crate::saturated_liquid`] evaluates liquid on the saturation line.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn region1<T: Float>(p: T, t: T) -> Result<State<T>, Error> {
    let p = check("p", p, 0.0, 100.0, false, "p <= 100 MPa")?;
    let t = check("t", t, 273.15, 623.15, false, "273.15 K <= t <= 623.15 K")?;
    eval(p, t)
}

/// The state of region 1 at `(p, t)` without the input checks (crate-internal; the
/// saturated liquid uses it).
pub(crate) fn eval<T: Float>(p: f64, t: f64) -> Result<State<T>, Error> {
    let (pi, tau, g) = gibbs(p, t);
    from_gibbs(p, t, pi, tau, g)
}

/// Reduced variables and Gibbs derivatives without input checks.
pub(crate) fn gibbs(p: f64, t: f64) -> (f64, f64, Gibbs) {
    let pi = p / 16.53;
    let tau = 1386.0 / t;
    let d = series(&TABLE, 7.1 - pi, tau - 1.222);
    (pi, tau, (d.f, -d.fx, d.fxx, d.fy, d.fyy, -d.fxy))
}

pub use crate::region_u::{region1_propagate, region1_u};

#[rustfmt::skip]
#[path = "generated/region1.rs"]
mod forms;
pub use forms::*;
