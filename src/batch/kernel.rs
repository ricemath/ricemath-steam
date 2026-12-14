//! Scalar kernels. Preserve the scalar operation order and rounding in every lane.

use super::BatchError;
use crate::{Error, Float};

pub(super) fn unary<T: Float>(
    input: &[T],
    output: &mut [Result<T, Error>],
    scalar: fn(T) -> Result<T, Error>,
) -> Result<(), BatchError> {
    if input.len() != output.len() {
        return Err(BatchError::LengthMismatch {
            input: input.len(),
            output: output.len(),
        });
    }
    let mut lanes = [Err(Error::NoValue {
        reason: "unused lane",
    }); 64];
    for (src, dst) in input.chunks(64).zip(output.chunks_mut(64)) {
        for (slot, &value) in lanes.iter_mut().zip(src) {
            *slot = scalar(value);
        }
        for (slot, &value) in dst.iter_mut().zip(&lanes) {
            *slot = value;
        }
    }
    Ok(())
}
