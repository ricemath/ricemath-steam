//! Region 2 of IAPWS-IF97: steam (superheated vapor and the vapor side of saturation).
//!
//! The specification is in spec/region2.yaml and the tests are in tests/region2.rs.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes). Units of IF97: p in `MPa`, t in K, rho in kg/m^3 (see `crate::State`).
//!
//! ```text
//! pub fn region2<T: Float>(p: T, t: T) -> Result<State<T>, Error>
//! ```
//!
//! Input rules (checked first, in the order of the signature, with `crate::error::check(name, v,
//! lo, hi, zero_ok, range_text)`, which takes the argument in `T`, rounds the bounds to `T` and
//! returns the `f64` value): `p`: 0 < p <= 100 (`check("p", p, 0.0, 100.0, false, ..)`); `t`:
//! 273.15 <= t <= 1073.15. The side of the saturation line and the B23 boundary are not checked.
//! Results go through `crate::state::from_gibbs` or `crate::error::value` (NaN or infinite gives
//! `Error::NoValue`).
//!
//! Compute in `f64` (convert each argument with `to_f64`) and round the results to `T` only at the
//! end (design point G2 of `PLAN.md`). Keep the order of operations below: the tolerance factors of
//! the fixture rows were measured for it with a float mirror (`tools/oracle/mirror.py`).
//!
//! ```text
//! pi = p / 1.0;  tau = 540.0 / t
//! d = crate::series::series(&RESIDUAL, pi, tau - 0.5)
//! (i0, i1, i2) = crate::series::sums(&IDEAL, tau)      // IDEAL as terms (0, J, n)
//! g = (ln(pi) + i0 + d.f,  1.0 / pi + d.fx,  d.fxx - 1.0 / (pi * pi),
//!      i1 + d.fy,  i2 + d.fyy,  d.fxy)                  // ln = libm::log
//! state = crate::state::from_gibbs(p, t, pi, tau, g)
//! ```
//!
//! Write the computation as `pub(crate) fn eval<T: Float>(p: f64, t: f64) -> Result<State<T>,
//! Error>` (no checks), and let `region2` check its arguments and call it, as `src/region1.rs` does
//! (the row of `src/select.rs` calls `eval`).
//!
//! The ideal-gas part `(J, n)`, written as terms `(0, J, n)` (9 terms):
//!
//! ```text
//! (0, -0.969_276_865_002_17e1),
//! (1, 0.100_866_559_680_18e2),
//! (-5, -0.560_879_112_830_20e-2),
//! (-4, 0.714_527_380_814_55e-1),
//! (-3, -0.407_104_982_239_28),
//! (-2, 0.142_408_191_714_44e1),
//! (-1, -0.438_395_113_194_50e1),
//! (2, -0.284_086_324_607_72),
//! (3, 0.212_684_637_533_07e-1),
//! ```
//!
//! The residual part `(I, J, n)`, sorted by `I` (43 terms):
//!
//! ```text
//! (1, 0, -0.177_317_424_732_13e-2),
//! (1, 1, -0.178_348_622_923_58e-1),
//! (1, 2, -0.459_960_136_963_65e-1),
//! (1, 3, -0.575_812_590_834_32e-1),
//! (1, 6, -0.503_252_787_279_30e-1),
//! (2, 1, -0.330_326_416_702_03e-4),
//! (2, 2, -0.189_489_875_163_15e-3),
//! (2, 4, -0.393_927_772_433_55e-2),
//! (2, 7, -0.437_972_956_505_73e-1),
//! (2, 36, -0.266_745_479_140_87e-4),
//! (3, 0, 0.204_817_376_923_09e-7),
//! (3, 1, 0.438_706_672_844_35e-6),
//! (3, 3, -0.322_776_772_385_70e-4),
//! (3, 6, -0.150_339_245_421_48e-2),
//! (3, 35, -0.406_682_535_626_49e-1),
//! (4, 1, -0.788_473_095_593_67e-9),
//! (4, 2, 0.127_907_178_522_85e-7),
//! (4, 3, 0.482_253_727_185_07e-6),
//! (5, 7, 0.229_220_763_376_61e-5),
//! (6, 3, -0.167_147_664_510_61e-10),
//! (6, 16, -0.211_714_723_213_55e-2),
//! (6, 35, -0.238_957_419_341_04e2),
//! (7, 0, -0.590_595_643_242_70e-17),
//! (7, 11, -0.126_218_088_991_01e-5),
//! (7, 25, -0.389_468_424_357_39e-1),
//! (8, 8, 0.112_562_113_604_59e-10),
//! (8, 36, -0.823_113_408_979_98e1),
//! (9, 13, 0.198_097_128_020_88e-7),
//! (10, 4, 0.104_069_652_101_74e-18),
//! (10, 10, -0.102_347_470_959_29e-12),
//! (10, 14, -0.100_181_793_795_11e-8),
//! (16, 29, -0.808_829_086_469_85e-10),
//! (16, 50, 0.106_930_318_794_09),
//! (18, 57, -0.336_622_505_741_71),
//! (20, 20, 0.891_858_453_554_21e-24),
//! (20, 35, 0.306_293_168_762_32e-12),
//! (20, 48, -0.420_024_676_982_08e-5),
//! (21, 21, -0.590_560_296_856_39e-25),
//! (22, 53, 0.378_269_476_134_57e-5),
//! (23, 39, -0.127_686_089_346_81e-14),
//! (24, 26, 0.730_876_105_950_61e-28),
//! (24, 40, 0.554_147_153_507_78e-16),
//! (24, 58, -0.943_697_072_412_10e-6),
//! ```
//!
//! The coefficients were typed by the seed author from memory; the generator checks them against
//! the verification values of the release (route T of the fixtures).

