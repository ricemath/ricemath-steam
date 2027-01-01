//! Water and steam properties by IAPWS-IF97, for `f32` and `f64`.
//!
//! Release 0.1 holds the regions 1 (liquid), 2 (vapor), 3 (near the critical point, by
//! density and temperature) and 5 (high temperature) of IAPWS-IF97, the saturation line
//! (region 4), the boundary of regions 2 and 3, the region of a point and the state at a
//! pressure and a temperature, the saturated liquid and vapor, and three IAPWS transport and
//! surface properties: the viscosity (2008), the thermal conductivity without its critical
//! enhancement (2011) and the surface tension. Every function is generic over the sealed
//! trait [`Float`] and returns a value, a [`State`] or an [`Error`].
//!
//! Functions and [`Region`] are available at the crate root as well as through their
//! modules, for example `ricemath_steam::region2` or `ricemath_steam::region2::region2`.
//!
//! Units are those of IF97: pressure in `MPa`, temperature in K, density in kg/m^3, energies in
//! kJ/kg, entropies in kJ/(kg K); viscosity in Pa s, conductivity in W/(m K), surface tension
//! in N/m. The functions compute in `f64` also for `f32` arguments and round the result.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform. The other
//! dependency, `ricemath-core`, supplies shared numeric types, uncertainty propagation and bulk statistics.
//!
//! ```
//! use ricemath_steam::{
//!     region1, region2, region3, region5, saturation_pressure, saturation_temperature,
//!     b23_pressure, b23_temperature, surface_tension, viscosity,
//!     thermal_conductivity_background, region_of, state_pt, saturated_liquid,
//!     saturated_vapor, Region, State,
//! };
//! let _: State<f64> = region2(0.1, 500.0).unwrap();
//! assert!(region3(500.0_f64, 650.0).is_ok());
//! assert!(region5(0.5_f64, 1500.0).is_ok());
//! assert!(saturation_pressure(300.0_f64).is_ok());
//! assert!(b23_temperature(b23_pressure(650.0_f64).unwrap()).is_ok());
//! assert!(surface_tension(300.0_f64).is_ok());
//! assert!(viscosity(1.0_f64, 500.0).is_ok());
//! assert!(thermal_conductivity_background(1.0_f64, 500.0).is_ok());
//! assert_eq!(region_of(3.0_f64, 300.0).unwrap(), Region::One);
//! assert!(state_pt(3.0_f64, 300.0).is_ok());
//! assert!(saturated_liquid(300.0_f64).is_ok());
//! assert!(saturated_vapor(300.0_f64).is_ok());
//! let s = region1(3.0_f64, 300.0).unwrap(); // 3 MPa, 300 K
//! assert!((s.h - 115.331_273).abs() < 1e-6); // kJ/kg
//! let t = saturation_temperature(1.0_f32).unwrap(); // 1 MPa
//! assert!((t - 453.035_63).abs() < 1e-3); // K
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod conductivity_u;
mod dual;
mod error;
mod float;
mod number;
mod region3_5_u;
mod region_u;
mod series;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;
mod state;
mod steam_u;

pub mod b23;
pub mod batch;
pub mod bulk;
pub mod by_name;
pub mod conductivity;
pub mod conductivity_critical;
pub mod dielectric;
pub mod ionization;
pub mod refractive;
pub mod region1;
pub mod region2;
pub mod region2_metastable;
pub mod region3;
pub mod region4;
pub mod region5;
pub mod select;
pub mod state_pairs;
pub mod surface;
pub mod uncertain;
pub mod viscosity;
pub mod whole_task;

/// The Rust examples of the bulk guide, run as doc tests (`docs/guide/bulk-data.md`).
#[cfg(doctest)]
#[doc = include_str!("../docs/guide/bulk-data.md")]
pub struct BulkGuideExamples;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use state::State;

// Root-level re-exports of the public property and selection API.
pub use b23::{b23_pressure, b23_pressure_ratio, b23_temperature, b23_temperature_ratio};
pub use batch::{
    BatchError, b23_pressure_batch, b23_temperature_batch, batch_kernel, saturation_pressure_batch,
    saturation_temperature_batch,
};
pub use conductivity::{thermal_conductivity_background, thermal_conductivity_background_ratio};
pub use conductivity_critical::{
    thermal_conductivity, thermal_conductivity_ratio, thermal_conductivity_rho_t,
    thermal_conductivity_rho_t_ratio,
};
pub use dielectric::{dielectric_constant, dielectric_constant_ratio};
pub use refractive::{refractive_index, refractive_index_ratio};
pub use region1::{region1, region1_ratio};
pub use region2::{region2, region2_ratio};
pub use region2_metastable::{region2_metastable, region2_metastable_ratio};
pub use region3::{region3, region3_ratio};
pub use region4::{
    saturation_pressure, saturation_pressure_ratio, saturation_temperature,
    saturation_temperature_ratio,
};
pub use region5::{region5, region5_ratio};
pub use select::{
    Region, region_of, region_of_ratio, saturated_liquid, saturated_liquid_ratio, saturated_vapor,
    saturated_vapor_ratio, state_pt, state_pt_ratio,
};
pub use surface::{surface_tension, surface_tension_ratio};
pub use viscosity::{viscosity, viscosity_ratio};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}

mod numeric_slope;
pub mod uncertain_rest;
