//! The error type of every function, and the shared input and result checks.
//!
//! Design point G3 (`PLAN.md`). The checks are crate-internal: a function checks its
//! arguments first, in the order of its signature, and computes nothing before they pass.
//! A check works on the `f64` value of the argument (exact for `f32`) and the `f64` value of
//! the decimal bound.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is not valid: NaN, infinite, or not greater than 0 (a density of a
    /// transport property: less than 0).
    InvalidInput {
        /// The name of the argument, as in the signature (`"p"`, `"t"`, `"rho"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// An argument is valid but outside the range of the equation (for example a
    /// temperature above 623.15 K for region 1).
    OutOfRange {
        /// The name of the argument, as in the signature.
        name: &'static str,
        /// The range.
        reason: &'static str,
    },
    /// The arguments are valid, but the result is not a finite value of the type (for
    /// example the speed of sound of a state that is not stable).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::OutOfRange { name, reason } => write!(f, "out of range {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// Checks the argument `v` and returns its `f64` value: finite and greater than 0, else
/// [`Error::InvalidInput`] (with `zero_ok`, 0 is valid too); then `lo <= v <= hi` with the
/// bounds rounded to the type `T` (an `f32` argument equal to the `f32` value of a bound is
/// inside the range), else [`Error::OutOfRange`] with the text `range`.
pub(crate) fn check<T: Float>(
    name: &'static str,
    v: T,
    lo: f64,
    hi: f64,
    zero_ok: bool,
    range: &'static str,
) -> Result<f64, Error> {
    let v = v.to_f64();
    let bad = if zero_ok { v < 0.0 } else { v <= 0.0 };
    if !v.is_finite() || bad {
        return Err(Error::InvalidInput {
            name,
            reason: if zero_ok {
                "must be finite and at least 0"
            } else {
                "must be finite and greater than 0"
            },
        });
    }
    if v < T::from_f64(lo).to_f64() || v > T::from_f64(hi).to_f64() {
        return Err(Error::OutOfRange {
            name,
            reason: range,
        });
    }
    Ok(v)
}

/// Returns `v` rounded to the type when the rounded value is finite, else
/// [`Error::NoValue`].
pub(crate) fn value<T: Float>(v: f64) -> Result<T, Error> {
    let r = T::from_f64(v);
    if r.to_f64().is_finite() {
        Ok(r)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check, value};

    #[test]
    fn checks() {
        assert_eq!(check("p", 2.5_f64, 0.0, 100.0, false, "r"), Ok(2.5));
        assert_eq!(
            check("t", 273.15_f32, 273.15, 300.0, false, "r"),
            Ok(273.15_f32.into())
        );
        assert!(check("t", 273.15_f64, 273.15, 300.0, false, "r").is_ok());
        assert!(matches!(
            check("p", 0.0_f64, 0.0, 100.0, false, "r"),
            Err(Error::InvalidInput { name: "p", .. })
        ));
        assert_eq!(check("rho", 0.0_f64, 0.0, 10.0, true, "r"), Ok(0.0));
        assert!(matches!(
            check("rho", -1.0_f64, 0.0, 10.0, true, "r"),
            Err(Error::InvalidInput { name: "rho", .. })
        ));
        assert!(check("t", f64::NAN, 1.0, 2.0, false, "r").is_err());
        assert!(matches!(
            check("t", 3.0_f64, 1.0, 2.0, false, "r"),
            Err(Error::OutOfRange { name: "t", .. })
        ));
        assert!(matches!(
            check("t", 0.5_f64, 1.0, 2.0, false, "r"),
            Err(Error::OutOfRange { name: "t", .. })
        ));
        assert_eq!(value::<f64>(0.5), Ok(0.5));
        assert!(matches!(value::<f32>(1e300), Err(Error::NoValue { .. })));
        assert!(value::<f64>(f64::NAN).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "p",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input p: r");
        let o = Error::OutOfRange {
            name: "t",
            reason: "r",
        };
        assert_eq!(o.to_string(), "out of range t: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
