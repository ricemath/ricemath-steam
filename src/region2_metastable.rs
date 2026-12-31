//! Supplementary region 2 metastable-vapor equation of IAPWS-IF97.
//!
//! Attribution: International Association for the Properties of Water and Steam,
//! IAPWS R7-97(2012), section 6.2, equations (18), (19), tables 10 (footnote),
//! 12, 16 and 17; read: direct. Spec: `spec/region2_metastable.yaml`.
//!
//! Method: pi = p / 1 `MPa`, tau = 540 K / t. Sum the residual terms in pi and
//! tau - 0.5 with the shared Horner helper, and the ideal terms in tau with
//! the shared plain-sum helper. Add ln(pi) and its derivatives, then use
//! the Gibbs property relations of table 12 via `from_gibbs`.
//!
//! Section 6.2 defines the lower boundary by h = hg - 0.05 (hg - hf), using
//! equilibrium enthalpies at the given pressure. Solve this monotone enthalpy
//! equation by 64 bisections between half the saturation temperature and
//! saturation; this bracket encloses the boundary over the pressure range.
//! The boundary calculation uses only enthalpy, avoiding unphysical sound
//! speeds outside the domain. Round temperature bounds to the input type.

use crate::error::{Error, check};
use crate::float::Float;
use crate::series::{Term, series, sums};
use crate::state::{Gibbs, R, State, from_gibbs};

/// Table 10 including the two metastable coefficients in its footnote; read: direct.
pub(crate) const IDEAL: [Term; 9] = [
    (0, 0, -0.969_372_683_930_49e1),
    (0, 1, 0.100_872_759_700_06e2),
    (0, -5, -0.560_879_112_830_20e-2),
    (0, -4, 0.714_527_380_814_55e-1),
    (0, -3, -0.407_104_982_239_28),
    (0, -2, 0.142_408_191_714_44e1),
    (0, -1, -0.438_395_113_194_50e1),
    (0, 2, -0.284_086_324_607_72),
    (0, 3, 0.212_684_637_533_07e-1),
];

/// Table 16, residual equation (19); read: direct.
pub(crate) const RESIDUAL: [Term; 13] = [
    (1, 0, -0.733_622_601_865_06e-2),
    (1, 2, -0.882_238_319_431_46e-1),
    (1, 5, -0.723_345_552_132_45e-1),
    (1, 11, -0.408_131_785_344_55e-2),
    (2, 1, 0.200_978_033_802_07e-2),
    (2, 7, -0.530_459_218_986_42e-1),
    (2, 16, -0.761_904_090_869_70e-2),
    (3, 4, -0.634_980_376_573_13e-2),
    (3, 16, -0.860_430_930_285_88e-1),
    (4, 7, 0.753_215_815_227_70e-2),
    (4, 10, -0.792_383_754_461_39e-2),
    (5, 9, -0.228_881_607_784_47e-3),
    (5, 10, -0.264_565_014_828_10e-2),
];

/// State of metastable steam at pressure `p` (`MPa`) and temperature `t` (K).
/// Use it for steam that is cooler than its boiling point and has not yet formed drops.
///
/// Range: `0.000611657 <= p <= 10` `MPa` (triple-point pressure, equation (9)).
/// Temperature lies between the 5% equilibrium moisture line and saturation,
/// inclusive (section 6.2): `h >= hg - 0.05 * (hg - hf)`, where `hf` and `hg`
/// are equilibrium liquid and vapor enthalpies at `p`. Bounds round to `T`.
/// The temperature can be below the triple-point temperature. See [`State`]
/// for all result units: energies in kJ/kg, heat capacities and entropy in
/// kJ/(kg K), volume in m³/kg, density in kg/m³, sound speed in m/s.
///
/// # Usage
///
/// Call `region2_metastable(1.0_f64, 450.0)` for metastable vapor. Both `f64`
/// and `f32` inputs compute in `f64`, rounding each result once to `T`.
/// This is an explicit equation choice; [`crate::state_pt`] selects equilibrium
/// states and does not dispatch to this function. The returned `State` describes
/// single-phase metastable vapor, not a wet equilibrium mixture.
///
/// # Errors
///
/// [`Error::InvalidInput`] for NaN, infinity or nonpositive arguments;
/// [`Error::OutOfRange`] for pressure or temperature outside the domain;
/// [`Error::NoValue`] for a result not finite in `T`. Checks report the first
/// invalid argument in signature order (`p`, then `t`).
///
/// # Examples
///
/// ```
/// use ricemath_steam::region2_metastable;
/// let vapor = region2_metastable(1.0_f64, 450.0)?; // MPa, K
/// assert!((vapor.h - 2768.81115).abs() < 0.00001); // kJ/kg
/// # Ok::<(), ricemath_steam::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::region2()`] gives steam in equilibrium, and [`crate::saturation_temperature`] gives
/// the upper limit of the temperature. See
/// [Metastability](https://en.wikipedia.org/wiki/Metastability).
///
/// # See also
///
/// [`crate::region2()`] for stable vapor; [`crate::saturation_temperature`]
/// for the upper boundary; [`crate::state_pt`] for equilibrium selection.
pub fn region2_metastable<T: Float>(p: T, t: T) -> Result<State<T>, Error> {
    let p = check(
        "p",
        p,
        0.000_611_657,
        10.0,
        false,
        "0.000611657 MPa <= p <= 10 MPa",
    )?;
    check("t", t, 0.0, f64::MAX, false, "t must be positive")?;
    let ts = crate::region4::saturation_temperature(p)?;
    let lo = lower_temperature(p, ts)?;
    let t = check(
        "t",
        t,
        lo,
        ts,
        false,
        "5% equilibrium moisture temperature <= t <= saturation temperature at p",
    )?;
    eval(p, t)
}

/// The temperature of the 5% moisture line at the pressure `p` (`ts` is the saturation
/// temperature at `p`); the lower limit of `t`.
pub(crate) fn lower_temperature(p: f64, ts: f64) -> Result<f64, Error> {
    let hf = crate::region1::eval::<f64>(p, ts)?.h;
    let hg = crate::region2::eval::<f64>(p, ts)?.h;
    let target = hg - 0.05 * (hg - hf);
    let (mut lo, mut hi) = (ts * 0.5, ts);
    for _ in 0..64 {
        let mid = lo + (hi - lo) * 0.5;
        let tau = 540.0 / mid;
        let (_, gt, _) = sums(&IDEAL, tau);
        let h = R * mid * (tau * (gt + series(&RESIDUAL, p, tau - 0.5).fy));
        if h < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(lo + (hi - lo) * 0.5)
}

/// Evaluate equations (18), (19) without range checks.
fn eval<T: Float>(p: f64, t: f64) -> Result<State<T>, Error> {
    let tau = 540.0 / t;
    let d = series(&RESIDUAL, p, tau - 0.5);
    let (i0, i1, i2) = sums(&IDEAL, tau);
    let g: Gibbs = (
        libm::log(p) + i0 + d.f,
        1.0 / p + d.fx,
        d.fxx - 1.0 / (p * p),
        i1 + d.fy,
        i2 + d.fyy,
        d.fxy,
    );
    from_gibbs(p, t, p, tau, g)
}

pub use crate::region_u::{region2_metastable_propagate, region2_metastable_u};

#[rustfmt::skip]
#[path = "generated/region2_metastable.rs"]
mod forms;
pub use forms::*;
