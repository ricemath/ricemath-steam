//! Exact inputs for the generated C number forms.
use crate::{Fault, RM_STEAM_INVALID_INPUT, RM_STEAM_NULL_POINTER, RmSteamErrorDetail, finish};
use ricemath_steam::ExactNumber;

/// An exact signed ratio. A zero denominator is invalid.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// Signed numerator.
    pub num: i64,
    /// Signed denominator.
    pub den: i64,
}

impl RmRatio {
    fn real(self) -> Option<f64> {
        let num = i128::from(self.num);
        let den = i128::from(self.den);
        if den == 0 {
            None
        } else if num % den == 0 {
            let integer = num / den;
            if let Ok(signed) = i64::try_from(integer) {
                signed.to_f64()
            } else {
                u64::try_from(integer).ok().and_then(ExactNumber::to_f64)
            }
        } else {
            (self.num, self.den).to_f64()
        }
    }
}

// SAFETY contract: the exported caller guarantees valid, aligned, non-overlapping pointers.
unsafe fn converted<V, const N: usize>(
    values: [(RmRatio, &'static str, i32); N],
    out: *mut V,
    detail: *mut RmSteamErrorDetail,
    out_position: i32,
    call: impl FnOnce([f64; N]) -> i32,
) -> i32 {
    let error = if out.is_null() {
        Some(Fault {
            code: RM_STEAM_NULL_POINTER + 256 * (out_position + 1),
            field: "out",
            reason: "the pointer is null",
        })
    } else {
        None
    };
    if let Some(error) = error {
        // SAFETY: detail follows the exported caller's contract.
        return unsafe { finish(Err(error), detail) };
    }
    let mut reals = [0.0; N];
    for (slot, (value, field, position)) in reals.iter_mut().zip(values) {
        let Some(real) = value.real() else {
            let error = Fault {
                code: RM_STEAM_INVALID_INPUT + 256 * (position + 1),
                field,
                reason: "zero denominator or an integer that f64 cannot hold exactly",
            };
            // SAFETY: detail follows the exported caller's contract.
            return unsafe { finish(Err(error), detail) };
        };
        *slot = real;
    }
    call(reals)
}

include!("generated_numbers.rs");
