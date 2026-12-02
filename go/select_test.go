package steam

import (
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// Given shared reference rows, when selectors run, then routes O, T and P and error names agree.
func TestRegionSelectReplay(t *testing.T) {
	t.Run("f64", selectReplay[float64])
	t.Run("f32", selectReplay[float32])
}

func selectReplay[T Float](t *testing.T) {
	r := replay2(t, "region_of", func(p, temp T) (T, error) { v, err := RegionOf(p, temp); return T(v), err })
	wantErrors := 19
	if is32[T]() {
		wantErrors = 22
	}
	checkSelectReport(t, "region_of", r, 264, wantErrors)
	for _, c := range []struct {
		key string
		f   func(T, T) (State[T], error)
	}{{"state_pt", StatePt[T]}} {
		r = replay2(t, c.key, c.f)
		wantErrors = 160
		if is32[T]() {
			wantErrors = 200
		}
		checkSelectReport(t, c.key, r, 1104, wantErrors)
	}
	for _, c := range []struct {
		key string
		f   func(T) (State[T], error)
	}{{"saturated_liquid", SaturatedLiquid[T]}, {"saturated_vapor", SaturatedVapor[T]}} {
		checkSelectReport(t, c.key, replay1(t, c.key, c.f), 152, 56)
	}
}

func checkSelectReport(t *testing.T, key string, r replayReport, count, errors int) {
	t.Helper()
	t.Logf("%s: %+v", key, r)
	if r.Rows != count || r.Errors != errors || r.TRows != 0 {
		t.Fatalf("%s: counts %+v, want %d/%d/0", key, r, count, errors)
	}
}

func selectData[T Float](t *testing.T, key string) [][]string {
	t.Helper()
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	data, err := os.ReadFile(filepath.Clean("../tests/data/" + key + suffix))
	if err != nil {
		t.Fatal(err)
	}
	var result [][]string
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if !strings.HasPrefix(line, "#") {
			result = append(result, strings.Split(line, "\t"))
		}
	}
	return result
}

// Given inverse oracle rows, when StatePh and StatePs run, then fields meet bounds and monotonicity.
func TestStatePhStatePsOracle(t *testing.T) {
	t.Run("f64", inverseReplay[float64])
	t.Run("f32", inverseReplay[float32])
}

func inverseReplay[T Float](t *testing.T) {
	var r replayReport
	last := make(map[string][2]float64)
	for _, c := range selectData[T](t, "state_ph")[1:] {
		r.Rows++
		p, y := T(number(t, c[1])), T(number(t, c[2]))
		key, field, _ := strings.Cut(c[0], ".")
		f := StatePh[T]
		if key == "state_ps" {
			f = StatePs[T]
		}
		got, err := f(p, y)
		if c[3] != "-" {
			r.Errors++
			if !errorMatches(c[3], err) {
				t.Errorf("%v: %v", c[:4], err)
			}
			continue
		}
		if err != nil {
			t.Fatalf("%v: %v", c[:4], err)
		}
		v := stateField(got, field)
		bound := number(t, c[6]) * epsilon[T]() * number(t, c[5])
		if !(math.Abs(v-number(t, c[4])) <= bound) || !monotonic(c, v, bound, last) {
			t.Errorf("%v: got %g bound %g", c, v, bound)
		}
	}
	t.Logf("inverse: %+v", r)
	if r.Rows != 642 {
		t.Fatalf("inverse rows: %d", r.Rows)
	}
}

// Given thermal oracle rows, when coefficients run, then each component and error matches.
func TestThermalCoefficientsOracle(t *testing.T) {
	t.Run("f64", thermalReplay[float64])
	t.Run("f32", thermalReplay[float32])
}

func thermalReplay[T Float](t *testing.T) {
	var r replayReport
	for _, c := range selectData[T](t, "thermal_coefficients") {
		r.Rows++
		got, err := ThermalCoefficientsPt(T(number(t, c[1])), T(number(t, c[2])))
		if c[3] != "-" {
			r.Errors++
			if !errorMatches(c[3], err) {
				t.Errorf("%v: %v", c[:4], err)
			}
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		for i, v := range got {
			j := 4 + 3*i
			bound := number(t, c[j+1]) * number(t, c[j+2]) * epsilon[T]()
			if !(math.Abs(float64(v)-number(t, c[j])) <= bound) || (i == 1 && v <= 0) {
				t.Errorf("%v: component %d got %g", c[:3], i, v)
			}
		}
	}
	count := 42
	if is32[T]() {
		count = 39
	}
	checkSelectReport(t, "thermal", r, count, 9)
}

// Given wet oracle cases, when mixing or finding quality, then all fields and error names match.
func TestQualityPhQualityPsWetOracle(t *testing.T) {
	t.Run("f64", wetReplay[float64])
	t.Run("f32", wetReplay[float32])
}

func wetReplay[T Float](t *testing.T) {
	var r replayReport
	for _, row := range selectData[T](t, "wet_steam") {
		for _, text := range strings.Split(row[1], ";") {
			c := strings.Split(text, ",")
			p := T(number(t, c[0]))
			r.Rows++
			if len(c) == 3 {
				r.Errors++
				_, err := wetCase(row[0], p, T(number(t, c[1])), 0)
				if !errorMatches(c[2], err) {
					t.Errorf("%s %s: %v", row[0], text, err)
				}
				continue
			}
			for i := 2; i < len(c); i += 4 {
				arg := c[i]
				if row[0] == "wet_properties_px" {
					arg = c[1]
				}
				v, err := wetCase(row[0], p, T(number(t, arg)), (i-2)/4)
				if err != nil {
					t.Fatalf("%s %s: %v", row[0], text, err)
				}
				bound := number(t, c[i+2]) * epsilon[T]() * number(t, c[i+3])
				if !(math.Abs(float64(v)-number(t, c[i+1])) <= bound) {
					t.Errorf("%s %s: got %g bound %g", row[0], text, v, bound)
				}
			}
		}
	}
	t.Logf("wet: %+v", r)
	if r.Rows-r.Errors != 90 || r.Errors != 34 {
		t.Fatalf("wet counts: %+v", r)
	}
}

func wetCase[T Float](name string, p, y T, component int) (T, error) {
	switch name {
	case "quality_ph":
		return QualityPh(p, y)
	case "quality_ps":
		return QualityPs(p, y)
	default:
		v, err := WetPropertiesPx(p, y)
		return v[component], err
	}
}

