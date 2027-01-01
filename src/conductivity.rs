//! The thermal conductivity of water and steam (IAPWS 2011) without the critical enhancement.
//!
//! The specification is in spec/conductivity.yaml and the tests are in tests/conductivity.rs.
//!
//! Signature (the `signatures` key of `spec/conductivity.yaml`):
//!
//! ```text
//! pub fn thermal_conductivity_background<T: Float>(rho: T, t: T) -> Result<T, Error>
//! ```
//!
//! The result is `lambda0 * lambda1` in W/(m K). Units of IF97: p in `MPa`, t in K, rho in
//! kg/m^3. The critical enhancement `lambda2` is not in release 0.1; near the critical point
//! the true conductivity is larger.
//!
//! Compute in `f64` and round to `T` only at the end (design point G2 of `PLAN.md`). The
//! tolerance factors of the fixture rows were measured for this order of operations:
//!
//! ```text
//! tb = t / 647.096;  rinv = 647.096 / t;  dt = (647.096 - t) / t;  d = rho / 322.0;  dm = d - 1.0
//! den  = Horner of the 5 coefficients L0 in rinv, from the last one down
//! zero = sqrt(tb) / den                                          // sqrt = libm::sqrt
//! s    = Horner in dt over the rows i = 4 down to 0 of
//!        (Horner in dm over the columns j = 5 down to 0 of L1[i][j])
//! result = 1e-3 * zero * exp(d * s)                            // exp = libm::exp
//! ```
//!
//! Horner from the last coefficient, with the zero entries of `L1` included, gives the same
//! bits as the sparse sum.

use crate::error::{Error, check, value};
use crate::float::Float;

/// Dilute-gas coefficients `L0`, lowest power of `647.096 / t` first.
pub(crate) const L0: [f64; 5] = [
    2.443_221e-3,
    1.323_095e-2,
    6.770_357e-3,
    -3.454_586e-3,
    4.096_266e-4,
];

/// Density coefficients `L1` (row `i`, column `j`), including the zero entries.
pub(crate) const L1: [[f64; 6]; 5] = [
    [
        1.603_973_57,
        -0.646_013_523,
        0.111_443_906,
        0.102_997_357,
        -0.050_412_363_4,
        0.006_098_592_58,
    ],
    [
        2.337_718_42,
        -2.788_437_78,
        1.536_161_67,
        -0.463_045_512,
        0.083_282_701_9,
        -0.007_192_012_45,
    ],
    [
        2.196_505_29,
        -4.545_807_85,
        3.557_772_44,
        -1.409_449_78,
        0.275_418_278,
        -0.020_593_881_6,
    ],
    [
        -1.210_513_78,
        1.608_129_89,
        -0.621_178_141,
        0.071_637_322_4,
        0.0,
        0.0,
    ],
    [
        -2.720_337_0,
        4.575_863_31,
        -3.183_692_45,
        1.116_834_8,
        -0.192_683_05,
        0.012_913_842,
    ],
];

/// Horner sum from the last coefficient down: `c0 + x (c1 + x (c2 + ...))`.
fn horner(coeffs: &[f64], x: f64) -> f64 {
    coeffs.iter().rev().fold(0.0, |acc, &coef| acc * x + coef)
}

/// Thermal conductivity of ordinary water without the critical enhancement, in W/(m K).
/// Use it to size a heat flow when the water is not near the critical point.
///
/// IAPWS 2011 background part `lambda0(t) * lambda1(rho, t)`. `lambda0` is the dilute-gas
/// factor: `sqrt(t / 647.096)` divided by a polynomial in `647.096 / t`, times `1e-3`.
/// `lambda1` is `exp((rho / 322) * s)`, where `s` is a polynomial in `(647.096 - t) / t`
/// and `rho / 322 - 1`. The critical enhancement is omitted, so near the critical point
/// the true conductivity is larger. The calculation uses `f64` and the result is rounded
/// to `T`.
///
/// Range: `rho >= 0` (kg/m^3; 0 is the dilute gas) and `273.15 <= t <= 1173.15` K. Each
/// bound is rounded to the input type. Density has no upper bound in this equation.
///
/// # Usage
///
/// Use this for background conductivity at finite `rho >= 0` kg/m^3 and
/// `273.15 <= t <= 1173.15` K; the result is in W/(m K).
/// Use [`crate::state_pt`] to obtain density from pressure and temperature first.
/// Zero density is the dilute-gas limit; pressure is not a density input.
/// The critical enhancement is omitted: near the critical point the true value is larger.
/// Both float types compute in `f64`; bounds and the final result are rounded to the type.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `rho` is NaN, infinite or negative, or when `t` is NaN,
/// infinite or not greater than 0. [`Error::OutOfRange`] when `t` is outside
/// 273.15 K to 1173.15 K. Arguments are checked in signature order (`rho`, then `t`).
/// [`Error::NoValue`] when the result is not finite in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_steam::thermal_conductivity_background;
/// // Dilute gas at 298.15 K: 0.0184341883 W/(m K), within 5e-11.
/// let lambda = thermal_conductivity_background(0.0_f64, 298.15).unwrap();
/// assert!((lambda - 0.018_434_188_3).abs() < 5e-11);
/// ```
///
/// # How it fits
///
/// Use [`crate::thermal_conductivity`] instead near 647 K and 22 `MPa`. [`crate::state_pt`]
/// supplies the density. See [Thermal
/// conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity) for the property.
///
/// # See also
///
/// [`crate::viscosity()`] gives dynamic viscosity at the same inputs;
/// [`crate::state_pt`] supplies density from pressure and temperature;
/// [`crate::region3()`] evaluates a state from density.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn thermal_conductivity_background<T: Float>(rho: T, t: T) -> Result<T, Error> {
    let rho = check("rho", rho, 0.0, f64::INFINITY, true, "rho >= 0")?;
    let t = check("t", t, 273.15, 1173.15, false, "273.15 K <= t <= 1173.15 K")?;
    value(background(rho, t))
}

/// `lambda0 * lambda1` at density `rho` (kg/m^3) and temperature `t` (K), without checks.
fn background(rho: f64, t: f64) -> f64 {
    let tb = t / 647.096;
    let rinv = 647.096 / t;
    let dt = (647.096 - t) / t;
    let d = rho / 322.0;
    let dm = d - 1.0;
    let den = horner(&L0, rinv);
    let zero = libm::sqrt(tb) / den;
    let s = L1
        .iter()
        .rev()
        .fold(0.0, |acc, row| acc * dt + horner(row, dm));
    1e-3 * zero * libm::exp(d * s)
}
pub use crate::conductivity_u::{
    thermal_conductivity_background_propagate, thermal_conductivity_background_u,
};

#[rustfmt::skip]
#[path = "generated/conductivity.rs"]
mod forms;
pub use forms::*;
