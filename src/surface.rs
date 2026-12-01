//! The surface tension of water against its vapor (IAPWS release on surface tension).
//!
//! Status: planned. Row `SURFACE-TENSION` writes this module and its test file `tests/surface.rs`,
//! and sets `status: implemented` in `spec/surface.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes). Units of IF97: p in `MPa`, t in K, rho in kg/m^3 (see `crate::State`).
//!
//! ```text
//! pub fn surface_tension<T: Float>(t: T) -> Result<T, Error>
//! ```
//!
//! The result is in N/m.
//!
//! Input rules (checked first, in the order of the signature, with `crate::error::check(name, v,
//! lo, hi, zero_ok, range_text)`, which takes the argument in `T`, rounds the bounds to `T` and
//! returns the `f64` value): `t`: 273.15 <= t <= 647.096. Results go through
//! `crate::state::from_gibbs` or `crate::error::value` (NaN or infinite gives `Error::NoValue`).
//!
//! Compute in `f64` (convert each argument with `to_f64`) and round the results to `T` only at the
//! end (design point G2 of `PLAN.md`). Keep the order of operations below: the tolerance factors of
//! the fixture rows were measured for it with a float mirror (`tools/oracle/mirror.py`).
//!
//! ```text
//! tau = (647.096 - t) / 647.096           // not 1 - t / 647.096 (exact difference near Tc)
//! if tau <= 0: sigma = 0 exactly
//! else: sigma = 0.2358 * pow(tau, 1.256) * (1.0 - 0.625 * tau)     // pow = libm::pow
//! ```
//!
//! An `f32` argument equal to the `f32` value of 647.096 is above the decimal value, so its `tau`
//! is negative: the result is 0 (the oracle does the same).
