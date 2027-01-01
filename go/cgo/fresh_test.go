//go:build cgo && ricemath_capi

package steamcgo

import (
	"fmt"
	"math"
	"reflect"
	"testing"

	steam "ricemath.com/steam"
)

// freshPoints is the count of new inputs per function and precision (finding F15, D5.14).
const freshPoints = 20

// bitsOf flattens a result into its exact bit patterns: floats, integers and struct fields.
func bitsOf(t *testing.T, v reflect.Value) []uint64 {
	t.Helper()
	kind := v.Kind()
	if kind == reflect.Float64 {
		return []uint64{math.Float64bits(v.Float())}
	}
	if kind == reflect.Float32 {
		return []uint64{uint64(math.Float32bits(float32(v.Float())))}
	}
	if kind == reflect.Int {
		// A region code is a small integer; its float64 bits identify it exactly.
		return []uint64{math.Float64bits(float64(v.Int()))}
	}
	if kind != reflect.Struct {
		t.Fatalf("unexpected result kind %v", kind)
	}
	var all []uint64
	for i := range v.NumField() {
		all = append(all, bitsOf(t, v.Field(i))...)
	}
	return all
}

// freshInput is point k of a fixed additive recurrence in [low, high]: new inputs, not fixture
// rows, the same on each run. The step is the fractional part of the golden ratio or of sqrt 2.
func freshInput(k int, step, low, high float64) float64 {
	_, frac := math.Modf(0.5 + float64(k)*step)
	return low + frac*(high-low)
}

// call runs one function on fresh inputs and returns its result bits and error text.
func call(t *testing.T, f any, inputs []float64) (bits []uint64, text string) {
	t.Helper()
	fn := reflect.ValueOf(f)
	args := make([]reflect.Value, fn.Type().NumIn())
	for i := range args {
		args[i] = reflect.ValueOf(inputs[i]).Convert(fn.Type().In(i))
	}
	out := fn.Call(args)
	if !out[1].IsNil() {
		return nil, fmt.Sprint(out[1].Interface())
	}
	return bitsOf(t, out[0]), ""
}

// freshEntry holds the four backends of one function and its input ranges.
type freshEntry struct {
	functions [4]any
	// Input ranges: low and high of the first input, then of the second input.
	ranges [4]float64
}

func freshTable() map[string]freshEntry {
	return map[string]freshEntry{
		"region1":                         {[4]any{steam.Region1[float64], Region1, steam.Region1[float32], Region1F32}, [4]float64{20, 100, 280, 600}},
		"region2":                         {[4]any{steam.Region2[float64], Region2, steam.Region2[float32], Region2F32}, [4]float64{0.01, 10, 650, 1050}},
		"region3":                         {[4]any{steam.Region3[float64], Region3, steam.Region3[float32], Region3F32}, [4]float64{250, 700, 650, 860}},
		"region5":                         {[4]any{steam.Region5[float64], Region5, steam.Region5[float32], Region5F32}, [4]float64{0.5, 45, 1100, 2250}},
		"state_pt":                        {[4]any{steam.StatePt[float64], StatePt, steam.StatePt[float32], StatePtF32}, [4]float64{0.05, 15, 280, 2200}},
		"saturated_liquid":                {[4]any{steam.SaturatedLiquid[float64], SaturatedLiquid, steam.SaturatedLiquid[float32], SaturatedLiquidF32}, [4]float64{280, 620, 0, 0}},
		"saturated_vapor":                 {[4]any{steam.SaturatedVapor[float64], SaturatedVapor, steam.SaturatedVapor[float32], SaturatedVaporF32}, [4]float64{280, 620, 0, 0}},
		"saturation_pressure":             {[4]any{steam.SaturationPressure[float64], SaturationPressure, steam.SaturationPressure[float32], SaturationPressureF32}, [4]float64{280, 640, 0, 0}},
		"saturation_temperature":          {[4]any{steam.SaturationTemperature[float64], SaturationTemperature, steam.SaturationTemperature[float32], SaturationTemperatureF32}, [4]float64{0.001, 22, 0, 0}},
		"b23_pressure":                    {[4]any{steam.B23Pressure[float64], B23Pressure, steam.B23Pressure[float32], B23PressureF32}, [4]float64{623.15, 863.15, 0, 0}},
		"b23_temperature":                 {[4]any{steam.B23Temperature[float64], B23Temperature, steam.B23Temperature[float32], B23TemperatureF32}, [4]float64{16.6, 100, 0, 0}},
		"surface_tension":                 {[4]any{steam.SurfaceTension[float64], SurfaceTension, steam.SurfaceTension[float32], SurfaceTensionF32}, [4]float64{280, 640, 0, 0}},
		"viscosity":                       {[4]any{steam.Viscosity[float64], Viscosity, steam.Viscosity[float32], ViscosityF32}, [4]float64{1, 1000, 280, 1100}},
		"thermal_conductivity_background": {[4]any{steam.ThermalConductivityBackground[float64], ThermalConductivityBackground, steam.ThermalConductivityBackground[float32], ThermalConductivityBackgroundF32}, [4]float64{1, 1000, 280, 1100}},
		"region_of":                       {[4]any{steam.RegionOf[float64], RegionOf, steam.RegionOf[float32], RegionOfF32}, [4]float64{0.05, 50, 280, 2200}},
	}
}

