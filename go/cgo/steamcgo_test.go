//go:build cgo

package steamcgo

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"strings"
	"sync"
	"testing"

	steam "github.com/ricemath/ricemath-steam-rust/go"
	"github.com/ricemath/ricemath-steam-rust/go/internal/fixture"
)

// invokeTest adapts the scalar and state signatures in the agreement table.
func invokeTest(t *testing.T, f any, row []string, part string) (float64, error) {
	t.Helper()
	fn := reflect.ValueOf(f)
	args := make([]reflect.Value, fn.Type().NumIn())
	for i := range args {
		args[i] = reflect.ValueOf(number(t, row[i+1])).Convert(fn.Type().In(i))
	}
	out := fn.Call(args)
	if !out[1].IsNil() {
		return 0, out[1].Interface().(error)
	}
	v := out[0]
	if part != "" {
		v = v.FieldByName(strings.ToUpper(part[:1]) + part[1:])
	}
	if v.Kind() == reflect.Int {
		return float64(v.Int()), nil
	}
	return v.Float(), nil
}

func number(t testing.TB, s string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		t.Fatalf("number %q: %v", s, err)
	}
	return v
}

func errorKind(err error) string {
	var invalid *steam.InvalidInputError
	var outside *steam.OutOfRangeError
	var missing *steam.NoValueError
	switch {
	case err == nil:
		return "-"
	case errors.As(err, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.As(err, &outside):
		return "OutOfRange:" + outside.Name
	case errors.As(err, &missing):
		return "NoValue"
	default:
		return err.Error()
	}
}

// Given both precision fixtures, each backend meets the oracle and agreement bounds.
func TestAgreement(t *testing.T) {
	for i, file := range []string{"values.tsv", "values_f32.tsv"} {
		eps := []float64{math.Nextafter(1, 2) - 1, float64(math.Nextafter32(1, 2) - 1)}[i]
		table, err := fixture.Read("../../tests/fixtures/" + file)
		if err != nil {
			t.Fatal(err)
		}
		total, equal := 0, 0
		for name, functions := range map[string][4]any{
			"region1":                         {steam.Region1[float64], Region1, steam.Region1[float32], Region1F32},
			"region2":                         {steam.Region2[float64], Region2, steam.Region2[float32], Region2F32},
			"region3":                         {steam.Region3[float64], Region3, steam.Region3[float32], Region3F32},
			"region5":                         {steam.Region5[float64], Region5, steam.Region5[float32], Region5F32},
			"state_pt":                        {steam.StatePt[float64], StatePt, steam.StatePt[float32], StatePtF32},
			"saturated_liquid":                {steam.SaturatedLiquid[float64], SaturatedLiquid, steam.SaturatedLiquid[float32], SaturatedLiquidF32},
			"saturated_vapor":                 {steam.SaturatedVapor[float64], SaturatedVapor, steam.SaturatedVapor[float32], SaturatedVaporF32},
			"saturation_pressure":             {steam.SaturationPressure[float64], SaturationPressure, steam.SaturationPressure[float32], SaturationPressureF32},
			"saturation_temperature":          {steam.SaturationTemperature[float64], SaturationTemperature, steam.SaturationTemperature[float32], SaturationTemperatureF32},
			"b23_pressure":                    {steam.B23Pressure[float64], B23Pressure, steam.B23Pressure[float32], B23PressureF32},
			"b23_temperature":                 {steam.B23Temperature[float64], B23Temperature, steam.B23Temperature[float32], B23TemperatureF32},
			"surface_tension":                 {steam.SurfaceTension[float64], SurfaceTension, steam.SurfaceTension[float32], SurfaceTensionF32},
			"viscosity":                       {steam.Viscosity[float64], Viscosity, steam.Viscosity[float32], ViscosityF32},
			"thermal_conductivity_background": {steam.ThermalConductivityBackground[float64], ThermalConductivityBackground, steam.ThermalConductivityBackground[float32], ThermalConductivityBackgroundF32},
			"region_of":                       {steam.RegionOf[float64], RegionOf, steam.RegionOf[float32], RegionOfF32},
		} {
			t.Run(file+"/"+name, func(t *testing.T) {
				count := 0
				for _, row := range table.Rows {
					key, part, _ := strings.Cut(row[0], ".")
					if key != name {
						continue
					}
					count++
					a, pe := invokeTest(t, functions[2*i], row, part)
					b, ne := invokeTest(t, functions[2*i+1], row, part)
					if errorKind(pe) != row[3] || errorKind(ne) != row[3] || fmt.Sprint(pe) != fmt.Sprint(ne) {
						t.Fatalf("%v: want %s, Go %v, cgo %v", row[:3], row[3], pe, ne)
					}
					if pe != nil {
						continue
					}
					oracle := number(t, row[4])
					bound := float64(number(t, row[6])*eps) * number(t, row[5])
					if !(math.Abs(a-oracle) <= bound && math.Abs(b-oracle) <= bound && math.Abs(a-b) <= 2*bound) {
						t.Fatalf("%v: Go %g cgo %g oracle %g bound %g", row[:3], a, b, oracle, bound)
					}
					total++
					if math.Float64bits(a) == math.Float64bits(b) {
						equal++
					}
				}
				if count == 0 {
					t.Fatal("no fixture rows")
				}
			})
		}
		t.Logf("%s equal bits: %d / %d successful rows", file, equal, total)
	}
}

// Given eight simultaneous callers, values and error details belong to each call.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for i, input := range [][2]float64{{math.NaN(), 300}, {3, -1}, {3, 300}, {math.Inf(1), 400}, {4, 400}, {5, 500}, {0, 300}, {2, 200}} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 100 {
				want, we := steam.Region1(input[0], input[1])
				got, ge := Region1(input[0], input[1])
				if errorKind(we) != errorKind(ge) || (we != nil && we.Error() != ge.Error()) || (we == nil && math.Abs(want.H-got.H) > 1e-8) {
					t.Errorf("caller %d: want %v %v, got %v %v", i, want, we, got, ge)
					return
				}
			}
		}()
	}
	wg.Wait()
}

