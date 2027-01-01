//! The viscosity of water and steam (IAPWS 2008 release, for industrial use: mu2 = 1).
//!
//! The specification is in spec/viscosity.yaml.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes). Units of IF97: p in `MPa`, t in K, rho in kg/m^3 (see `crate::State`).
//!
//! ```text
//! pub fn viscosity<T: Float>(rho: T, t: T) -> Result<T, Error>
//! ```
//!
//! The result is in Pa s. The critical enhancement `mu2` is 1 (the industrial form of the release);
//! the validity of a `(rho, t)` pair is the caller's matter.
//!
//! Input rules (checked first, in the order of the signature, with `crate::error::check(name, v,
//! lo, hi, zero_ok, range_text)`, which takes the argument in `T`, rounds the bounds to `T` and
//! returns the `f64` value): `rho`: finite and >= 0 (`zero_ok = true`); `t`: 273.15 <= t <=
//! 1173.15. Results go through `crate::state::from_gibbs` or `crate::error::value` (NaN or infinite
//! gives `Error::NoValue`).
//!
//! Compute in `f64` (convert each argument with `to_f64`) and round the results to `T` only at the
//! end (design point G2 of `PLAN.md`). Keep the order of operations below: the tolerance factors of
//! the fixture rows were measured for it with a float mirror (`tools/oracle/mirror.py`).
//!
//! ```text
//! tb = t / 647.096;  rinv = 647.096 / t;  dt = (647.096 - t) / t;  d = rho / 322.0;  dm = d - 1.0
//! den  = Horner of the 4 coefficients H0 in rinv, from the last one down
//! zero = sqrt(tb) / den                                          // sqrt = libm::sqrt
//! s    = Horner in dt over the rows i = 5 down to 0 of
//!        (Horner in dm over the columns j = 6 down to 0 of H1[i][j])
//! result = 1e-4 * zero * exp(d * s)                            // exp = libm::exp
//! ```
//!
//! (Horner from the last coefficient with the zero entries included gives the same bits as the
//! sparse sum.)
//!
//! ```text
//! H0 = [1.677_52, 2.204_62, 0.636_656_4, -0.241_605]
//! H1 (6 rows i, 7 columns j) = [
//! [5.200_94e-1, 2.225_31e-1, -2.813_78e-1, 1.619_13e-1, -3.253_72e-2, 0.0, 0.0],
//! [8.508_95e-2, 9.991_15e-1, -9.068_51e-1, 2.573_99e-1, 0.0, 0.0, 0.0],
//! [-1.083_74, 1.887_97, -7.724_79e-1, 0.0, 0.0, 0.0, 0.0],
//! [-2.895_55e-1, 1.266_13, -4.898_37e-1, 0.0, 6.984_52e-2, 0.0, -4.356_73e-3],
//! [0.0, 0.0, -2.570_40e-1, 0.0, 0.0, 8.721_02e-3, 0.0],
//! [0.0, 1.205_73e-1, 0.0, 0.0, 0.0, 0.0, -5.932_64e-4],
//! ]
//! ```

use crate::error::{Error, check, value};
use crate::float::Float;
use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, check_inputs, finish, near_limit,
};

/// Dilute-gas denominator coefficients from the module table.
const H0: [f64; 4] = [1.677_52, 2.204_62, 0.636_656_4, -0.241_605];

/// Residual coefficients, with rows in temperature and columns in density.
const H1: [[f64; 7]; 6] = [
    [
        5.200_94e-1,
        2.225_31e-1,
        -2.813_78e-1,
        1.619_13e-1,
        -3.253_72e-2,
        0.0,
        0.0,
    ],
    [
        8.508_95e-2,
        9.991_15e-1,
        -9.068_51e-1,
        2.573_99e-1,
        0.0,
        0.0,
        0.0,
    ],
    [-1.083_74, 1.887_97, -7.724_79e-1, 0.0, 0.0, 0.0, 0.0],
    [
        -2.895_55e-1,
        1.266_13,
        -4.898_37e-1,
        0.0,
        6.984_52e-2,
        0.0,
        -4.356_73e-3,
    ],
    [0.0, 0.0, -2.570_40e-1, 0.0, 0.0, 8.721_02e-3, 0.0],
    [0.0, 1.205_73e-1, 0.0, 0.0, 0.0, 0.0, -5.932_64e-4],
];

