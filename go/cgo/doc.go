// Package steamcgo calls the Rust steam functions through the C library.
// It requires cgo, a C compiler, and target/release/libricemath_steam_capi.a;
// build that library with cargo build --release -p ricemath-steam-capi first.
// The default choice is the pure Go package steam. This optional package returns
// steam.State[float64], steam.State[float32], steam.Region, and steam errors.
// Float64 functions have the pure Go names; float32 functions add the suffix F32.
// With cgo disabled, only this documentation is built.
//
// The header exposes 15 numeric functions in both precisions, plus three C
// metadata functions. Functions without a C entry point remain pure Go only:
// Region3Pt, SaturatedLiquidRegion3, SaturatedVaporRegion3, Region5Ph, Region5Ps,
// Region5ThermalCoefficients, SaturationPressureSlope, SaturationTemperatureSlope,
// VaporizationEnthalpy, StatePh, StatePs, ThermalCoefficientsPt, QualityPh,
// QualityPs, and WetPropertiesPx.
package steamcgo
