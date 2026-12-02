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

// Given points in regions 1, 2 and 5, when StatePt runs, then every field matches its region.
func TestStatePtMatchesRegion(t *testing.T) {
	for _, c := range []struct {
		p, temp float64
		f       func(float64, float64) (State[float64], error)
	}{{3, 300, Region1[float64]}, {0.1, 500, Region2[float64]}, {0.5, 1500, Region5[float64]}} {
		got, err := StatePt(c.p, c.temp)
		want, e := c.f(c.p, c.temp)
		if err != nil || e != nil || got != want {
			t.Fatalf("%v: got %+v, want %+v, errors %v %v", c, got, want, err, e)
		}
	}
}

// Given saturation temperatures, when both phases run, then pressure and temperature agree and vapor enthalpy is greater.
func TestSaturatedLiquidAndVaporSharePressure(t *testing.T) {
	for _, temp := range []float64{300, 450, 600} {
		a, err := SaturatedLiquid(temp)
		b, e := SaturatedVapor(temp)
		if err != nil || e != nil || math.Float64bits(a.P) != math.Float64bits(b.P) || math.Float64bits(a.T) != math.Float64bits(b.T) || b.H <= a.H {
			t.Fatalf("%g: %+v %+v %v %v", temp, a, b, err, e)
		}
	}
}

// Given invalid inputs and boundary points, when selectors run, then error kind and argument name match Rust.
func TestRegionOfErrorOrderAndBoundaries(t *testing.T) {
	for _, c := range []struct {
		p, temp float64
		want    string
	}{{math.NaN(), math.NaN(), "InvalidInput:p"}, {101, math.NaN(), "OutOfRange:p"}, {1, 0, "InvalidInput:t"}, {1, 272, "OutOfRange:t"}, {60, 1500, "OutOfRange:p"}, {60, 2300, "OutOfRange:t"}} {
		_, err := RegionOf(c.p, c.temp)
		if !errorMatches(c.want, err) {
			t.Errorf("%v: %v", c, err)
		}
	}
	_, err := StatePt(50., 700.)
	if !errorMatches("OutOfRange:p", err) {
		t.Fatal(err)
	}
	_, err = SaturatedLiquid(630.)
	if !errorMatches("OutOfRange:t", err) {
		t.Fatal(err)
	}
	for _, c := range []struct {
		p, temp float64
		want    Region
	}{{satPressure64(300), 300, RegionOne}, {math.Nextafter(satPressure64(300), 0), 300, RegionTwo}, {b23Pressure(700), 700, RegionThree}, {math.Nextafter(b23Pressure(700), 0), 700, RegionTwo}, {50, math.Nextafter(1073.15, 0), RegionTwo}, {50, 1073.15, RegionFive}} {
		got, e := RegionOf(c.p, c.temp)
		if e != nil || got != c.want {
			t.Fatalf("%v: %v %v", c, got, e)
		}
	}
	for r, name := range map[Region]string{RegionOne: "One", RegionTwo: "Two", RegionThree: "Three", RegionFive: "Five", Region(0): "Region(0)"} {
		if r.String() != name {
			t.Fatalf("%d: %s", r, r)
		}
	}
}

// Given release states, when coefficients run, then cp-cv satisfies its thermodynamic identity.
func TestThermalCoefficientsReleaseHeatCapacityIdentity(t *testing.T) {
	count := 0
	for _, c := range rows[float64](t) {
		if (c[0] != "region1.h" && c[0] != "region2.h") || c[7] == "-" {
			continue
		}
		p, temp := number(t, c[1]), number(t, c[2])
		st, err := StatePt(p, temp)
		z, e := ThermalCoefficientsPt(p, temp)
		if err != nil || e != nil || math.Abs(st.Cp-st.Cv-1000*temp*st.V*z[0]*z[0]/z[1]) >= 1e-9 {
			t.Fatalf("%v: %+v %v %v", c[:3], z, err, e)
		}
		count++
	}
	if count != 6 {
		t.Fatalf("release count: %d", count)
	}
}