use crate::error::{Error, check};
use crate::float::Float;
use crate::series::{Term, series, sums};
use crate::state::{Gibbs, State, from_gibbs};

/// Ideal-gas terms `(0, J, n)` in the documented summation order.
pub(crate) const IDEAL: [Term; 9] = [
    (0, 0, -0.969_276_865_002_17e1),
    (0, 1, 0.100_866_559_680_18e2),
    (0, -5, -0.560_879_112_830_20e-2),
    (0, -4, 0.714_527_380_814_55e-1),
    (0, -3, -0.407_104_982_239_28),
    (0, -2, 0.142_408_191_714_44e1),
    (0, -1, -0.438_395_113_194_50e1),
    (0, 2, -0.284_086_324_607_72),
    (0, 3, 0.212_684_637_533_07e-1),
];

/// Residual terms `(I, J, n)`, sorted by `I`.
pub(crate) const RESIDUAL: [Term; 43] = [
    (1, 0, -0.177_317_424_732_13e-2),
    (1, 1, -0.178_348_622_923_58e-1),
    (1, 2, -0.459_960_136_963_65e-1),
    (1, 3, -0.575_812_590_834_32e-1),
    (1, 6, -0.503_252_787_279_30e-1),
    (2, 1, -0.330_326_416_702_03e-4),
    (2, 2, -0.189_489_875_163_15e-3),
    (2, 4, -0.393_927_772_433_55e-2),
    (2, 7, -0.437_972_956_505_73e-1),
    (2, 36, -0.266_745_479_140_87e-4),
    (3, 0, 0.204_817_376_923_09e-7),
    (3, 1, 0.438_706_672_844_35e-6),
    (3, 3, -0.322_776_772_385_70e-4),
    (3, 6, -0.150_339_245_421_48e-2),
    (3, 35, -0.406_682_535_626_49e-1),
    (4, 1, -0.788_473_095_593_67e-9),
    (4, 2, 0.127_907_178_522_85e-7),
    (4, 3, 0.482_253_727_185_07e-6),
    (5, 7, 0.229_220_763_376_61e-5),
    (6, 3, -0.167_147_664_510_61e-10),
    (6, 16, -0.211_714_723_213_55e-2),
    (6, 35, -0.238_957_419_341_04e2),
    (7, 0, -0.590_595_643_242_70e-17),
    (7, 11, -0.126_218_088_991_01e-5),
    (7, 25, -0.389_468_424_357_39e-1),
    (8, 8, 0.112_562_113_604_59e-10),
    (8, 36, -0.823_113_408_979_98e1),
    (9, 13, 0.198_097_128_020_88e-7),
    (10, 4, 0.104_069_652_101_74e-18),
    (10, 10, -0.102_347_470_959_29e-12),
    (10, 14, -0.100_181_793_795_11e-8),
    (16, 29, -0.808_829_086_469_85e-10),
    (16, 50, 0.106_930_318_794_09),
    (18, 57, -0.336_622_505_741_71),
    (20, 20, 0.891_858_453_554_21e-24),
    (20, 35, 0.306_293_168_762_32e-12),
    (20, 48, -0.420_024_676_982_08e-5),
    (21, 21, -0.590_560_296_856_39e-25),
    (22, 53, 0.378_269_476_134_57e-5),
    (23, 39, -0.127_686_089_346_81e-14),
    (24, 26, 0.730_876_105_950_61e-28),
    (24, 40, 0.554_147_153_507_78e-16),
    (24, 58, -0.943_697_072_412_10e-6),
];

