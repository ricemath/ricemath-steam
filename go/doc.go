// Package steam calculates water and steam properties with the IAPWS-IF97
// equations. It ports the Rust crate ricemath-steam of this repository.
//
// The package is pure Go. It uses the standard library only and needs no cgo
// and no other module.
//
// Units are MPa for pressure, K for temperature, kg/m³ for density, m³/kg for
// specific volume, kJ/kg for energy, kJ/(kg K) for entropy and heat
// capacities, m/s for speed, Pa s for viscosity, W/(m K) for conductivity, and
// N/m for surface tension.
//
// # Types
//
// [Float] permits float32, float64 and types with either underlying type.
// [State] holds the properties of one point. [Region] names the IF97 region of
// a point: [RegionOne], [RegionTwo], [RegionThree] or [RegionFive].
//
// # Errors
//
// Each function returns a value and an error. Check the error before you use
// the value. The error is one of [*InvalidInputError], [*OutOfRangeError] or
// [*NoValueError]. Use [errors.Is] with [ErrInvalidInput], [ErrOutOfRange] or
// [ErrNoValue]. Use [errors.As] to read the name and the reason.
//
// # Examples
//
// See the examples of this package, for example [B23Pressure], for programs
// with checked output.
package steam