// Given 20 fresh points per function, when Go pure and Go cgo run them, then the bits are equal.
func TestFreshPointsBitEqual(t *testing.T) {
	for name, e := range freshTable() {
		for precision, label := range []string{"f64", "f32"} {
			t.Run(name+"/"+label, func(t *testing.T) {
				successes := 0
				for k := range freshPoints {
					inputs := []float64{
						freshInput(k+1, (math.Sqrt(5)-1)/2, e.ranges[0], e.ranges[1]),
						freshInput(k+1, math.Sqrt2-1, e.ranges[2], e.ranges[3]),
					}
					want, we := call(t, e.functions[2*precision], inputs)
					got, ge := call(t, e.functions[2*precision+1], inputs)
					if we != ge {
						t.Fatalf("%v: Go error %q, cgo error %q", inputs, we, ge)
					}
					if !reflect.DeepEqual(want, got) {
						t.Fatalf("%v: Go bits %x, cgo bits %x", inputs, want, got)
					}
					if we == "" {
						successes++
					}
				}
				if successes != freshPoints {
					t.Fatalf("only %d of %d fresh points gave a value", successes, freshPoints)
				}
			})
		}
	}
}

// Given transport edge inputs, each precision must agree with the Rust core,
// including zero density, the critical neighbor and nonfinite-result errors.
func TestTransportBitsAtEdges(t *testing.T) {
	for _, name := range []string{"surface_tension", "viscosity", "thermal_conductivity_background"} {
		e := freshTable()[name]
		for precision, label := range []string{"f64", "f32"} {
			t.Run(name+"/"+label, func(t *testing.T) {
				inputs := [][]float64{}
				if name == "surface_tension" {
					for _, temp := range []float64{273.15, 300, 647, math.Nextafter(647.096, 0), 647.096} {
						inputs = append(inputs, []float64{temp})
					}
				} else {
					for _, density := range []float64{0, 1e-300, 1, 322, 1000, 10000, math.MaxFloat64} {
						for _, temp := range []float64{273.15, 300, 647.096, 1173.15} {
							inputs = append(inputs, []float64{density, temp})
						}
					}
				}
				for _, args := range inputs {
					want, we := call(t, e.functions[2*precision], args)
					got, ge := call(t, e.functions[2*precision+1], args)
					if we != ge || !reflect.DeepEqual(want, got) {
						t.Fatalf("%v: Go %x %q, cgo %x %q", args, want, we, got, ge)
					}
				}
			})
		}
	}
}