func benchmark(b *testing.B, key string, f func(float64) (float64, error)) {
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, r := range table.Rows {
		if r[0] != key || r[3] != "-" {
			continue
		}
		arg := number(b, r[1])
		b.ResetTimer()
		for b.Loop() {
			if _, err := f(arg); err != nil {
				b.Fatal(err)
			}
		}
		return
	}
	b.Fatal("no good fixture row")
}

func BenchmarkSurfaceTensionGo(b *testing.B) {
	benchmark(b, "surface_tension", steam.SurfaceTension[float64])
}
func BenchmarkSurfaceTensionCgo(b *testing.B) { benchmark(b, "surface_tension", SurfaceTension) }
func BenchmarkB23PressureGo(b *testing.B)     { benchmark(b, "b23_pressure", steam.B23Pressure[float64]) }
func BenchmarkB23PressureCgo(b *testing.B)    { benchmark(b, "b23_pressure", B23Pressure) }

// Given C status kinds and positions, decoding preserves core errors and names other statuses.
func TestStatusErrors(t *testing.T) {
	for code, want := range map[int32]string{0: "-", 257: "InvalidInput:rho", 513: "InvalidInput:t", 258: "OutOfRange:rho", 3: "NoValue", 4: "null_pointer", 5: "panic", 6: "unknown_error", 7: "unknown"} {
		err := statusError(code, "", "reason", []string{"rho", "t"})
		if !strings.Contains(errorKind(err), want) || (err != nil && !strings.Contains(err.Error(), "reason")) {
			t.Errorf("code %d: got %v, want %s and reason", code, err, want)
		}
	}
}
