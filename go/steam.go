// Package steam provides water and steam properties and ports the Rust crate
// ricemath-steam in this repository. Units are MPa for pressure, K for temperature,
// kg/m³ for density, m³/kg for specific volume, kJ/kg for energy, kJ/(kg K) for
// entropy and heat capacities, m/s for speed, Pa s for viscosity, W/(m K) for
// conductivity, and N/m for surface tension.
package steam

// Version is the version of the Rust crate this package ports.
const Version = "0.1.0"

// Float permits float32, float64, and types with either underlying type.
type Float interface{ ~float32 | ~float64 }
