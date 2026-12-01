//! The boundary between regions 2 and 3 of IAPWS-IF97 (the B23 equation).
//!
//! Status: planned. Row `B23-BOUNDARY` writes this module and its test file `tests/b23.rs`, and
//! sets `status: implemented` in `spec/b23.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes). Units of IF97: p in `MPa`, t in K, rho in kg/m^3 (see `crate::State`).
//!
//! ```text
//! pub fn b23_pressure<T: Float>(t: T) -> Result<T, Error>
//! pub fn b23_temperature<T: Float>(p: T) -> Result<T, Error>
//! ```
//!
//! Input rules (checked first, in the order of the signature, with `crate::error::check(name, v,
//! lo, hi, zero_ok, range_text)`, which takes the argument in `T`, rounds the bounds to `T` and
//! returns the `f64` value): `b23_pressure`: `t` 623.15 <= t <= 863.15; `b23_temperature`: `p`
//! 16.5291643 <= p <= 100. Results go through `crate::state::from_gibbs` or `crate::error::value`
//! (NaN or infinite gives `Error::NoValue`).
//!
//! Compute in `f64` (convert each argument with `to_f64`) and round the results to `T` only at the
//! end (design point G2 of `PLAN.md`). Keep the order of operations below: the tolerance factors of
//! the fixture rows were measured for it with a float mirror (`tools/oracle/mirror.py`).
//!
//! ```text
//! b23_pressure:    p = (n3 * t + n2) * t + n1
//! b23_temperature: t = n4 + sqrt((p - n5) / n3)                 // sqrt = libm::sqrt
//! n1 = 0.348_051_856_289_69e3   n2 = -0.116_718_598_799_75e1   n3 = 0.101_929_700_393_26e-2
//! n4 = 0.572_544_598_627_46e3   n5 = 0.139_188_397_788_70e2
//! ```
//!
//! Write the pressure as `pub(crate) fn pressure(t: f64) -> f64` (no checks) and let `b23_pressure`
//! check `t` and call it (the row of `src/select.rs` calls `pressure`). The two equations are
//! inverses only to the rounding of the coefficients (about 1e-10).