// Given liquid near its density maximum and dilute steam, when evaluated, then expansion and ideal-gas limits hold.
func TestThermalCoefficientsPhysicalProperties(t *testing.T) {
	for _, c := range []struct {
		temp     float64
		negative bool
	}{{275, true}, {300, false}} {
		z, err := ThermalCoefficientsPt(0.1, c.temp)
		if err != nil || (z[0] < 0) != c.negative {
			t.Fatalf("%v: %v %v", c, z, err)
		}
	}
	z, err := ThermalCoefficientsPt(0.001, 1000.)
	if err != nil || math.Abs(1000*z[0]-1) >= 1e-4 || math.Abs(0.001*z[1]-1) >= 1e-4 || math.Abs(0.001*z[2]/1000) >= 1e-4 {
		t.Fatalf("%v %v", z, err)
	}
}

// Given ordered qualities, when mixtures are inverted, then quality returns and all properties rise.
func TestQualityPhQualityPsMixtureRoundTrips(t *testing.T) {
	for _, p := range []float64{0.001, 0.1, 1, 5, 10, 16} {
		previous, err := WetPropertiesPx(p, 0.)
		if err != nil {
			t.Fatal(err)
		}
		for _, x := range []float64{0.25, 0.5, 0.9, 1} {
			z, e := WetPropertiesPx(p, x)
			if e != nil {
				t.Fatal(e)
			}
			h, errH := QualityPh(p, z[2])
			s, errS := QualityPs(p, z[3])
			if errH != nil || errS != nil || math.Abs(h-x) >= 1e-9 || math.Abs(s-x) >= 1e-9 {
				t.Fatalf("p=%g x=%g: h=%g s=%g %v %v", p, x, h, s, errH, errS)
			}
			for i, v := range z {
				if v <= previous[i] {
					t.Fatalf("p=%g x=%g component %d did not rise", p, x, i)
				}
			}
			previous = z
		}
	}
}

// Given inclusive wet-pressure bounds, when mixing, then both float types accept them.
func TestQualityWetErrorNamesAndBoundaries(t *testing.T) {
	for _, temp := range []float64{273.15, 623.15} {
		p, err := SaturationPressure(temp)
		if err != nil {
			t.Fatal(err)
		}
		if _, err = WetPropertiesPx(p, 0.5); err != nil {
			t.Fatal(err)
		}
		if _, err = WetPropertiesPx(float32(p), float32(0.5)); err != nil {
			t.Fatal(err)
		}
	}
}

// Given printed release temperatures, when enthalpy is clamped to the strict dome, then endpoint quality agrees within 1e-6.
func TestQualityPhReleaseEndpoints(t *testing.T) {
	count := 0
	for _, c := range rows[float64](t) {
		if c[0] != "saturation_temperature" || c[7] == "-" {
			continue
		}
		p, temp := number(t, c[1]), number(t, c[7])
		lo, err := WetPropertiesPx(p, 0.)
		hi, e := WetPropertiesPx(p, 1.)
		if err != nil || e != nil {
			t.Fatalf("%v %v", err, e)
		}
		a, err := SaturatedLiquid(temp)
		b, e := SaturatedVapor(temp)
		if err != nil || e != nil {
			t.Fatalf("%v %v", err, e)
		}
		for i, st := range []State[float64]{a, b} {
			h := min(hi[2], max(lo[2], st.H))
			x, err := QualityPh(p, h)
			if err != nil || math.Abs(st.H-h)/(hi[2]-lo[2]) >= 1e-6 || math.Abs(x-float64(i)) >= 1e-6 {
				t.Fatalf("%g: %g %v", p, x, err)
			}
		}
		count++
	}
	if count != 3 {
		t.Fatalf("release count: %d", count)
	}
}
