//go:build cgo

package steamcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_steam_capi.a -ldl -lpthread -lm
#include "ricemath_steam.h"
*/
import "C"

import (
	"fmt"

	steam "github.com/ricemath/ricemath-steam-rust/go"
)

// invoke owns separate output and detail records for each call in progress.
func invoke[V, R any](call func(*V, *C.rm_steam_error_detail) C.int32_t, convert func(V) R, names ...string) (R, error) {
	var out V
	var detail C.rm_steam_error_detail
	code := call(&out, &detail)
	if code != C.RM_STEAM_OK {
		var zero R
		return zero, statusError(int32(code), C.GoString(&detail.field[0]), C.GoString(&detail.reason[0]), names)
	}
	return convert(out), nil
}

func statusError(code int32, field, reason string, names []string) error {
	if code == 0 {
		return nil
	}
	// The core field takes priority: it can name an argument absent from C inputs.
	position := int(code/256) - 1
	if field == "" && position >= 0 && position < len(names) {
		field = names[position]
	}
	switch code % 256 {
	case C.RM_STEAM_INVALID_INPUT:
		return &steam.InvalidInputError{Name: field, Reason: reason}
	case C.RM_STEAM_OUT_OF_RANGE:
		return &steam.OutOfRangeError{Name: field, Reason: reason}
	case C.RM_STEAM_NO_VALUE:
		return &steam.NoValueError{Reason: reason}
	default:
		return fmt.Errorf("steamcgo: status %s (%d): %s", C.GoString(C.rm_steam_error_kind_name(C.int32_t(code))), code, reason)
	}
}

func scalar64(v C.double) float64 { return float64(v) }
func state64(v C.rm_steam_state) steam.State[float64] {
	return steam.State[float64]{P: float64(v.p), T: float64(v.t), Rho: float64(v.rho), V: float64(v.v), U: float64(v.u), H: float64(v.h), S: float64(v.s), Cp: float64(v.cp), Cv: float64(v.cv), W: float64(v.w)}
}

func scalar32(v C.float) float32 { return float32(v) }
func state32(v C.rm_steam_state_f32) steam.State[float32] {
	return steam.State[float32]{P: float32(v.p), T: float32(v.t), Rho: float32(v.rho), V: float32(v.v), U: float32(v.u), H: float32(v.h), S: float32(v.s), Cp: float32(v.cp), Cv: float32(v.cv), W: float32(v.w)}
}
func region(v C.int32_t) steam.Region { return steam.Region(v) }

// Region1 calls the Rust region1 function with float64 inputs; units and errors match steam.Region1.
func Region1(p, t float64) (steam.State[float64], error) {
	return invoke(func(out *C.rm_steam_state, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_region1(C.double(p), C.double(t), out, detail)
	}, state64, "p", "t")
}

// Region1F32 calls the Rust region1 function with float32 inputs; units and errors match steam.Region1.
func Region1F32(p, t float32) (steam.State[float32], error) {
	return invoke(func(out *C.rm_steam_state_f32, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_region1_f32(C.float(p), C.float(t), out, detail)
	}, state32, "p", "t")
}

// Region2 calls the Rust region2 function with float64 inputs; units and errors match steam.Region2.
func Region2(p, t float64) (steam.State[float64], error) {
	return invoke(func(out *C.rm_steam_state, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_region2(C.double(p), C.double(t), out, detail)
	}, state64, "p", "t")
}

// Region2F32 calls the Rust region2 function with float32 inputs; units and errors match steam.Region2.
func Region2F32(p, t float32) (steam.State[float32], error) {
	return invoke(func(out *C.rm_steam_state_f32, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_region2_f32(C.float(p), C.float(t), out, detail)
	}, state32, "p", "t")
}

// Region3 calls the Rust region3 function with float64 inputs; units and errors match steam.Region3.
func Region3(rho, t float64) (steam.State[float64], error) {
	return invoke(func(out *C.rm_steam_state, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_region3(C.double(rho), C.double(t), out, detail)
	}, state64, "rho", "t")
}

