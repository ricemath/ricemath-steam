package steam

import (
	"math"
	"testing"
)

// Given generated fixtures, when both types replay, then routes O, T, P and named errors pass.
func replayPart3[T Float](t *testing.T, printed [3]int) {
	t.Helper()
	reports := []replayReport{replay2(t, "thermal_conductivity_background", ThermalConductivityBackground[T]), replay2(t, "region1", Region1[T]), replay2(t, "region2", Region2[T])}
	for i, r := range reports {
		t.Logf("part3 %s function %d: %+v", fileOf[T](), i, r)
		expect(t, r.Rows == [3]int{92, 1224, 1416}[i] && r.Errors == [3]int{11, 104, 104}[i] && r.TRows == printed[i], r)
	}
}

func TestRegion1Region2ThermalConductivityBackgroundReplayF64(t *testing.T) {
	replayPart3[float64](t, [3]int{4, 18, 18})
}

func TestRegion1Region2ThermalConductivityBackgroundReplayF32(t *testing.T) {
	replayPart3[float32](t, [3]int{0, 18, 6})
}

// Given dilute gas and a density grid, when evaluated, then values rise with t and stay positive and finite.
func conductivityProperties[T Float](t *testing.T) {
	t.Helper()
	var previous T
	for temp := 300.; temp <= 1100; temp += 100 {
		y, err := ThermalConductivityBackground(T(0), T(temp))
		expect(t, err == nil && y > previous, temp, y, err)
		previous = y
	}
	for _, rho := range []float64{0, 1, 500, 1000} {
		for _, temp := range []float64{273.15, 300, 600, 900, 1173.15} {
			y, err := ThermalConductivityBackground(T(rho), T(temp))
			expect(t, err == nil && isFinite(y) && y > 0, rho, temp, y, err)
		}
	}
}

func TestThermalConductivityBackgroundProperties(t *testing.T) {
	conductivityProperties[float64](t)
	conductivityProperties[float32](t)
}

// Given invalid inputs, when checked, then the first argument's error kind and name match Rust.
func part3Inputs[T Float](t *testing.T) {
	t.Helper()
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -1} {
		_, err := ThermalConductivityBackground(T(bad), T(math.NaN()))
		expect(t, errorMatches("InvalidInput:rho", err), bad, err)
	}
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -1, 0, 273, 1200} {
		_, err := ThermalConductivityBackground(T(1), T(bad))
		want := "InvalidInput:t"
		if bad == 273 || bad == 1200 {
			want = "OutOfRange:t"
		}
		expect(t, errorMatches(want, err), bad, err)
	}
	_, err := ThermalConductivityBackground(fromF64[T](math.MaxFloat64), T(300))
	expect(t, errorMatches("NoValue", err) || (is32[T]() && errorMatches("InvalidInput:rho", err)), err)
	for i, f := range []func(T, T) (State[T], error){Region1[T], Region2[T]} {
		upper := []float64{623.15, 1073.15}[i]
		for _, tc := range []struct {
			p, temp float64
			want    string
		}{
			{0, 300, "InvalidInput:p"},
			{math.NaN(), math.NaN(), "InvalidInput:p"},
			{math.Inf(1), 300, "InvalidInput:p"},
			{-1, 300, "InvalidInput:p"},
			{100.5, math.NaN(), "OutOfRange:p"},
			{1, upper + 0.05, "OutOfRange:t"},
			{1, 273, "OutOfRange:t"},
			{1, 0, "InvalidInput:t"},
			{1, math.NaN(), "InvalidInput:t"},
			{1, math.Inf(1), "InvalidInput:t"},
		} {
			_, err := f(T(tc.p), T(tc.temp))
			expect(t, errorMatches(tc.want, err), tc, err)
		}
		lowP := []float64{1, 0.000001}[i]
		for _, pair := range [][2]float64{{lowP, 273.15}, {100, upper}} {
			_, err := f(T(pair[0]), T(pair[1]))
			expect(t, err == nil, pair, err)
		}
	}
}

func TestRegion1Region2ThermalConductivityBackgroundInputChecks(t *testing.T) {
	part3Inputs[float64](t)
	part3Inputs[float32](t)
}

// Given liquid and vapor states, when evaluated, then energy, density and heat capacities agree.
func TestRegion1Region2ThermodynamicIdentities(t *testing.T) {
	for i, f := range []func(float64, float64) (State[float64], error){Region1[float64], Region2[float64]} {
		points := [][][2]float64{{{0.1, 300}, {3, 400}, {50, 500}, {100, 623.15}}, {{0.000001, 273.15}, {0.1, 400}, {3, 700}, {30, 900}, {100, 1073.15}}}[i]
		for _, pt := range points {
			s, err := f(pt[0], pt[1])
			expect(t, err == nil, err)
			expect(t, math.Abs(s.H-(s.U+1000*s.P*s.V)) <= 1e-12*math.Abs(s.H), s)
			expect(t, math.Abs(s.Rho*s.V-1) <= 1e-15 && s.Cp > s.Cv && s.Cv > 0, s)
			expect(t, math.Float64bits(s.P) == math.Float64bits(pt[0]) && math.Float64bits(s.T) == math.Float64bits(pt[1]), s)
		}
	}
}

// Given exact inputs, when computed in both types, then every f32 field is the rounded f64 field.
func TestRegion1Region2F32IsTheRoundedF64(t *testing.T) {
	for i, f := range []func(float32, float32) (State[float32], error){Region1[float32], Region2[float32]} {
		p, temp := [2]float32{3, 30}[i], [2]float32{300, 700}[i]
		a, err := f(p, temp)
		expect(t, err == nil, err)
		b, err := []func(float64, float64) (State[float64], error){Region1[float64], Region2[float64]}[i](float64(p), float64(temp))
		expect(t, err == nil, err)
		for _, field := range []string{"p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"} {
			expect(t, math.Float32bits(float32(stateField(a, field))) == math.Float32bits(float32(stateField(b, field))), field, a, b)
		}
	}
}

func TestRegion2EnthalpyRisesWithTemperature(t *testing.T) {
	var previous float64
	for temp := 400.; temp <= 1000; temp += 100 {
		s, err := Region2(0.1, temp)
		expect(t, err == nil && s.H > previous, s, err)
		previous = s.H
	}
}

func TestIntegerPowers(t *testing.T) {
	for _, tc := range []struct {
		x    float64
		n    int
		want float64
	}{{2, 10, 1024}, {2, -3, 0.125}, {7.5, 0, 1}, {-3, 3, -27}} {
		expect(t, math.Float64bits(powi(tc.x, tc.n)) == math.Float64bits(tc.want), tc)
	}
}

func TestSumsAndDerivativesOfASmallTable(t *testing.T) {
	table := []term{{0, 0, 2}, {1, 2, 3}, {3, -1, 5}}
	d := series(table, 2, 4)
	expect(t, d == (derivs{108, 63, 15, 45.5, 13.25, 20.25}), d)
	a, b, c := sums(table[:1], 3)
	expect(t, a == 2 && math.Float64bits(b) == 0 && math.Float64bits(c) == 0, a, b, c)
}