/// The state of steam in region 2 of IAPWS-IF97 at pressure `p` (`MPa`) and
/// temperature `t` (K), from the ideal and residual Gibbs function derivatives.
/// Use it to find all the properties of steam from a pressure and a temperature.
///
/// Range: `0 < p <= 100` `MPa` and `273.15 <= t <= 1073.15` K. The side of
/// the saturation line and the B23 boundary are not checked. Calculations use
/// `f64`, with each state field rounded to `T` at the end. See [`State`] for
/// the units of the returned properties.
///
/// # Usage
///
/// Use this for known region 2 vapor with `0 < p <= 100` `MPa` and
/// `273.15 <= t <= 1073.15` K; use [`crate::state_pt`] for automatic selection.
/// Saturation and B23 sides are not checked. Pass `MPa` and kelvin, not Pa and Celsius.
/// Use [`crate::saturated_vapor`] for equilibrium vapor up to 623.15 K.
/// Both types compute in `f64`, including the hard case at 100 `MPa` above 863.15 K;
/// `f32` rounds only the results. Use `f64` when more output precision is needed.
///
/// # Errors
///
/// [`Error::InvalidInput`] when an argument is NaN, infinite or not greater
/// than zero; [`Error::OutOfRange`] when it is outside the range. Arguments
/// are checked in order: `p`, then `t`. [`Error::NoValue`] when a result is
/// not finite in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region2;
/// let steam = region2(0.1_f64, 500.0).unwrap();
/// assert!((2500.0..3500.0).contains(&steam.h)); // enthalpy bound in kJ/kg
/// ```
///
/// # How it fits
///
/// [`crate::state_pt`] calls it for you for steam points. [`crate::saturated_vapor`] uses it on
/// the boiling line, and [`crate::region5()`] covers hotter steam. The equation is a [Gibbs
/// free energy](https://en.wikipedia.org/wiki/Gibbs_free_energy) formula.
///
/// # See also
///
/// [`crate::state_pt`] selects a region; [`crate::region5()`] covers hotter steam;
/// [`crate::saturated_vapor`] evaluates vapor on the saturation line.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn region2<T: Float>(p: T, t: T) -> Result<State<T>, Error> {
    let p = check("p", p, 0.0, 100.0, false, "p <= 100 MPa")?;
    let t = check("t", t, 273.15, 1073.15, false, "273.15 K <= t <= 1073.15 K")?;
    eval(p, t)
}

/// Evaluate the region 2 Gibbs form without input checks for region selection.
pub(crate) fn eval<T: Float>(p: f64, t: f64) -> Result<State<T>, Error> {
    let (pi, tau, g) = gibbs(p, t);
    from_gibbs(p, t, pi, tau, g)
}

/// Reduced variables and Gibbs derivatives without input checks.
pub(crate) fn gibbs(p: f64, t: f64) -> (f64, f64, Gibbs) {
    let pi = p;
    let tau = 540.0 / t;
    let d = series(&RESIDUAL, pi, tau - 0.5);
    let (i0, i1, i2) = sums(&IDEAL, tau);
    let g = (
        libm::log(pi) + i0 + d.f,
        1.0 / pi + d.fx,
        d.fxx - 1.0 / (pi * pi),
        i1 + d.fy,
        i2 + d.fyy,
        d.fxy,
    );
    (pi, tau, g)
}

pub use crate::region_u::{region2_propagate, region2_u};

#[rustfmt::skip]
#[path = "generated/region2.rs"]
mod forms;
pub use forms::*;
