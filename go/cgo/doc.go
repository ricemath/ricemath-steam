// Package steamcgo calls the Rust steam functions through the C library.
// It requires cgo, a C compiler, and target/release/libricemath_steam_capi.a, built with cargo build --release -p ricemath-steam-capi.
// The default choice is the pure Go package steam. This optional package returns
// steam.State[float64], steam.State[float32], steam.Region, and steam errors.
// Float64 functions have pure Go names; float32 functions add F32. Without cgo, only this documentation is built.
// The header exposes 15 numeric functions in both precisions, plus three metadata functions.
// Functions without C entry points remain pure Go only:
// Region3Pt, SaturatedLiquidRegion3, SaturatedVaporRegion3, Region5Ph, Region5Ps, Region5ThermalCoefficients,
// SaturationPressureSlope, SaturationTemperatureSlope, VaporizationEnthalpy, StatePh, StatePs,
// ThermalCoefficientsPt, QualityPh, QualityPs, and WetPropertiesPx.
//
// This package is for tests in a clone of the repository. Its files have the build tag ricemath_capi.
// First build the C library: run cargo build --release of the capi crate, as tools/gate.sh does.
// Then run go test -tags ricemath_capi ./cgo/... in the folder go/.
// It does not work from the module cache.
package steamcgo
