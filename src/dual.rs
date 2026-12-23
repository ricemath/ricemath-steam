//! Forward-mode numbers with `N` partial derivatives (crate-internal, `f64`).
//!
//! The `_u` functions of the state selectors use it to get exact derivatives of the
//! formulas of the plain functions. A comparison never uses it: branches are chosen on values.

use core::ops::{Add, Div, Mul, Neg, Sub};

/// A value with its partial derivatives for the `N` inputs.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Dual<const N: usize> {
    /// The value.
    pub(crate) v: f64,
    /// The partial derivatives.
    pub(crate) d: [f64; N],
}

impl<const N: usize> Dual<N> {
    /// A constant.
    pub(crate) fn c(v: f64) -> Self {
        Self { v, d: [0.0; N] }
    }

    /// The input number `i` with value `v` (derivative 1 for itself).
    pub(crate) fn var(v: f64, i: usize) -> Self {
        let mut d = [0.0; N];
        if let Some(x) = d.get_mut(i) {
            *x = 1.0;
        }
        Self { v, d }
    }

    /// Chain rule: a function with value `v` and derivatives `(f1, f2)` of two numbers.
    pub(crate) fn chain2(v: f64, f1: f64, x: Self, f2: f64, y: Self) -> Self {
        let mut d = [0.0; N];
        for ((o, a), b) in d.iter_mut().zip(x.d).zip(y.d) {
            *o = f1 * a + f2 * b;
        }
        Self { v, d }
    }

    /// The square root (the caller keeps `v > 0`).
    pub(crate) fn sqrt(self) -> Self {
        let r = libm::sqrt(self.v);
        let mut d = self.d;
        for x in &mut d {
            *x /= 2.0 * r;
        }
        Self { v: r, d }
    }
}

impl<const N: usize> Add for Dual<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        let mut d = self.d;
        for (x, y) in d.iter_mut().zip(o.d) {
            *x += y;
        }
        Self { v: self.v + o.v, d }
    }
}

impl<const N: usize> Sub for Dual<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        let mut d = self.d;
        for (x, y) in d.iter_mut().zip(o.d) {
            *x -= y;
        }
        Self { v: self.v - o.v, d }
    }
}

impl<const N: usize> Neg for Dual<N> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::c(0.0) - self
    }
}

impl<const N: usize> Mul for Dual<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        let mut d = [0.0; N];
        for ((r, a), b) in d.iter_mut().zip(self.d).zip(o.d) {
            *r = a * o.v + self.v * b;
        }
        Self { v: self.v * o.v, d }
    }
}

impl<const N: usize> Div for Dual<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        let mut d = [0.0; N];
        for ((r, a), b) in d.iter_mut().zip(self.d).zip(o.d) {
            *r = (a - q * b) / o.v;
        }
        Self { v: q, d }
    }
}
