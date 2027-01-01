//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! The plain functions do not use this module. A `_u` function takes one [`Measured`] number
//! for each real input, in the order of the plain function, and returns an [`Uncertain`] result.
//! The value has the same bits as the plain result. The standard deviation is
//! `sqrt(sum g[i] g[j] u[i] u[j] r[i][j])` with the partial derivatives `g`. The original forms use analytic derivatives;
//! [`crate::uncertain_rest`] uses checked numerical slopes.
//!
//! The types `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are shared
//! by the ricemath libraries: they are the types of `ricemath_core::measured`, re-exported here.

use core::fmt;

use num_core::measured::UncertainError as CoreUncertainError;

use crate::error::Error;
use crate::float::Float;

pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

/// Why an uncertain call gave no result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The input, or an empty text.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gives this error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

impl From<CoreUncertainError> for UncertainError {
    fn from(e: CoreUncertainError) -> Self {
        match e {
            CoreUncertainError::BadStdDev { input } => Self::BadStdDev { input },
            CoreUncertainError::BadCorrelation { reason } => Self::BadCorrelation { reason },
            CoreUncertainError::Unavailable(u) => Self::Unavailable(u),
            // The shared enum can grow; a new case has no local text, so it reads as a bad std_dev.
            _ => Self::BadStdDev { input: "" },
        }
    }
}

/// The result of a `_propagate` function with one output.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The full partial derivative for each input, also of an exact input.
    pub gradient: [T; N],
}

/// Element `(i, j)` of a matrix, or 0 outside it (the callers stay inside).
fn at<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i).and_then(|row| row.get(j)).copied().unwrap_or(0.0)
}

/// Checks the standard deviations and the optional correlation matrix.
pub(crate) fn check_inputs<const N: usize>(
    std_dev: &[f64; N],
    names: &[&'static str; N],
    corr: Option<&[[f64; N]; N]>,
) -> Result<(), UncertainError> {
    for (s, name) in std_dev.iter().zip(names) {
        if !(s.is_finite() && *s >= 0.0) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    let Some(r) = corr else { return Ok(()) };
    for i in 0..N {
        if (at(r, i, i) - 1.0).abs() > 0.0 {
            return Err(UncertainError::BadCorrelation {
                reason: "has a diagonal other than 1",
            });
        }
        for j in 0..i {
            let (a, b) = (at(r, i, j), at(r, j, i));
            if !(a.is_finite() && b.is_finite()) || (a - b).abs() > 0.0 || a.abs() > 1.0 {
                return Err(UncertainError::BadCorrelation {
                    reason: "is not symmetric with entries in -1..1",
                });
            }
        }
    }
    // Positive semidefinite: Cholesky with a small tolerance (N is small).
    let mut l = [[0.0_f64; N]; N];
    for i in 0..N {
        for j in 0..=i {
            let mut s = at(r, i, j);
            for k in 0..j {
                s -= at(&l, i, k) * at(&l, j, k);
            }
            let d = at(&l, j, j);
            let cell = if i == j {
                if s < -1e-12 {
                    return Err(UncertainError::BadCorrelation {
                        reason: "is not positive semidefinite",
                    });
                }
                if s > 0.0 { libm::sqrt(s) } else { 0.0 }
            } else if d > 1e-12 {
                s / d
            } else if s.abs() > 1e-9 {
                return Err(UncertainError::BadCorrelation {
                    reason: "is not positive semidefinite",
                });
            } else {
                0.0
            };
            if let Some(c) = l.get_mut(i).and_then(|row| row.get_mut(j)) {
                *c = cell;
            }
        }
    }
    Ok(())
}

/// The standard deviation `sqrt(sum g[i] g[j] u[i] u[j] r[i][j])`, in `f64`.
pub(crate) fn std_dev_of<const N: usize>(
    grad: &[f64; N],
    std_dev: &[f64; N],
    corr: Option<&[[f64; N]; N]>,
) -> f64 {
    let mut a = [0.0_f64; N];
    for ((o, g), u) in a.iter_mut().zip(grad).zip(std_dev) {
        *o = g * u;
    }
    let mut v = 0.0;
    for (i, ai) in a.iter().enumerate() {
        v += ai * ai;
        if let Some(r) = corr {
            for (j, aj) in a.iter().enumerate().take(i) {
                v += 2.0 * ai * aj * at(r, i, j);
            }
        }
    }
    if v > 0.0 { libm::sqrt(v) } else { 0.0 }
}

/// The first input whose value plus or minus 2 standard deviations leaves its range.
pub(crate) fn near_limit(
    name: &'static str,
    value: f64,
    std_dev: f64,
    lo: f64,
    hi: f64,
) -> Option<Warning> {
    if value - 2.0 * std_dev < lo || value + 2.0 * std_dev > hi {
        Some(Warning {
            kind: WarningKind::NearLimit,
            input: name,
        })
    } else {
        None
    }
}

/// Builds the one-output result for the type `T`.
pub(crate) fn finish<T: Float, const N: usize>(
    value: T,
    grad: [f64; N],
    std_dev: &[f64; N],
    corr: Option<&[[f64; N]; N]>,
    warning: Option<Warning>,
) -> Propagated<T, N> {
    let mut g = [T::from_f64(0.0); N];
    for (o, v) in g.iter_mut().zip(grad) {
        *o = T::from_f64(v);
    }
    Propagated {
        output: Uncertain {
            value,
            std_dev: T::from_f64(std_dev_of(&grad, std_dev, corr)),
            warning,
        },
        gradient: g,
    }
}