// Region3F32 calls the Rust region3 function with float32 inputs; units and errors match steam.Region3.
func Region3F32(rho, t float32) (steam.State[float32], error) {
	return invoke(func(out *C.rm_steam_state_f32, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_region3_f32(C.float(rho), C.float(t), out, detail)
	}, state32, "rho", "t")
}

// Region5 calls the Rust region5 function with float64 inputs; units and errors match steam.Region5.
func Region5(p, t float64) (steam.State[float64], error) {
	return invoke(func(out *C.rm_steam_state, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_region5(C.double(p), C.double(t), out, detail)
	}, state64, "p", "t")
}

// Region5F32 calls the Rust region5 function with float32 inputs; units and errors match steam.Region5.
func Region5F32(p, t float32) (steam.State[float32], error) {
	return invoke(func(out *C.rm_steam_state_f32, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_region5_f32(C.float(p), C.float(t), out, detail)
	}, state32, "p", "t")
}

// StatePt calls the Rust state_pt function with float64 inputs; units and errors match steam.StatePt.
func StatePt(p, t float64) (steam.State[float64], error) {
	return invoke(func(out *C.rm_steam_state, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_state_pt(C.double(p), C.double(t), out, detail)
	}, state64, "p", "t")
}

// StatePtF32 calls the Rust state_pt function with float32 inputs; units and errors match steam.StatePt.
func StatePtF32(p, t float32) (steam.State[float32], error) {
	return invoke(func(out *C.rm_steam_state_f32, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_state_pt_f32(C.float(p), C.float(t), out, detail)
	}, state32, "p", "t")
}

// SaturatedLiquid calls the Rust saturated_liquid function with float64 inputs; units and errors match steam.SaturatedLiquid.
func SaturatedLiquid(t float64) (steam.State[float64], error) {
	return invoke(func(out *C.rm_steam_state, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_saturated_liquid(C.double(t), out, detail)
	}, state64, "t")
}

// SaturatedLiquidF32 calls the Rust saturated_liquid function with float32 inputs; units and errors match steam.SaturatedLiquid.
func SaturatedLiquidF32(t float32) (steam.State[float32], error) {
	return invoke(func(out *C.rm_steam_state_f32, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_saturated_liquid_f32(C.float(t), out, detail)
	}, state32, "t")
}

// SaturatedVapor calls the Rust saturated_vapor function with float64 inputs; units and errors match steam.SaturatedVapor.
func SaturatedVapor(t float64) (steam.State[float64], error) {
	return invoke(func(out *C.rm_steam_state, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_saturated_vapor(C.double(t), out, detail)
	}, state64, "t")
}

// SaturatedVaporF32 calls the Rust saturated_vapor function with float32 inputs; units and errors match steam.SaturatedVapor.
func SaturatedVaporF32(t float32) (steam.State[float32], error) {
	return invoke(func(out *C.rm_steam_state_f32, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_saturated_vapor_f32(C.float(t), out, detail)
	}, state32, "t")
}

// SaturationPressure calls the Rust saturation_pressure function with float64 inputs; units and errors match steam.SaturationPressure.
func SaturationPressure(t float64) (float64, error) {
	return invoke(func(out *C.double, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_saturation_pressure(C.double(t), out, detail)
	}, scalar64, "t")
}

// SaturationPressureF32 calls the Rust saturation_pressure function with float32 inputs; units and errors match steam.SaturationPressure.
func SaturationPressureF32(t float32) (float32, error) {
	return invoke(func(out *C.float, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_saturation_pressure_f32(C.float(t), out, detail)
	}, scalar32, "t")
}

// SaturationTemperature calls the Rust saturation_temperature function with float64 inputs; units and errors match steam.SaturationTemperature.
func SaturationTemperature(p float64) (float64, error) {
	return invoke(func(out *C.double, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_saturation_temperature(C.double(p), out, detail)
	}, scalar64, "p")
}

// SaturationTemperatureF32 calls the Rust saturation_temperature function with float32 inputs; units and errors match steam.SaturationTemperature.
func SaturationTemperatureF32(p float32) (float32, error) {
	return invoke(func(out *C.float, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_saturation_temperature_f32(C.float(p), out, detail)
	}, scalar32, "p")
}

