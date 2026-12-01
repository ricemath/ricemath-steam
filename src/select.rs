//! The region of a point `(p, t)`, the state at `(p, t)` in any region but 3, and the saturated
//! liquid and vapor.
//!
//! Status: planned. Row `REGION-SELECT-AND-PT-STATE` writes this module and its test file
//! `tests/select.rs`, and sets `status: implemented` in `spec/select.yaml`. Nothing else is in this
//! file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes). Units of IF97: p in `MPa`, t in K, rho in kg/m^3 (see `crate::State`).
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! #[non_exhaustive]
//! pub enum Region { One, Two, Three, Five }          // with a doc line for each variant
//! pub fn region_of<T: Float>(p: T, t: T) -> Result<Region, Error>
//! pub fn state_pt<T: Float>(p: T, t: T) -> Result<State<T>, Error>
//! pub fn saturated_liquid<T: Float>(t: T) -> Result<State<T>, Error>
//! pub fn saturated_vapor<T: Float>(t: T) -> Result<State<T>, Error>
//! ```
//!
//! Input rules: `region_of` and `state_pt`: `p` 0 < p <= 100, `t` 273.15 <= t <= 2273.15; when `t >
//! 1073.15` and `p > 50`: `Error::OutOfRange` with name `"p"`. `state_pt` in region 3:
//! `Error::OutOfRange` with name `"p"` (region 3 needs the density: `region3`). Saturated states:
//! `t` 273.15 <= t <= 623.15.
//!
//! Method (all in `f64` on the `f64` values of the arguments):
//!
//! ```text
//! region_of: t <= 623.15: One if p >= crate::region4::pressure(t) else Two
//!            t <= 863.15 and p >= crate::b23::pressure(t): Three
//!            t <= 1073.15: Two;  else Five
//!            (compare the f64 value of t with the f64 literals 623.15, 863.15, 1073.15)
//! state_pt:  crate::region1::eval / crate::region2::eval / crate::region5::eval at the f64
//!            values of (p, t), by region_of
//! saturated_liquid: crate::region1::eval::<T>(crate::region4::pressure(t), t)
//! saturated_vapor:  crate::region2::eval::<T>(crate::region4::pressure(t), t)
//! ```
//!
//! The fixture rows of `region_of` keep a distance of 1e-4 (relative) from each boundary.
