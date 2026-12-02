//go:build cgo

package steamcgo

import (
	"errors"
	"math"
	"strings"
	"sync"
	"testing"

	steam "github.com/ricemath/ricemath-steam-rust/go"
	"github.com/ricemath/ricemath-steam-rust/go/internal/fixture"
)

type agreementCall[T steam.Float] struct {
	name         string
	pure, native func([]T) (any, error)
}

func one[T steam.Float, V any](f func(T) (V, error)) func([]T) (any, error) {
	return func(a []T) (any, error) { return f(a[0]) }
}

func two[T steam.Float, V any](f func(T, T) (V, error)) func([]T) (any, error) {
	return func(a []T) (any, error) { return f(a[0], a[1]) }
}

func TestAgreement(t *testing.T) {
	t.Run("f64", func(t *testing.T) {
		agreement(t, "values.tsv", math.Nextafter(1, 2)-1, []agreementCall[float64]{
			{"region1", two(steam.Region1[float64]), two(Region1)},
			{"region2", two(steam.Region2[float64]), two(Region2)},
			{"region3", two(steam.Region3[float64]), two(Region3)},
			{"region5", two(steam.Region5[float64]), two(Region5)},
			{"state_pt", two(steam.StatePt[float64]), two(StatePt)},
			{"saturated_liquid", one(steam.SaturatedLiquid[float64]), one(SaturatedLiquid)},
			{"saturated_vapor", one(steam.SaturatedVapor[float64]), one(SaturatedVapor)},
			{"saturation_pressure", one(steam.SaturationPressure[float64]), one(SaturationPressure)},
			{"saturation_temperature", one(steam.SaturationTemperature[float64]), one(SaturationTemperature)},
			{"b23_pressure", one(steam.B23Pressure[float64]), one(B23Pressure)},
			{"b23_temperature", one(steam.B23Temperature[float64]), one(B23Temperature)},
			{"surface_tension", one(steam.SurfaceTension[float64]), one(SurfaceTension)},
			{"viscosity", two(steam.Viscosity[float64]), two(Viscosity)},
			{"thermal_conductivity_background", two(steam.ThermalConductivityBackground[float64]), two(ThermalConductivityBackground)},
			{"region_of", two(steam.RegionOf[float64]), two(RegionOf)},
		})
	})
	t.Run("f32", func(t *testing.T) {
		agreement(t, "values_f32.tsv", float64(math.Nextafter32(1, 2)-1), []agreementCall[float32]{
			{"region1", two(steam.Region1[float32]), two(Region1F32)},
			{"region2", two(steam.Region2[float32]), two(Region2F32)},
			{"region3", two(steam.Region3[float32]), two(Region3F32)},
			{"region5", two(steam.Region5[float32]), two(Region5F32)},
			{"state_pt", two(steam.StatePt[float32]), two(StatePtF32)},
			{"saturated_liquid", one(steam.SaturatedLiquid[float32]), one(SaturatedLiquidF32)},
			{"saturated_vapor", one(steam.SaturatedVapor[float32]), one(SaturatedVaporF32)},
			{"saturation_pressure", one(steam.SaturationPressure[float32]), one(SaturationPressureF32)},
			{"saturation_temperature", one(steam.SaturationTemperature[float32]), one(SaturationTemperatureF32)},
			{"b23_pressure", one(steam.B23Pressure[float32]), one(B23PressureF32)},
			{"b23_temperature", one(steam.B23Temperature[float32]), one(B23TemperatureF32)},
			{"surface_tension", one(steam.SurfaceTension[float32]), one(SurfaceTensionF32)},
			{"viscosity", two(steam.Viscosity[float32]), two(ViscosityF32)},
			{"thermal_conductivity_background", two(steam.ThermalConductivityBackground[float32]), two(ThermalConductivityBackgroundF32)},
			{"region_of", two(steam.RegionOf[float32]), two(RegionOfF32)},
		})
	})
}

func number(t testing.TB, s string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		t.Fatalf("number %q: %v", s, err)
	}
	return v
}

func field[T steam.Float](t testing.TB, v any, name string) float64 {
	t.Helper()
	switch x := v.(type) {
	case T:
		return float64(x)
	case steam.Region:
		return float64(x)
	case steam.State[T]:
		fields := map[string]T{"p": x.P, "t": x.T, "rho": x.Rho, "v": x.V, "u": x.U, "h": x.H, "s": x.S, "cp": x.Cp, "cv": x.Cv, "w": x.W}
		if y, ok := fields[name]; ok {
			return float64(y)
		}
	}
	t.Fatalf("unknown output %T field %q", v, name)
	return 0
}

func errorKind(err error) string {
	if err == nil {
		return "-"
	}
	var invalid *steam.InvalidInputError
	var outside *steam.OutOfRangeError
	var missing *steam.NoValueError
	switch {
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

// Given both backends and generated rows, every result meets its oracle and agreement bounds.
func agreement[T steam.Float](t *testing.T, file string, eps float64, calls []agreementCall[T]) {
	table, err := fixture.Read("../../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	total, equal := 0, 0
	for _, call := range calls {
		t.Run(call.name, func(t *testing.T) {
			count := 0
			for _, r := range table.Rows {
				key, part, _ := strings.Cut(r[0], ".")
				if key != call.name {
					continue
				}
				count++
				args := []T{T(number(t, r[1]))}
				if r[2] != "-" {
					args = append(args, T(number(t, r[2])))
				}
				pure, pe := call.pure(args)
				native, ne := call.native(args)
				if errorKind(pe) != r[3] || errorKind(ne) != r[3] {
					t.Fatalf("%s %v: want %s, Go %v, cgo %v", r[0], args, r[3], pe, ne)
				}
				if pe != nil {
					if pe.Error() != ne.Error() {
						t.Fatalf("error detail: Go %v, cgo %v", pe, ne)
					}
					continue
				}
				a, b := field[T](t, pure, part), field[T](t, native, part)
				oracle := number(t, r[4])
				bound := float64(number(t, r[6])*eps) * number(t, r[5])
				if !(math.Abs(a-oracle) <= bound && math.Abs(b-oracle) <= bound && math.Abs(a-b) <= 2*bound) {
					t.Fatalf("%s %v: Go %g cgo %g oracle %g bound %g", r[0], args, a, b, oracle, bound)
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
	t.Logf("equal bits: %d / %d successful rows", equal, total)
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
