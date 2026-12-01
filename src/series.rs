//! The term sums of the IAPWS equations and their derivatives (crate-internal, `f64`).
//!
//! Design point G4 (`PLAN.md`). A table is a slice of terms `(i, j, n)` for `n x^i y^j`,
//! sorted by `i` (the order of the release tables). [`series`] gives the sum and its first
//! and second derivatives by Horner's rule in `x` over the groups of equal `i`, and by plain
//! sums in `y` inside a group. `tools/oracle/mirror.py` follows this order of operations;
//! the tolerance factors of the fixtures were measured with it.

/// One term `n x^i y^j` of a table: `(i, j, n)`.
pub(crate) type Term = (i32, i32, f64);

/// A sum `f(x, y)` and its derivatives.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Derivs {
    /// `f`.
    pub(crate) f: f64,
    /// `df/dx`.
    pub(crate) fx: f64,
    /// `d2f/dx2`.
    pub(crate) fxx: f64,
    /// `df/dy`.
    pub(crate) fy: f64,
    /// `d2f/dy2`.
    pub(crate) fyy: f64,
    /// `d2f/dxdy`.
    pub(crate) fxy: f64,
}

/// `x` to the integer power `n` by binary exponentiation (`1 / x^|n|` for `n < 0`).
pub(crate) fn powi(x: f64, n: i32) -> f64 {
    let mut base = x;
    let mut e = n.unsigned_abs();
    let mut acc = 1.0;
    while e > 0 {
        if e & 1 == 1 {
            acc *= base;
        }
        base *= base;
        e >>= 1;
    }
    if n < 0 { 1.0 / acc } else { acc }
}

/// The sums `n y^j`, `n j y^(j-1)` and `n j (j-1) y^(j-2)` over the terms, in their order (a
/// term with `j = 0` adds nothing to the second and third sum, `j = 1` nothing to the third).
pub(crate) fn sums(terms: &[Term], y: f64) -> (f64, f64, f64) {
    let (mut s0, mut s1, mut s2) = (0.0, 0.0, 0.0);
    for &(_, j, n) in terms {
        s0 += n * powi(y, j);
        if j != 0 {
            s1 += n * f64::from(j) * powi(y, j - 1);
            if j != 1 {
                s2 += n * f64::from(j * (j - 1)) * powi(y, j - 2);
            }
        }
    }
    (s0, s1, s2)
}

/// The sum `f = sum n x^i y^j` of a table sorted by `i`, and its derivatives.
///
/// Horner's rule in `x`: the groups of equal `i` from the largest `i` down; before a group is
/// added, the six accumulators are multiplied by `x^(i_prev - i)`. At the end the
/// accumulators of `f`, `f_y`, `f_yy` are multiplied by `x^i_min`, those of `f_x`, `f_xy` by
/// `x^(i_min - 1)` and that of `f_xx` by `x^(i_min - 2)`.
pub(crate) fn series(table: &[Term], x: f64, y: f64) -> Derivs {
    let (mut a0, mut a1, mut a2, mut b0, mut b1, mut c0) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let mut prev: Option<i32> = None;
    for group in table.chunk_by(|p, q| p.0 == q.0).rev() {
        let i = group.first().map_or(0, |t| t.0);
        let (s0, s1, s2) = sums(group, y);
        if let Some(p) = prev {
            let k = powi(x, p - i);
            a0 *= k;
            a1 *= k;
            a2 *= k;
            b0 *= k;
            b1 *= k;
            c0 *= k;
        }
        let fi = f64::from(i);
        a0 += s0;
        b0 += s1;
        c0 += s2;
        a1 += fi * s0;
        b1 += fi * s1;
        a2 += f64::from(i * (i - 1)) * s0;
        prev = Some(i);
    }
    let lo = prev.unwrap_or(0);
    let (p0, p1, p2) = (powi(x, lo), powi(x, lo - 1), powi(x, lo - 2));
    Derivs {
        f: a0 * p0,
        fx: a1 * p1,
        fxx: a2 * p2,
        fy: b0 * p0,
        fyy: c0 * p0,
        fxy: b1 * p1,
    }
}

#[cfg(test)]
mod tests {
    use super::{Term, powi, series, sums};

    #[test]
    fn integer_powers() {
        assert_eq!(powi(2.0, 10).to_bits(), 1024.0_f64.to_bits());
        assert_eq!(powi(2.0, -3).to_bits(), 0.125_f64.to_bits());
        assert_eq!(powi(7.5, 0).to_bits(), 1.0_f64.to_bits());
        assert_eq!(powi(-3.0, 3).to_bits(), (-27.0_f64).to_bits());
    }

    #[test]
    fn sums_and_derivatives_of_a_small_table() {
        // f = 2 + 3 x y^2 + 5 x^3 y^-1 at (x, y) = (2, 4): exact in binary.
        let table: [Term; 3] = [(0, 0, 2.0), (1, 2, 3.0), (3, -1, 5.0)];
        let d = series(&table, 2.0, 4.0);
        assert_eq!(d.f.to_bits(), (2.0_f64 + 96.0 + 10.0).to_bits());
        assert_eq!(d.fx.to_bits(), (48.0_f64 + 15.0).to_bits());
        assert_eq!(d.fxx.to_bits(), 15.0_f64.to_bits());
        assert_eq!(d.fy.to_bits(), (48.0_f64 - 2.5).to_bits());
        assert_eq!(d.fyy.to_bits(), (12.0_f64 + 1.25).to_bits());
        assert_eq!(d.fxy.to_bits(), (24.0_f64 - 3.75).to_bits());
        let (s0, s1, s2) = sums(&table[..1], 3.0);
        assert_eq!(
            (s0.to_bits(), s1.to_bits(), s2.to_bits()),
            (2.0_f64.to_bits(), 0, 0)
        );
    }
}
