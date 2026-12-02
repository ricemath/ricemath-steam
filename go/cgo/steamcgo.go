//go:build cgo

package steamcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_steam_capi.a -ldl -lpthread -lm
#include "ricemath_steam.h"

// A call owns all its output and error storage, including the f32 temporaries.
typedef struct { double value; rm_steam_state state; rm_steam_error_detail detail; int32_t code; } result;
static result call(int function, int narrow, double a, double b) {
 result r = {0};
 rm_steam_state_f32 state = {0};
 float value = 0;
 int32_t region = 0;
#define ONE(ID, NAME, OUT) case ID: if (narrow) r.code = NAME##_f32((float)a, &OUT, &r.detail); else r.code = NAME(a, &r.OUT, &r.detail); break
#define TWO(ID, NAME, OUT) case ID: if (narrow) r.code = NAME##_f32((float)a, (float)b, &OUT, &r.detail); else r.code = NAME(a, b, &r.OUT, &r.detail); break
 switch (function) {
 TWO(0, rm_steam_region1, state);
 TWO(1, rm_steam_region2, state);
 TWO(2, rm_steam_region3, state);
 TWO(3, rm_steam_region5, state);
 TWO(4, rm_steam_state_pt, state);
 ONE(5, rm_steam_saturated_liquid, state);
 ONE(6, rm_steam_saturated_vapor, state);
 ONE(7, rm_steam_saturation_pressure, value);
 ONE(8, rm_steam_saturation_temperature, value);
 ONE(9, rm_steam_b23_pressure, value);
 ONE(10, rm_steam_b23_temperature, value);
 ONE(11, rm_steam_surface_tension, value);
 TWO(12, rm_steam_viscosity, value);
 TWO(13, rm_steam_thermal_conductivity_background, value);
 case 14: r.code = narrow ? rm_steam_region_of_f32((float)a, (float)b, &region, &r.detail) : rm_steam_region_of(a, b, &region, &r.detail); value = (float)region; r.value = region; break;
 default: r.code = RM_STEAM_UNKNOWN_ERROR;
 }
#undef ONE
#undef TWO
 if (narrow) {
  r.value = value;
  r.state.p = state.p;
  r.state.t = state.t;
  r.state.rho = state.rho;
  r.state.v = state.v;
  r.state.u = state.u;
  r.state.h = state.h;
  r.state.s = state.s;
  r.state.cp = state.cp;
  r.state.cv = state.cv;
  r.state.w = state.w;
 }
 return r;
}
*/
import "C"

import (
	"fmt"

	steam "github.com/ricemath/ricemath-steam-rust/go"
)

func native[T steam.Float](function int, a, b T, names ...string) (C.result, error) {
	var narrow C.int
	if _, ok := any(a).(float32); ok {
		narrow = 1
	}
	r := C.call(C.int(function), narrow, C.double(a), C.double(b))
	return r, statusError(int32(r.code), C.GoString(&r.detail.field[0]), C.GoString(&r.detail.reason[0]), names)
}

func scalar[T steam.Float](function int, a, b T, names ...string) (T, error) {
	r, err := native(function, a, b, names...)
	return T(r.value), err
}

func state[T steam.Float](function int, a, b T, names ...string) (steam.State[T], error) {
	r, err := native(function, a, b, names...)
	v := r.state
	return steam.State[T]{P: T(v.p), T: T(v.t), Rho: T(v.rho), V: T(v.v), U: T(v.u), H: T(v.h), S: T(v.s), Cp: T(v.cp), Cv: T(v.cv), W: T(v.w)}, err
}

