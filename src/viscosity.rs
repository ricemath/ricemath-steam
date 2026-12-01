//! The viscosity of water and steam (IAPWS 2008 release, for industrial use: mu2 = 1).
//!
//! Status: planned. Row `VISCOSITY-IAPWS-2008` writes this module and its test file
//! `tests/viscosity.rs`, and sets `status: implemented` in `spec/viscosity.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes). Units of IF97: p in `MPa`, t in K, rho in kg/m^3 (see `crate::State`).
//!
//! ```text
//! pub fn viscosity<T: Float>(rho: T, t: T) -> Result<T, Error>
//! ```
//!
//! The result is in Pa s. The critical enhancement `mu2` is 1 (the industrial form of the release);
//! the validity of a `(rho, t)` pair is the caller's matter.
//!
//! Input rules (checked first, in the order of the signature, with `crate::error::check(name, v,
//! lo, hi, zero_ok, range_text)`, which takes the argument in `T`, rounds the bounds to `T` and
//! returns the `f64` value): `rho`: finite and >= 0 (`zero_ok = true`); `t`: 273.15 <= t <=
//! 1173.15. Results go through `crate::state::from_gibbs` or `crate::error::value` (NaN or infinite
//! gives `Error::NoValue`).
//!
//! Compute in `f64` (convert each argument with `to_f64`) and round the results to `T` only at the
//! end (design point G2 of `PLAN.md`). Keep the order of operations below: the tolerance factors of
//! the fixture rows were measured for it with a float mirror (`tools/oracle/mirror.py`).
//!
//! ```text
//! tb = t / 647.096;  rinv = 647.096 / t;  dt = (647.096 - t) / t;  d = rho / 322.0;  dm = d - 1.0
//! den  = Horner of the 4 coefficients H0 in rinv, from the last one down
//! zero = sqrt(tb) / den                                          // sqrt = libm::sqrt
//! s    = Horner in dt over the rows i = 5 down to 0 of
//!        (Horner in dm over the columns j = 6 down to 0 of H1[i][j])
//! result = 1e-4 * zero * exp(d * s)                            // exp = libm::exp
//! ```
//!
//! (Horner from the last coefficient with the zero entries included gives the same bits as the
//! sparse sum.)
//!
//! ```text
//! H0 = [1.677_52, 2.204_62, 0.636_656_4, -0.241_605]
//! H1 (6 rows i, 7 columns j) = [
//! [5.200_94e-1, 2.225_31e-1, -2.813_78e-1, 1.619_13e-1, -3.253_72e-2, 0.0, 0.0],
//! [8.508_95e-2, 9.991_15e-1, -9.068_51e-1, 2.573_99e-1, 0.0, 0.0, 0.0],
//! [-1.083_74, 1.887_97, -7.724_79e-1, 0.0, 0.0, 0.0, 0.0],
//! [-2.895_55e-1, 1.266_13, -4.898_37e-1, 0.0, 6.984_52e-2, 0.0, -4.356_73e-3],
//! [0.0, 0.0, -2.570_40e-1, 0.0, 0.0, 8.721_02e-3, 0.0],
//! [0.0, 1.205_73e-1, 0.0, 0.0, 0.0, 0.0, -5.932_64e-4],
//! ]
//! ```
