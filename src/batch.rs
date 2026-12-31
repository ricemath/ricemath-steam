//! Rust slice APIs with scalar lane kernels and per-lane errors.
//!
//! Outputs have one entry per input. Empty slices are valid. Length errors leave
//! the entire output unchanged. Input rules and units match the scalar functions.
//! Both float types compute in `f64` and round once in each scalar call.

mod kernel;

use core::fmt;

use crate::{Error, Float};

/// A batch shape error, distinct from a scalar error in one lane.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum BatchError {
    /// The output does not have one entry per input.
    LengthMismatch {
        /// Number of input lanes.
        input: usize,
        /// Number of output lanes.
        output: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::LengthMismatch { input, output } = self;
        write!(f, "batch length mismatch: {input} inputs, {output} outputs")
    }
}

impl core::error::Error for BatchError {}

/// Returns `"scalar"`, `"avx2"`, or `"neon"`. Vector kernels need feature `simd`.
/// It names the routine that the batch functions use.
/// # Usage
/// Identify the implementation used by the batch functions.
/// # Examples
/// ```
/// assert!(matches!(ricemath_steam::batch_kernel(), "scalar" | "avx2" | "neon"));
/// ```
/// # How it fits
/// The batch functions are [`b23_pressure_batch`], [`b23_temperature_batch`],
/// [`saturation_pressure_batch`] and [`saturation_temperature_batch`]. Vector kernels use
/// [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
/// # See also
/// [`b23_pressure_batch`] processes slices with this kernel.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::avx2() {
        return "avx2";
    }
    #[cfg(feature = "simd")]
    if crate::simd::neon() {
        return "neon";
    }
    "scalar"
}

/// Forces the scalar kernel on (`true`) or restores the run-time choice (`false`).
/// It is for tests: it makes the batch functions use the plain scalar routine.
/// # Usage
/// Test hook that compares the kernels; the results never change.
/// # Examples
/// ```
/// ricemath_steam::batch::force_scalar_kernel(true);
/// assert_eq!(ricemath_steam::batch_kernel(), "scalar");
/// ricemath_steam::batch::force_scalar_kernel(false);
/// ```
/// # How it fits
/// Call [`batch_kernel`] to see which kernel runs. The batch functions give the same results
/// with every kernel.
/// # See also
/// [`batch_kernel`] names the active kernel.
#[cfg(feature = "simd")]
pub fn force_scalar_kernel(on: bool) {
    crate::simd::force_scalar(on);
}

/// B23 pressures in `MPa` from temperatures in K, with scalar bits per lane.
/// Use it to compute B23 pressures from temperatures for a whole list in one call.
/// # Usage
/// Pass temperatures from 623.15 to 863.15 K and equally sized output storage.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] without writes for unequal lengths.
/// # Examples
/// ```
/// let mut out = [Ok(0.0_f64); 2];
/// assert!(ricemath_steam::b23_pressure_batch(&[650.0, 700.0], &mut out).is_ok());
/// ```
/// # How it fits
/// Each entry equals the result of [`crate::b23_pressure`] on the same input.
/// [`b23_temperature_batch`] runs the inverse function. [`batch_kernel`] tells which kernel
/// runs.
/// # See also
/// [`b23_temperature_batch`] gives the inverse boundary.
pub fn b23_pressure_batch<T: Float>(
    input: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::unary(input, output, crate::b23_pressure, kernel::Op::B23Pressure)
}

/// B23 temperatures in K from pressures in `MPa`, with scalar bits per lane.
/// Use it to compute B23 temperatures from pressures for a whole list in one call.
/// # Usage
/// Pass pressures from 16.5291643 to 100 `MPa` and equally sized output storage.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] without writes for unequal lengths.
/// # Examples
/// ```
/// let mut out = [Ok(0.0_f32); 1];
/// assert!(ricemath_steam::b23_temperature_batch(&[30.0], &mut out).is_ok());
/// ```
/// # How it fits
/// Each entry equals the result of [`crate::b23_temperature`] on the same input.
/// [`b23_pressure_batch`] runs the inverse function. [`batch_kernel`] tells which kernel runs.
/// # See also
/// [`b23_pressure_batch`] gives the inverse boundary.
pub fn b23_temperature_batch<T: Float>(
    input: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::unary(
        input,
        output,
        crate::b23_temperature,
        kernel::Op::B23Temperature,
    )
}

/// Saturation pressures in `MPa` from temperatures in K, with scalar bits per lane.
/// Use it to compute saturation pressures from temperatures for a whole list in one call.
/// # Usage
/// Pass temperatures from 273.15 to 647.096 K and equally sized output storage.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] without writes for unequal lengths.
/// # Examples
/// ```
/// let mut out = [Ok(0.0_f64); 1];
/// assert!(ricemath_steam::saturation_pressure_batch(&[300.0], &mut out).is_ok());
/// ```
/// # How it fits
/// Each entry equals the result of [`crate::saturation_pressure`] on the same input.
/// [`saturation_temperature_batch`] runs the inverse function. [`batch_kernel`] tells which
/// kernel runs.
/// # See also
/// [`saturation_temperature_batch`] gives the inverse saturation line.
pub fn saturation_pressure_batch<T: Float>(
    input: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::unary(
        input,
        output,
        crate::saturation_pressure,
        kernel::Op::SaturationPressure,
    )
}

/// Saturation temperatures in K from pressures in `MPa`, with scalar bits per lane.
/// Use it to compute saturation temperatures from pressures for a whole list in one call.
/// # Usage
/// Pass pressures from 0.000611212 to 22.064 `MPa` and equally sized output storage.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] without writes for unequal lengths.
/// # Examples
/// ```
/// let mut out = [Ok(0.0_f32); 1];
/// assert!(ricemath_steam::saturation_temperature_batch(&[1.0], &mut out).is_ok());
/// ```
/// # How it fits
/// Each entry equals the result of [`crate::saturation_temperature`] on the same input.
/// [`saturation_pressure_batch`] runs the inverse function. [`batch_kernel`] tells which kernel
/// runs.
/// # See also
/// [`saturation_pressure_batch`] gives the inverse saturation line.
pub fn saturation_temperature_batch<T: Float>(
    input: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::unary(
        input,
        output,
        crate::saturation_temperature,
        kernel::Op::SaturationTemperature,
    )
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
