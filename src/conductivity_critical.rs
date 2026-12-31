//! The thermal conductivity of water and steam with the critical enhancement (IAPWS R15-11,
//! industrial equation, section 3).
//!
//! The specification is in `spec/conductivity_critical.yaml` and the tests are in `tests/conductivity_critical.rs`.
//!
//! Signatures (the `signatures` key of the spec):
//!
//! ```text
//! pub fn thermal_conductivity<T: Float>(p: T, t: T) -> Result<T, Error>
//! pub fn thermal_conductivity_rho_t<T: Float>(rho: T, t: T) -> Result<T, Error>
//! ```
//!
//! The result is `lambda0 * lambda1 + lambda2` in W/(m K) (Eq. 15 of the release). Use
//! [`crate::thermal_conductivity_background`] when the critical enhancement is not wanted, or for
//! a density input in any region; use these functions for the full value near the critical point.
//!
//! Method (release Eq. 18 to 26, `read: direct`): `lambda2 = 177.8514 * rho * cp * T * Z(y) / mu`
//! in the dimensionless variables of the release; `cp` is `cp / R` with `R = 0.461 518 05`;
//! `y = xi / 0.40 nm`; `xi = 0.13 nm * (dchi / 0.06)^(0.630 / 1.239)`; `dchi` is
//! `rho * (zeta(T) - zeta(TR) * TR / T)` set to 0 when negative, `TR = 1.5`. `zeta(T)` is
//! `(d rho / d p)T` from IF97, `zeta(TR)` comes from Eq. 25 with Table 6. The footnote clamp
//! (value negative or above 1e13 gives 1e13) applies to `zeta` and to `cp`. `lambda2` is 0 in
//! region 5 and for `rho = 0`.

use crate::error::{Error, check, value};
use crate::float::Float;
use crate::select::{Region, region_of};
use crate::state::State;

/// Specific gas constant of the release (Eq. 6), kJ/(kg K).
pub(crate) const R_RELEASE: f64 = 0.461_518_05;
/// Coefficients `A_ij` of Eq. 25 (Table 6): row `j` (density range), column `i` (power).
pub(crate) const A: [[f64; 6]; 5] = [
    [
        6.537_868_071_995_16,
        -5.611_499_549_233_48,
        3.396_241_673_613_25,
        -2.274_926_297_308_78,
        10.263_185_466_270_9,
        1.978_150_503_315_19,
    ],
    [
        6.527_177_592_817_99,
        -6.308_169_833_875_75,
        8.083_792_854_925_95,
        -9.822_405_101_976_03,
        12.135_841_379_139_5,
        -5.543_496_645_712_95,
    ],
    [
        5.355_005_298_961_24,
        -3.964_156_899_254_46,
        8.919_902_089_187_95,
        -12.033_872_950_579,
        9.194_948_651_943_02,
        -2.168_662_744_797_12,
    ],
    [
        1.552_259_599_066_81,
        0.464_621_290_821_181,
        8.932_373_748_614_79,
        -11.032_196_006_112_6,
        6.167_809_999_333_6,
        -0.965_458_722_086_812,
    ],
    [
        1.119_999_264_199_94,
        0.595_748_562_571_649,
        9.889_525_650_789_2,
        -10.325_505_114_704,
        4.668_612_944_574_14,
        -0.503_243_546_373_828,
    ],
];
/// Upper bounds of the density ranges `j = 0..3` of Eq. 26 (dimensionless density).
pub(crate) const RANGE: [f64; 4] = [0.310_559_006, 0.776_397_516, 1.242_236_025, 1.863_354_037];
/// Limit of the footnote clamp.
pub(crate) const CLAMP: f64 = 1e13;

/// Dimensionless `zeta(TR, rho)` of Eq. 25 for the dimensionless density `d`.
fn zeta_ref(d: f64) -> f64 {
    let j = RANGE.iter().take_while(|&&bound| d > bound).count();
    let sum = A
        .get(j)
        .unwrap_or(&A[4])
        .iter()
        .rev()
        .fold(0.0, |acc, &a| acc * d + a);
    1.0 / sum
}

/// Function `Z(y)` of Eq. 19 with the cut of Eq. 21; `kappa = cp / cv`, `d = rho / 322`.
fn z_of(y: f64, kappa: f64, d: f64) -> f64 {
    if y < 1.2e-7 {
        return 0.0;
    }
    let inner = (1.0 - 1.0 / kappa) * libm::atan(y) + y / kappa;
    let cut = 1.0 - libm::exp(-1.0 / (1.0 / y + y * y / (3.0 * d * d)));
    2.0 / (core::f64::consts::PI * y) * (inner - cut)
}

fn clamp(v: f64) -> f64 {
    if v.is_nan() || !(0.0..=CLAMP).contains(&v) {
        CLAMP
    } else {
        v
    }
}

/// `lambda2` in W/(m K) from a thermodynamic state in IF97 units.
fn lambda2(s: &State<f64>) -> Result<f64, Error> {
    let (rho, t) = (s.rho, s.t);
    if rho <= 0.0 {
        return Ok(0.0);
    }
    let d = rho / 322.0;
    let tb = t / 647.096;
    let zeta = clamp(1e6 * s.cp / (s.cv * s.w * s.w));
    let cp = clamp(s.cp);
    let ps = 22.064 / 322.0;
    let dchi = (d * (ps * zeta - zeta_ref(d) * 1.5 / tb)).max(0.0);
    let xi = 0.13 * libm::pow(dchi / 0.06, 0.630 / 1.239);
    let z = z_of(xi / 0.40, s.cp / s.cv, d);
    let mu = crate::viscosity::viscosity(rho, t)? * 1e6;
    Ok(1e-3 * 177.8514 * d * (cp / R_RELEASE) * tb / mu * z)
}