/// The industrial viscosity of water and steam in Pa s (IAPWS 2008).
/// Use it to find how thick water or steam is, from a density and a temperature.
///
/// Uses the dilute-gas factor and the exponential density correction, evaluated
/// by Horner's rule in reduced density and inverse temperature; `mu2 = 1`.
/// Range: finite `rho >= 0` in kg/m^3 and `273.15 <= t <= 1173.15` K.
/// The caller determines whether the density and temperature form a valid state.
///
/// # Usage
///
/// Use this for industrial dynamic viscosity at finite `rho >= 0` kg/m^3 and
/// `273.15 <= t <= 1173.15` K; the result is in Pa s, with critical factor `mu2 = 1`.
/// Use [`crate::state_pt`] to obtain density from pressure and temperature first.
/// Zero density is the dilute-gas limit; the caller must choose a physically valid state.
/// Do not pass pressure as density or interpret the result as kinematic viscosity.
/// Both float types compute in `f64`; bounds and the final result are rounded to the type.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite argument, negative density,
/// or temperature not greater than zero; [`Error::OutOfRange`] for temperature
/// outside the range; [`Error::NoValue`] if the rounded result is nonfinite.
/// Arguments are checked in signature order.
///
/// # Examples
///
/// ```
/// use ricemath_steam::viscosity;
/// let mu = viscosity(998.0_f64, 298.15).unwrap();
/// assert!((mu - 0.000_889_735).abs() < 1e-9); // Pa s
/// ```
///
/// # How it fits
///
/// [`crate::state_pt`] supplies the density, and [`crate::thermal_conductivity_background`]
/// takes the same inputs. See [Viscosity](https://en.wikipedia.org/wiki/Viscosity).
///
/// # See also
///
/// [`crate::state_pt`] supplies density from pressure and temperature;
/// [`crate::region3()`] evaluates a state from density;
/// [`crate::thermal_conductivity_background`] gives heat transport.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn viscosity<T: Float>(rho: T, t: T) -> Result<T, Error> {
    let rho = check("rho", rho, 0.0, f64::INFINITY, true, "rho >= 0 kg/m^3")?;
    let t = check("t", t, 273.15, 1173.15, false, "273.15 K <= t <= 1173.15 K")?;
    let tb = t / 647.096;
    let rinv = 647.096 / t;
    let dt = (647.096 - t) / t;
    let d = rho / 322.0;
    let dm = d - 1.0;
    let den = H0.iter().rev().fold(0.0, |acc, h| acc * rinv + h);
    let zero = libm::sqrt(tb) / den;
    let s = H1.iter().rev().fold(0.0, |acc, row| {
        let residual = row.iter().rev().fold(0.0, |sum, h| sum * dm + h);
        acc * dt + residual
    });
    value(1e-4 * zero * libm::exp(d * s))
}

/// Viscosity with the uncertainty of the density `rho` (kg/m^3) and temperature `t` (K).
///
/// The value has the same bits as [`viscosity`]. The slopes are exact. The formula has no
/// interior seam. A nominal point within 2 standard deviations of an edge of the range of
/// an input gives the `near_limit` warning that names the input.
///
/// # Usage
///
/// Use this when inputs have an uncertainty; call [`viscosity`] when they do not.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`viscosity`] for the nominal values.
///
/// # See also
///
/// [`viscosity`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::uncertain::Measured;
/// use ricemath_steam::viscosity::viscosity_u;
/// let m = viscosity_u(Measured::new(998.0_f64, 1.0)?, Measured::new(300.0, 0.1)?)?;
/// assert!(m.std_dev > 0.0 && m.warning.is_none());
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn viscosity_u<T: Float>(
    rho: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let r = viscosity_propagate(
        &[rho.value(), t.value()],
        &[rho.std_dev(), t.std_dev()],
        None,
    )?;
    Ok(r.output)
}

/// Viscosity from arrays of values and standard deviations, with the gradient.
///
/// # Usage
///
/// Use this when inputs have an uncertainty; call [`viscosity`] when they do not.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or the plain error.
///
/// # See also
///
/// [`viscosity`] is the plain call; [`Measured`] holds an input.
///
/// # Examples
///
/// ```
/// use ricemath_steam::viscosity::viscosity_propagate;
/// let r = viscosity_propagate(&[998.0_f64, 300.0], &[0.0, 0.0], None)?;
/// assert!(r.gradient[1] < 0.0 && r.output.std_dev == 0.0);
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
pub fn viscosity_propagate<T: Float>(
    value: &[T; 2],
    std_dev: &[T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let u = [std_dev[0].to_f64(), std_dev[1].to_f64()];
    check_inputs(&u, &["rho", "t"], corr)?;
    let v = viscosity(value[0], value[1])?;
    let (rho, t) = (value[0].to_f64(), value[1].to_f64());
    let warning = near_limit("rho", rho, u[0], 0.0, f64::INFINITY).or_else(|| {
        near_limit(
            "t",
            t,
            u[1],
            T::from_f64(273.15).to_f64(),
            T::from_f64(1173.15).to_f64(),
        )
    });
    let tc = 647.096;
    let tb = t / tc;
    let rinv = tc / t;
    let drinv = -tc / (t * t);
    let dt = (tc - t) / t;
    let d = rho / 322.0;
    let dm = d - 1.0;
    let (mut den, mut slope_den) = (0.0, 0.0);
    for h in H0.iter().rev() {
        slope_den = slope_den * rinv + den;
        den = den * rinv + h;
    }
    let sq = libm::sqrt(tb);
    let zero = sq / den;
    let dzero = (den / (2.0 * tc * sq) - sq * slope_den * drinv) / (den * den);
    let (mut s, mut slope_t, mut slope_m) = (0.0, 0.0, 0.0);
    for row in H1.iter().rev() {
        let (mut res, mut slope_res) = (0.0, 0.0);
        for h in row.iter().rev() {
            slope_res = slope_res * dm + res;
            res = res * dm + h;
        }
        slope_t = slope_t * dt + s;
        slope_m = slope_m * dt + slope_res;
        s = s * dt + res;
    }
    let ex = libm::exp(d * s);
    let mu = 1e-4 * zero * ex;
    let g_rho = mu * (s + d * slope_m) / 322.0;
    let g_t = 1e-4 * ex * (dzero + zero * d * slope_t * (-tc / (t * t)));
    Ok(finish(v, [g_rho, g_t], &u, corr, warning))
}

#[rustfmt::skip]
#[path = "generated/viscosity.rs"]
mod forms;
pub use forms::*;
