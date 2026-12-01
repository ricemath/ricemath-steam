//! The thermal conductivity of water and steam (IAPWS 2011 release) without the critical
//! enhancement.
//!
//! Status: planned. Row `THERMAL-CONDUCTIVITY-BACKGROUND` writes this module and its test file
//! `tests/conductivity.rs`, and sets `status: implemented` in `spec/conductivity.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes). Units of IF97: p in `MPa`, t in K, rho in kg/m^3 (see `crate::State`).
//!
//! ```text
//! pub fn thermal_conductivity_background<T: Float>(rho: T, t: T) -> Result<T, Error>
//! ```
//!
//! The result is in W/(m K): `lambda0 * lambda1` of the release. The critical enhancement `lambda2`
//! is not in release 0.1 (it needs the derivatives of the density with respect to the pressure);
//! near the critical point the true conductivity is larger. The name says so.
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
//! den  = Horner of the 5 coefficients L0 in rinv, from the last one down
//! zero = sqrt(tb) / den                                          // sqrt = libm::sqrt
//! s    = Horner in dt over the rows i = 4 down to 0 of
//!        (Horner in dm over the columns j = 5 down to 0 of L1[i][j])
//! result = 1e-3 * zero * exp(d * s)                            // exp = libm::exp
//! ```
//!
//! (Horner from the last coefficient with the zero entries included gives the same bits as the
//! sparse sum.)
//!
//! ```text
//! L0 = [2.443_221e-3, 1.323_095e-2, 6.770_357e-3, -3.454_586e-3, 4.096_266e-4]
//! L1 (5 rows i, 6 columns j) = [
//! [1.603_973_57, -0.646_013_523, 0.111_443_906, 0.102_997_357, -0.050_412_363_4, 0.006_098_592_58],
//! [2.337_718_42, -2.788_437_78, 1.536_161_67, -0.463_045_512, 0.083_282_701_9, -0.007_192_012_45],
//! [2.196_505_29, -4.545_807_85, 3.557_772_44, -1.409_449_78, 0.275_418_278, -0.020_593_881_6],
//! [-1.210_513_78, 1.608_129_89, -0.621_178_141, 0.071_637_322_4, 0.0, 0.0],
//! [-2.720_337_0, 4.575_863_31, -3.183_692_45, 1.116_834_8, -0.192_683_05, 0.012_913_842],
//! ]
//! ```