fn total(s: &State<f64>) -> Result<f64, Error> {
    let bg = crate::conductivity::thermal_conductivity_background(s.rho, s.t)?;
    Ok(bg + lambda2(s)?)
}

/// Thermal conductivity with the critical enhancement, from pressure and temperature, in W/(m K).
/// Use it to find how well water or steam carries heat, with the effect near the critical
/// point.
///
/// IAPWS R15-11 Eq. (15), industrial form: `lambda0 * lambda1 + lambda2`, with the density and
/// the heat capacities from IF97 and the viscosity from [`crate::viscosity()`]. The calculation
/// uses `f64`; the result is rounded to `T`.
///
/// Range: `0 < p <= 100` `MPa` for `273.15 <= t <= 1073.15` K, `p <= 50` `MPa` up to 1173.15 K (the
/// ranges of [`crate::state_pt`]); `p` in `MPa`, `t` in K.
///
/// # Usage
///
/// Call `thermal_conductivity(p, t)` for the full value. Use
/// [`crate::thermal_conductivity_background`] for the value without `lambda2` or when only a
/// density is known. Far from the critical point the two differ by the size of `lambda2` only.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `p` or `t` is NaN, infinite or not greater than 0.
/// [`Error::OutOfRange`] outside the range. [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_steam::thermal_conductivity;
/// // Release Table 7: 20 MPa, 620 K gives 0.481485195 W/(m K).
/// let lambda = thermal_conductivity(20.0_f64, 620.0).unwrap();
/// assert!((lambda - 0.481_485_195).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// [`crate::thermal_conductivity_background`] leaves out the critical part, and
/// [`thermal_conductivity_rho_t`] takes a density. The equation is the industrial one of IAPWS
/// R15-11; see [Thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity).
///
/// # See also
///
/// [`thermal_conductivity_rho_t`], [`crate::thermal_conductivity_background`].
///
/// # f32 rule
///
/// Computes in `f64` and rounds once (design point G2 of `PLAN.md`).
pub fn thermal_conductivity<T: Float>(p: T, t: T) -> Result<T, Error> {
    let region = region_of(p, t)?;
    let (pf, tf) = (p.to_f64(), t.to_f64());
    let s: State<f64> = match region {
        Region::One => crate::region1::eval(pf, tf)?,
        Region::Two => crate::region2::eval(pf, tf)?,
        Region::Three => crate::region3::region3_pt(pf, tf)?,
        Region::Five => {
            let s: State<f64> = crate::region5::eval(pf, tf)?;
            return value(crate::conductivity::thermal_conductivity_background(
                s.rho, s.t,
            )?);
        }
    };
    value(total(&s)?)
}

/// Thermal conductivity with the critical enhancement, from density and temperature in the
/// region 3 domain, in W/(m K).
/// Use it to find the same value as [`crate::thermal_conductivity`] when you know the
/// density in region 3.
///
/// Same equation as [`thermal_conductivity`]; the thermodynamic state comes from
/// [`crate::region3()`]. `rho` in kg/m^3, `t` in K.
///
/// Range: the range of [`crate::region3()`].
///
/// # Usage
///
/// Call `thermal_conductivity_rho_t(rho, t)` for states near the critical point given by density.
///
/// # Errors
///
/// The errors of [`crate::region3()`] ([`Error::InvalidInput`], [`Error::OutOfRange`]) and
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_steam::thermal_conductivity_rho_t;
/// // Release Table 9: 222 kg/m^3, 647.35 K gives 0.366879411 W/(m K).
/// let lambda = thermal_conductivity_rho_t(222.0_f64, 647.35).unwrap();
/// assert!((lambda - 0.366_879_411).abs() < 1e-4);
/// ```
///
/// # How it fits
///
/// [`thermal_conductivity`] takes a pressure instead of a density. [`crate::region3()`] gives
/// region 3 states. See [Critical
/// point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29) for why this zone
/// needs density.
///
/// # See also
///
/// [`thermal_conductivity`].
///
/// # f32 rule
///
/// Computes in `f64` and rounds once (design point G2 of `PLAN.md`).
pub fn thermal_conductivity_rho_t<T: Float>(rho: T, t: T) -> Result<T, Error> {
    let rho = check("rho", rho, 0.0, f64::INFINITY, false, "rho > 0 kg/m^3")?;
    let t = check("t", t, 623.15, 863.15, false, "623.15 K <= t <= 863.15 K")?;
    let s: State<f64> = crate::region3::eval(rho, t)?;
    value(total(&s)?)
}
pub use crate::conductivity_u::{
    thermal_conductivity_propagate, thermal_conductivity_rho_t_propagate,
    thermal_conductivity_rho_t_u, thermal_conductivity_u,
};

#[rustfmt::skip]
#[path = "generated/conductivity_critical.rs"]
mod forms;
pub use forms::*;
