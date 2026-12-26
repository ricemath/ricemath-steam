//! The float trait of the crate: the argument and result types `f32` and `f64`.
//!
//! Design point G2 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function converts its arguments to `f64` (exact), computes in `f64` with `libm`,
//! and rounds the result to the type. The IF97 term sums span magnitudes from about 1e-52 to
//! 1e48 before they cancel, which is outside the range of `f32`.

use core::fmt::{Debug, Display};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    num_core::measured::MeasuredFloat + Copy + Debug + Display + PartialOrd + private::Sealed
{
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v` (round to nearest, ties to even).
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    #[must_use]
    fn to_f64(self) -> f64;
}

impl Float for f32 {
    const EPSILON: Self = f32::EPSILON;
    const MANTISSA_DIGITS: u32 = f32::MANTISSA_DIGITS;

    #[inline]
    fn from_f64(v: f64) -> Self {
        // Round the binary significand directly so the intentional narrowing needs no cast.
        let bits = v.to_bits();
        let sign = (bits >> 32) & 0x8000_0000;
        let exponent = (bits >> 52) & 0x7ff;
        let fraction = bits & 0x000f_ffff_ffff_ffff;
        let magnitude = if exponent == 0x7ff {
            // Preserve the retained payload bits and quiet signaling NaNs.
            0x7f80_0000
                | if fraction == 0 {
                    0
                } else {
                    (fraction >> 29) | 0x0040_0000
                }
        } else if exponent >= 1151 {
            0x7f80_0000
        } else if exponent < 873 {
            0
        } else {
            // Normal results discard 29 bits. Subnormals discard additional bits;
            // exponent 873 includes the tie between zero and the least subnormal.
            let (shift, exponent_bits) = if exponent >= 897 {
                (29, (exponent - 897) << 23)
            } else {
                (926 - exponent, 0)
            };
            let significand = (1_u64 << 52) | fraction;
            let retained = significand >> shift;
            let remainder = significand & ((1_u64 << shift) - 1);
            let halfway = 1_u64 << (shift - 1);
            let round_up = remainder > halfway || (remainder == halfway && retained & 1 != 0);
            // Carry propagates into the exponent, including overflow to infinity.
            exponent_bits + retained + u64::from(round_up)
        };
        let [_, _, _, _, a, b, c, d] = (sign | magnitude).to_be_bytes();
        Self::from_bits(u32::from_be_bytes([a, b, c, d]))
    }
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
}

impl Float for f64 {
    const EPSILON: Self = f64::EPSILON;
    const MANTISSA_DIGITS: u32 = f64::MANTISSA_DIGITS;

    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    }
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn conversions_and_constants() {
        assert_eq!(<f32 as Float>::from_f64(0.1).to_bits(), 0.1_f32.to_bits());
        assert_eq!(<f64 as Float>::from_f64(0.1).to_bits(), 0.1_f64.to_bits());
        assert_eq!(0.5_f32.to_f64().to_bits(), 0.5_f64.to_bits());
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(<f32 as Float>::EPSILON.to_bits(), f32::EPSILON.to_bits());
        assert_eq!(<f64 as Float>::EPSILON.to_bits(), f64::EPSILON.to_bits());
    }
}