func region[T steam.Float](function int, a, b T) (steam.Region, error) {
	value, err := scalar(function, a, b, "p", "t")
	return steam.Region(value), err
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

// Region1 calls Rust with float64 inputs; units and errors match steam.Region1.
func Region1(p, t float64) (steam.State[float64], error) { return state(0, p, t, "p", "t") }

// Region1F32 calls Rust with float32 inputs; units and errors match steam.Region1.
func Region1F32(p, t float32) (steam.State[float32], error) { return state(0, p, t, "p", "t") }

// Region2 calls Rust with float64 inputs; units and errors match steam.Region2.
func Region2(p, t float64) (steam.State[float64], error) { return state(1, p, t, "p", "t") }

// Region2F32 calls Rust with float32 inputs; units and errors match steam.Region2.
func Region2F32(p, t float32) (steam.State[float32], error) { return state(1, p, t, "p", "t") }

// Region3 calls Rust with float64 inputs; units and errors match steam.Region3.
func Region3(rho, t float64) (steam.State[float64], error) { return state(2, rho, t, "rho", "t") }

// Region3F32 calls Rust with float32 inputs; units and errors match steam.Region3.
func Region3F32(rho, t float32) (steam.State[float32], error) { return state(2, rho, t, "rho", "t") }

// Region5 calls Rust with float64 inputs; units and errors match steam.Region5.
func Region5(p, t float64) (steam.State[float64], error) { return state(3, p, t, "p", "t") }

// Region5F32 calls Rust with float32 inputs; units and errors match steam.Region5.
func Region5F32(p, t float32) (steam.State[float32], error) { return state(3, p, t, "p", "t") }

// StatePt calls Rust with float64 inputs; units and errors match steam.StatePt.
func StatePt(p, t float64) (steam.State[float64], error) { return state(4, p, t, "p", "t") }

// StatePtF32 calls Rust with float32 inputs; units and errors match steam.StatePt.
func StatePtF32(p, t float32) (steam.State[float32], error) { return state(4, p, t, "p", "t") }

// SaturatedLiquid calls Rust with float64 inputs; units and errors match steam.SaturatedLiquid.
func SaturatedLiquid(t float64) (steam.State[float64], error) { return state(5, t, 0, "t") }

// SaturatedLiquidF32 calls Rust with float32 inputs; units and errors match steam.SaturatedLiquid.
func SaturatedLiquidF32(t float32) (steam.State[float32], error) { return state(5, t, 0, "t") }

// SaturatedVapor calls Rust with float64 inputs; units and errors match steam.SaturatedVapor.
func SaturatedVapor(t float64) (steam.State[float64], error) { return state(6, t, 0, "t") }

// SaturatedVaporF32 calls Rust with float32 inputs; units and errors match steam.SaturatedVapor.
func SaturatedVaporF32(t float32) (steam.State[float32], error) { return state(6, t, 0, "t") }

// SaturationPressure calls Rust with float64 inputs; units and errors match steam.SaturationPressure.
func SaturationPressure(t float64) (float64, error) { return scalar(7, t, 0, "t") }

// SaturationPressureF32 calls Rust with float32 inputs; units and errors match steam.SaturationPressure.
func SaturationPressureF32(t float32) (float32, error) { return scalar(7, t, 0, "t") }

// SaturationTemperature calls Rust with float64 inputs; units and errors match steam.SaturationTemperature.
func SaturationTemperature(p float64) (float64, error) { return scalar(8, p, 0, "p") }

// SaturationTemperatureF32 calls Rust with float32 inputs; units and errors match steam.SaturationTemperature.
func SaturationTemperatureF32(p float32) (float32, error) { return scalar(8, p, 0, "p") }

// B23Pressure calls Rust with float64 inputs; units and errors match steam.B23Pressure.
func B23Pressure(t float64) (float64, error) { return scalar(9, t, 0, "t") }

// B23PressureF32 calls Rust with float32 inputs; units and errors match steam.B23Pressure.
func B23PressureF32(t float32) (float32, error) { return scalar(9, t, 0, "t") }

// B23Temperature calls Rust with float64 inputs; units and errors match steam.B23Temperature.
func B23Temperature(p float64) (float64, error) { return scalar(10, p, 0, "p") }

// B23TemperatureF32 calls Rust with float32 inputs; units and errors match steam.B23Temperature.
func B23TemperatureF32(p float32) (float32, error) { return scalar(10, p, 0, "p") }

// SurfaceTension calls Rust with float64 inputs; units and errors match steam.SurfaceTension.
func SurfaceTension(t float64) (float64, error) { return scalar(11, t, 0, "t") }

// SurfaceTensionF32 calls Rust with float32 inputs; units and errors match steam.SurfaceTension.
func SurfaceTensionF32(t float32) (float32, error) { return scalar(11, t, 0, "t") }

// Viscosity calls Rust with float64 inputs; units and errors match steam.Viscosity.
func Viscosity(rho, t float64) (float64, error) { return scalar(12, rho, t, "rho", "t") }

// ViscosityF32 calls Rust with float32 inputs; units and errors match steam.Viscosity.
func ViscosityF32(rho, t float32) (float32, error) { return scalar(12, rho, t, "rho", "t") }

// ThermalConductivityBackground calls Rust with float64 inputs; units and errors match steam.ThermalConductivityBackground.
func ThermalConductivityBackground(rho, t float64) (float64, error) {
	return scalar(13, rho, t, "rho", "t")
}

// ThermalConductivityBackgroundF32 calls Rust with float32 inputs; units and errors match steam.ThermalConductivityBackground.
func ThermalConductivityBackgroundF32(rho, t float32) (float32, error) {
	return scalar(13, rho, t, "rho", "t")
}

// RegionOf calls Rust with float64 inputs; units and errors match steam.RegionOf.
func RegionOf(p, t float64) (steam.Region, error) { return region(14, p, t) }

// RegionOfF32 calls Rust with float32 inputs; units and errors match steam.RegionOf.
func RegionOfF32(p, t float32) (steam.Region, error) { return region(14, p, t) }
