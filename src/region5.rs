//! Region 5 of IAPWS-IF97: steam at high temperature (1073.15 K to 2273.15 K).
//!
//! Status: planned. Row `REGION-5-HIGH-TEMPERATURE` writes this module and its test file
//! `tests/region5.rs`, and sets `status: implemented` in `spec/region5.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes). Units of IF97: p in `MPa`, t in K, rho in kg/m^3 (see `crate::State`).
//!
//! ```text
//! pub fn region5<T: Float>(p: T, t: T) -> Result<State<T>, Error>
//! ```
//!
//! Input rules (checked first, in the order of the signature, with `crate::error::check(name, v,
//! lo, hi, zero_ok, range_text)`, which takes the argument in `T`, rounds the bounds to `T` and
//! returns the `f64` value): `p`: 0 < p <= 50; `t`: 1073.15 <= t <= 2273.15. Results go through
//! `crate::state::from_gibbs` or `crate::error::value` (NaN or infinite gives `Error::NoValue`).
//!
//! Compute in `f64` (convert each argument with `to_f64`) and round the results to `T` only at the
//! end (design point G2 of `PLAN.md`). Keep the order of operations below: the tolerance factors of
//! the fixture rows were measured for it with a float mirror (`tools/oracle/mirror.py`).
//!
//! Region 5 has the form of region 2 with `tau = 1000.0 / t` and no shift of `tau` in the residual
//! part (the 2007 revision of the release):
//!
//! ```text
//! pi = p / 1.0;  tau = 1000.0 / t
//! d = crate::series::series(&RESIDUAL, pi, tau)
//! (i0, i1, i2) = crate::series::sums(&IDEAL, tau)
//! g = (ln(pi) + i0 + d.f,  1.0 / pi + d.fx,  d.fxx - 1.0 / (pi * pi),
//!      i1 + d.fy,  i2 + d.fyy,  d.fxy)
//! state = crate::state::from_gibbs(p, t, pi, tau, g)
//! ```
//!
//! Write the computation as `pub(crate) fn eval<T: Float>(p: f64, t: f64) -> Result<State<T>,
//! Error>` (no checks), and let `region5` check its arguments and call it, as `src/region1.rs` does
//! (the row of `src/select.rs` calls `eval`).
//!
//! The ideal-gas part `(J, n)`, as terms `(0, J, n)` (6 terms):
//!
//! ```text
//! (0, -0.131_799_836_742_01e2),
//! (1, 0.685_408_416_344_34e1),
//! (-3, -0.248_051_489_334_66e-1),
//! (-2, 0.369_015_349_803_33),
//! (-1, -0.311_613_182_139_25e1),
//! (2, -0.329_616_265_389_17),
//! ```
//!
//! The residual part `(I, J, n)` (6 terms):
//!
//! ```text
//! (1, 1, 0.157_364_048_552_59e-2),
//! (1, 2, 0.901_537_616_739_44e-3),
//! (1, 3, -0.502_700_776_776_48e-2),
//! (2, 3, 0.224_400_374_094_85e-5),
//! (2, 9, -0.411_632_754_534_71e-5),
//! (3, 7, 0.379_194_548_229_55e-7),
//! ```
