//! Lane kernels. Preserve the scalar operation order and rounding in every lane.
//! The vector kernels (feature `simd`) computes the raw formulas; range checks and the final
//! rounding stay the scalar ones, so every lane has the scalar bits and errors.

use super::BatchError;
use crate::{Error, Float};

/// The batch function, with the input range of its scalar function.
#[derive(Clone, Copy, Debug)]
pub(super) enum Op {
    B23Pressure,
    B23Temperature,
    SaturationPressure,
    SaturationTemperature,
}

#[cfg(feature = "simd")]
impl Op {
    fn simd(self) -> crate::simd::Op {
        match self {
            Self::B23Pressure => crate::simd::Op::B23Pressure,
            Self::B23Temperature => crate::simd::Op::B23Temperature,
            Self::SaturationPressure => crate::simd::Op::SaturationPressure,
            Self::SaturationTemperature => crate::simd::Op::SaturationTemperature,
        }
    }

    fn range(self) -> (f64, f64) {
        match self {
            Self::B23Pressure => (623.15, 863.15),
            Self::B23Temperature => (16.529_164_3, 100.0),
            Self::SaturationPressure => (273.15, 647.096),
            Self::SaturationTemperature => (0.000_611_212, 22.064),
        }
    }
}

pub(super) fn unary<T: Float>(
    input: &[T],
    output: &mut [Result<T, Error>],
    scalar: fn(T) -> Result<T, Error>,
    op: Op,
) -> Result<(), BatchError> {
    if input.len() != output.len() {
        return Err(BatchError::LengthMismatch {
            input: input.len(),
            output: output.len(),
        });
    }
    let mut lanes = [Ok(T::from_f64(0.0)); 64];
    for (src, dst) in input.chunks(64).zip(output.chunks_mut(64)) {
        fill(src, &mut lanes, scalar, op);
        for (slot, &value) in dst.iter_mut().zip(&lanes) {
            *slot = value;
        }
    }
    Ok(())
}

#[cfg(not(feature = "simd"))]
fn fill<T: Float>(
    src: &[T],
    lanes: &mut [Result<T, Error>; 64],
    scalar: fn(T) -> Result<T, Error>,
    _op: Op,
) {
    for (slot, &value) in lanes.iter_mut().zip(src) {
        *slot = scalar(value);
    }
}

#[cfg(feature = "simd")]
fn fill<T: Float>(
    src: &[T],
    lanes: &mut [Result<T, Error>; 64],
    scalar: fn(T) -> Result<T, Error>,
    op: Op,
) {
    let (lo, hi) = op.range();
    for (group, slots) in src.chunks(4).zip(lanes.chunks_mut(4)) {
        let mut x = [1.0_f64; 4];
        for (dst, &value) in x.iter_mut().zip(group) {
            *dst = value.to_f64();
        }
        // A short rest of a chunk goes to the scalar kernel.
        let raw = if group.len() == 4 {
            crate::simd::eval4(op.simd(), x)
        } else {
            None
        };
        for (i, (slot, &value)) in slots.iter_mut().zip(group).enumerate() {
            // A lane in range takes the vector result; any other lane takes the scalar error.
            let in_range = crate::error::check("x", value, lo, hi, false, "").is_ok();
            *slot = match raw.and_then(|r| r.get(i).copied()) {
                Some(r) if in_range => crate::error::value(r),
                _ => scalar(value),
            };
        }
    }
}
