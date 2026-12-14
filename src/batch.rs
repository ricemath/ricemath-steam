//! Rust slice APIs with scalar lane kernels and per-lane errors.
//!
//! Outputs have one entry per input. Empty slices are valid. Length errors leave
//! the entire output unchanged. Input rules and units match the scalar functions.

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
        match self {
            Self::LengthMismatch { input, output } => {
                write!(f, "batch length mismatch: {input} inputs, {output} outputs")
            }
        }
    }
}

impl core::error::Error for BatchError {}

/// Returns the active lane kernel name, `"scalar"`.
///
/// # Usage
/// Call to identify the implementation used by the batch functions.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_steam::batch_kernel(), "scalar");
/// ```
///
/// # See also
/// [`b23_pressure_batch`] processes slices with this kernel.
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}

/// B23 pressures in `MPa` from temperatures in K, with scalar bits per lane.
///
/// # Usage
/// Pass temperatures from 623.15 to 863.15 K and equally sized output storage.
/// Both float types compute in `f64` and round once, as [`crate::b23_pressure`].
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] without writes for unequal lengths.
/// Each output otherwise holds the scalar value or its [`Error`].
///
/// # Examples
/// ```
/// let mut out = [Ok(0.0_f64); 2];
/// ricemath_steam::b23_pressure_batch(&[650.0, 700.0], &mut out)?;
/// assert_eq!(out[0], ricemath_steam::b23_pressure(650.0));
/// # Ok::<(), ricemath_steam::BatchError>(())
/// ```
///
/// # See also
/// [`b23_temperature_batch`] gives the inverse boundary.
pub fn b23_pressure_batch<T: Float>(
    input: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::unary(input, output, crate::b23_pressure)
}

/// B23 temperatures in K from pressures in `MPa`, with scalar bits per lane.
///
/// # Usage
/// Pass pressures from 16.5291643 to 100 `MPa` and equally sized output storage.
/// Both float types compute in `f64` and round once, as [`crate::b23_temperature`].
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] without writes for unequal lengths.
/// Each output otherwise holds the scalar value or its [`Error`].
///
/// # Examples
/// ```
/// let mut out = [Ok(0.0_f32); 1];
/// ricemath_steam::b23_temperature_batch(&[30.0], &mut out)?;
/// assert_eq!(out[0], ricemath_steam::b23_temperature(30.0));
/// # Ok::<(), ricemath_steam::BatchError>(())
/// ```
///
/// # See also
/// [`b23_pressure_batch`] gives the inverse boundary.
pub fn b23_temperature_batch<T: Float>(
    input: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::unary(input, output, crate::b23_temperature)
}

/// Saturation pressures in `MPa` from temperatures in K, with scalar bits per lane.
///
/// # Usage
/// Pass temperatures from 273.15 to 647.096 K and equally sized output storage.
/// Both float types compute in `f64` and round once, as [`crate::saturation_pressure`].
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] without writes for unequal lengths.
/// Each output otherwise holds the scalar value or its [`Error`].
///
/// # Examples
/// ```
/// let mut out = [Ok(0.0_f64); 1];
/// ricemath_steam::saturation_pressure_batch(&[300.0], &mut out)?;
/// assert_eq!(out[0], ricemath_steam::saturation_pressure(300.0));
/// # Ok::<(), ricemath_steam::BatchError>(())
/// ```
///
/// # See also
/// [`saturation_temperature_batch`] gives the inverse saturation line.
pub fn saturation_pressure_batch<T: Float>(
    input: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::unary(input, output, crate::saturation_pressure)
}

/// Saturation temperatures in K from pressures in `MPa`, with scalar bits per lane.
///
/// # Usage
/// Pass pressures from 0.000611212 to 22.064 `MPa` and equally sized output storage.
/// Both float types compute in `f64` and round once, as [`crate::saturation_temperature`].
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] without writes for unequal lengths.
/// Each output otherwise holds the scalar value or its [`Error`].
///
/// # Examples
/// ```
/// let mut out = [Ok(0.0_f32); 1];
/// ricemath_steam::saturation_temperature_batch(&[1.0], &mut out)?;
/// assert_eq!(out[0], ricemath_steam::saturation_temperature(1.0));
/// # Ok::<(), ricemath_steam::BatchError>(())
/// ```
///
/// # See also
/// [`saturation_pressure_batch`] gives the inverse saturation line.
pub fn saturation_temperature_batch<T: Float>(
    input: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::unary(input, output, crate::saturation_temperature)
}
