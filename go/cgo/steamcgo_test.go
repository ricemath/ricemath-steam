//go:build cgo

package steamcgo

import (
	"errors"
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
	if v.Kind() == reflect.Int32 {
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
	for _, precision := range []struct {
		file   string
		eps    float64
		offset int
	}{
		{"values.tsv", math.Nextafter(1, 2) - 1, 0},
		{"values_f32.tsv", float64(math.Nextafter32(1, 2) - 1), 2},
	} {
		table, err := fixture.Read("../../tests/fixtures/" + precision.file)
		if err != nil {
			t.Fatal(err)
		}
		total, equal := 0, 0
		for _, call := range []struct {
			name      string
			functions [4]any
		}{
			{"region1", [4]any{steam.Region1[float64], Region1, steam.Region1[float32], Region1F32}},
			{"region2", [4]any{steam.Region2[float64], Region2, steam.Region2[float32], Region2F32}},
			{"region3", [4]any{steam.Region3[float64], Region3, steam.Region3[float32], Region3F32}},
			{"region5", [4]any{steam.Region5[float64], Region5, steam.Region5[float32], Region5F32}},
			{"state_pt", [4]any{steam.StatePt[float64], StatePt, steam.StatePt[float32], StatePtF32}},
			{"saturated_liquid", [4]any{steam.SaturatedLiquid[float64], SaturatedLiquid, steam.SaturatedLiquid[float32], SaturatedLiquidF32}},
			{"saturated_vapor", [4]any{steam.SaturatedVapor[float64], SaturatedVapor, steam.SaturatedVapor[float32], SaturatedVaporF32}},
			{"saturation_pressure", [4]any{steam.SaturationPressure[float64], SaturationPressure, steam.SaturationPressure[float32], SaturationPressureF32}},
			{"saturation_temperature", [4]any{steam.SaturationTemperature[float64], SaturationTemperature, steam.SaturationTemperature[float32], SaturationTemperatureF32}},
			{"b23_pressure", [4]any{steam.B23Pressure[float64], B23Pressure, steam.B23Pressure[float32], B23PressureF32}},
			{"b23_temperature", [4]any{steam.B23Temperature[float64], B23Temperature, steam.B23Temperature[float32], B23TemperatureF32}},
			{"surface_tension", [4]any{steam.SurfaceTension[float64], SurfaceTension, steam.SurfaceTension[float32], SurfaceTensionF32}},
			{"viscosity", [4]any{steam.Viscosity[float64], Viscosity, steam.Viscosity[float32], ViscosityF32}},
			{"thermal_conductivity_background", [4]any{steam.ThermalConductivityBackground[float64], ThermalConductivityBackground, steam.ThermalConductivityBackground[float32], ThermalConductivityBackgroundF32}},
			{"region_of", [4]any{steam.RegionOf[float64], RegionOf, steam.RegionOf[float32], RegionOfF32}},
		} {
			t.Run(precision.file+"/"+call.name, func(t *testing.T) {
				count := 0
				for _, row := range table.Rows {
					key, part, _ := strings.Cut(row[0], ".")
					if key != call.name {
						continue
					}
					count++
					a, pe := invokeTest(t, call.functions[precision.offset], row, part)
					b, ne := invokeTest(t, call.functions[precision.offset+1], row, part)
					if errorKind(pe) != row[3] || errorKind(ne) != row[3] {
						t.Fatalf("%v: want %s, Go %v, cgo %v", row[:3], row[3], pe, ne)
					}
					if pe != nil {
						if pe.Error() != ne.Error() {
							t.Fatalf("error detail: Go %v, cgo %v", pe, ne)
						}
						continue
					}
					oracle := number(t, row[4])
					bound := float64(number(t, row[6])*precision.eps) * number(t, row[5])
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
		t.Logf("%s equal bits: %d / %d successful rows", precision.file, equal, total)
	}
}

// Given eight simultaneous callers, values and error details belong to each call.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for j := range 100 {
				p, temp := float64(i+1), float64(300+j)
				switch i % 3 {
				case 0:
					p = math.NaN()
				case 1:
					temp = -1
				}
				want, we := steam.Region1(p, temp)
				got, ge := Region1(p, temp)
				if errorKind(we) != errorKind(ge) || (we != nil && we.Error() != ge.Error()) || (we == nil && math.Abs(want.H-got.H) > 1e-8) {
					t.Errorf("caller %d iteration %d: want %v %v, got %v %v", i, j, want, we, got, ge)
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
	for _, tc := range []struct {
		code        int32
		field, want string
	}{
		{0, "", "-"},
		{257, "", "InvalidInput:rho"},
		{513, "", "InvalidInput:t"},
		{258, "t", "OutOfRange:t"},
		{2, "p", "OutOfRange:p"},
		{3, "", "NoValue"},
	} {
		err := statusError(tc.code, tc.field, "reason", []string{"rho", "t"})
		if errorKind(err) != tc.want {
			t.Errorf("code %d: got %v, want %s", tc.code, err, tc.want)
		}
		if err != nil && !strings.Contains(err.Error(), "reason") {
			t.Errorf("missing reason: %v", err)
		}
	}
	for _, tc := range []struct {
		code int32
		name string
	}{
		{4, "null_pointer"}, {5, "panic"}, {6, "unknown_error"}, {7, "unknown"},
	} {
		err := statusError(tc.code, "", "reason", nil)
		if err == nil || !strings.Contains(err.Error(), tc.name) {
			t.Errorf("code %d: %v", tc.code, err)
		}
	}
}