// B23Pressure calls the Rust b23_pressure function with float64 inputs; units and errors match steam.B23Pressure.
func B23Pressure(t float64) (float64, error) {
	return invoke(func(out *C.double, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_b23_pressure(C.double(t), out, detail)
	}, scalar64, "t")
}

// B23PressureF32 calls the Rust b23_pressure function with float32 inputs; units and errors match steam.B23Pressure.
func B23PressureF32(t float32) (float32, error) {
	return invoke(func(out *C.float, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_b23_pressure_f32(C.float(t), out, detail)
	}, scalar32, "t")
}

// B23Temperature calls the Rust b23_temperature function with float64 inputs; units and errors match steam.B23Temperature.
func B23Temperature(p float64) (float64, error) {
	return invoke(func(out *C.double, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_b23_temperature(C.double(p), out, detail)
	}, scalar64, "p")
}

// B23TemperatureF32 calls the Rust b23_temperature function with float32 inputs; units and errors match steam.B23Temperature.
func B23TemperatureF32(p float32) (float32, error) {
	return invoke(func(out *C.float, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_b23_temperature_f32(C.float(p), out, detail)
	}, scalar32, "p")
}

// SurfaceTension calls the Rust surface_tension function with float64 inputs; units and errors match steam.SurfaceTension.
func SurfaceTension(t float64) (float64, error) {
	return invoke(func(out *C.double, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_surface_tension(C.double(t), out, detail)
	}, scalar64, "t")
}

// SurfaceTensionF32 calls the Rust surface_tension function with float32 inputs; units and errors match steam.SurfaceTension.
func SurfaceTensionF32(t float32) (float32, error) {
	return invoke(func(out *C.float, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_surface_tension_f32(C.float(t), out, detail)
	}, scalar32, "t")
}

// Viscosity calls the Rust viscosity function with float64 inputs; units and errors match steam.Viscosity.
func Viscosity(rho, t float64) (float64, error) {
	return invoke(func(out *C.double, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_viscosity(C.double(rho), C.double(t), out, detail)
	}, scalar64, "rho", "t")
}

// ViscosityF32 calls the Rust viscosity function with float32 inputs; units and errors match steam.Viscosity.
func ViscosityF32(rho, t float32) (float32, error) {
	return invoke(func(out *C.float, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_viscosity_f32(C.float(rho), C.float(t), out, detail)
	}, scalar32, "rho", "t")
}

// ThermalConductivityBackground calls the Rust thermal_conductivity_background function with float64 inputs; units and errors match steam.ThermalConductivityBackground.
func ThermalConductivityBackground(rho, t float64) (float64, error) {
	return invoke(func(out *C.double, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_thermal_conductivity_background(C.double(rho), C.double(t), out, detail)
	}, scalar64, "rho", "t")
}

// ThermalConductivityBackgroundF32 calls the Rust thermal_conductivity_background function with float32 inputs; units and errors match steam.ThermalConductivityBackground.
func ThermalConductivityBackgroundF32(rho, t float32) (float32, error) {
	return invoke(func(out *C.float, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_thermal_conductivity_background_f32(C.float(rho), C.float(t), out, detail)
	}, scalar32, "rho", "t")
}

// RegionOf calls the Rust region_of function with float64 inputs; units and errors match steam.RegionOf.
func RegionOf(p, t float64) (steam.Region, error) {
	return invoke(func(out *C.int32_t, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_region_of(C.double(p), C.double(t), out, detail)
	}, region, "p", "t")
}

// RegionOfF32 calls the Rust region_of function with float32 inputs; units and errors match steam.RegionOf.
func RegionOfF32(p, t float32) (steam.Region, error) {
	return invoke(func(out *C.int32_t, detail *C.rm_steam_error_detail) C.int32_t {
		return C.rm_steam_region_of_f32(C.float(p), C.float(t), out, detail)
	}, region, "p", "t")
}
