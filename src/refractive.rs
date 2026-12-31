//! The refractive index of water and steam (IAPWS R9-97).
//!
//! ```text
//! pub fn refractive_index<T: Float>(t: T, rho: T, wavelength: T) -> Result<T, Error>
//! ```
//!
//! `t` is in K, `rho` in kg/m^3 and `wavelength` in micrometres. Method (release equation 1 and
//! Table 1, read directly from `docs/sources/iapws-r9-97-refractive.pdf`), with
//! `Tb = t/273.15`, `rb = rho/1000`, `Lb = wavelength/0.589`:
//! `X = rb (a0 + a1 rb + a2 Tb + a3 Lb^2 Tb + a4/Lb^2 + a5/(Lb^2 - 0.2292020^2) + a6/(Lb^2 - 5.432937^2) + a7 rb^2)`
//! and `n = sqrt((1 + 2X) / (1 - X))`.

use crate::dual::Dual;
use crate::{Error, Float};

const A: [f64; 8] = [
    0.244_257_733,
    9.746_344_76e-3,
    -3.732_349_96e-3,
    2.686_784_72e-4,
    1.589_205_70e-3,
    2.459_342_59e-3,
    0.900_704_920,
    -1.666_262_19e-2,
];
const L_UV: f64 = 0.229_202_0;
const L_IR: f64 = 5.432_937;

/// Returns the refractive index of water and steam with respect to vacuum (dimensionless).
/// Use it to find how much light slows down in water or steam, compared with a vacuum.
///
/// `t` is in K, `rho` the mass density in kg/m^3 and `wavelength` in micrometres. The valid
/// range of the release is `-12 C <= t <= 500 C` (261.15 K to 773.15 K), `0 <= rho <= 1060`
/// kg/m^3 and `0.2 <= wavelength <= 1.1` um.
///
/// # Usage
///
/// Use it with a density from [`crate::state_pt`]. The release names IAPWS-95 for the pressure to
/// density step; IF97 density differs a little. Pass K, not degrees Celsius.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with the name `t`, `rho` or `wavelength` for a nonfinite,
/// nonpositive (`rho`: negative) value, [`Error::OutOfRange`] with that name outside the range,
/// and [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// Release Table 3 at 0.58900 um, 0 C and 0.1 `MPa` (about 999.84 kg/m^3) gives 1.334344.
///
/// ```
/// use ricemath_steam::refractive_index;
/// let n = refractive_index(273.15_f64, 999.84, 0.589)?;
/// assert!((n - 1.334_344).abs() <= 2e-5);
/// # Ok::<(), ricemath_steam::Error>(())
/// ```
///
/// # How it fits
///
/// Get the density from [`crate::state_pt`] when the point is outside region 3, or from
/// [`crate::region3()`]. [`crate::dielectric_constant`] gives the electric partner. The method
/// is the [Lorentz-Lorenz
/// equation](https://en.wikipedia.org/wiki/Lorentz%E2%80%93Lorenz_equation).
///
/// # See also
///
/// [`crate::dielectric_constant`] gives the static dielectric constant.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once at the end (design point G2 of `PLAN.md`).
pub fn refractive_index<T: Float>(t: T, rho: T, wavelength: T) -> Result<T, Error> {
    let t = crate::error::check("t", t, 261.15, 773.15, false, "-12 <= t <= 500 C")?;
    let rho = crate::error::check("rho", rho, 0.0, 1060.0, true, "0 <= rho <= 1060 kg/m^3")?;
    let lam = crate::error::check(
        "wavelength",
        wavelength,
        0.2,
        1.1,
        false,
        "0.2 <= wavelength <= 1.1 um",
    )?;
    let tb = t / 273.15;
    let rb = rho / 1000.0;
    let lb = lam / 0.589;
    let l2 = lb * lb;
    let sum = A[0]
        + A[1] * rb
        + A[2] * tb
        + A[3] * l2 * tb
        + A[4] / l2
        + A[5] / (l2 - L_UV * L_UV)
        + A[6] / (l2 - L_IR * L_IR)
        + A[7] * rb * rb;
    let x = rb * sum;
    crate::error::value(libm::sqrt((1.0 + 2.0 * x) / (1.0 - x)))
}

/// The refractive index with derivatives for `(t, rho, wavelength)` (crate-internal; the `_u`
/// forms use it). The formula is the one of [`refractive_index`].
pub(crate) fn n_dual<const K: usize>(t: Dual<K>, rho: Dual<K>, lam: Dual<K>) -> Dual<K> {
    let c = Dual::<K>::c;
    let tb = t / c(273.15);
    let rb = rho / c(1000.0);
    let lb = lam / c(0.589);
    let l2 = lb * lb;
    let sum = c(A[0])
        + c(A[1]) * rb
        + c(A[2]) * tb
        + c(A[3]) * l2 * tb
        + c(A[4]) / l2
        + c(A[5]) / (l2 - c(L_UV * L_UV))
        + c(A[6]) / (l2 - c(L_IR * L_IR))
        + c(A[7]) * rb * rb;
    let x = rb * sum;
    ((c(1.0) + c(2.0) * x) / (c(1.0) - x)).sqrt()
}

pub use crate::region_u::{refractive_index_propagate, refractive_index_u};

#[rustfmt::skip]
#[path = "generated/refractive.rs"]
mod forms;
pub use forms::*;
