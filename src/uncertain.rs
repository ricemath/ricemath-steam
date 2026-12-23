//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! The plain functions do not use this module. A `_u` function takes one [`Measured`] number
//! for each real input, in the order of the plain function, and returns an [`Uncertain`] result.
//! The value has the same bits as the plain result. The standard deviation is
//! `sqrt(sum g[i] g[j] u[i] u[j] r[i][j])` with the exact partial derivatives `g`.

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// One measured number: a value and its standard deviation (same unit as the value).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A measured number; `std_dev` must be finite and not negative.
    ///
    /// The value is not checked here: the function that receives it checks the range.
    ///
    /// # Usage
    ///
    /// Build one input of a `_u` call; use [`Measured::exact`] for a number without uncertainty.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # See also
    ///
    /// [`Measured::exact`] makes an input with `std_dev` 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_steam::uncertain::Measured;
    /// let m = Measured::new(700.0_f64, 0.5)?;
    /// assert_eq!(m.std_dev(), 0.5);
    /// assert!(Measured::new(700.0_f64, -1.0).is_err());
    /// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
    /// ```
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        let s = std_dev.to_f64();
        if s.is_finite() && s >= 0.0 {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number: the standard deviation is 0.
    ///
    /// # Usage
    ///
    /// An exact number: the standard deviation is 0.
    ///
    /// # See also
    ///
    /// [`Measured::new`] makes a checked measured number.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_steam::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.0_f64).std_dev(), 0.0);
    /// ```
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::from_f64(0.0),
        }
    }

    /// The value.
    ///
    /// # Usage
    ///
    /// The value.
    ///
    /// # See also
    ///
    /// [`Measured::new`] makes a checked measured number.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_steam::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.0_f64).value(), 1.0);
    /// ```
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// The standard deviation.
    ///
    /// # See also
    ///
    /// [`Measured::new`] makes a checked measured number.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_steam::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.0_f64).std_dev(), 0.0);
    /// ```
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value, plus or minus 2 standard deviations, leaves the range of an input,
    /// or is near a corner of the formula.
    NearLimit,
}

/// A warning that names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with its standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value; the same bits as the plain result.
    pub value: T,
    /// The standard deviation, in the unit of the value.
    pub std_dev: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// One output of a function with more outputs that has no correct standard deviation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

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
