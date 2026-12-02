package steam

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestRegion3ReplayF64(t *testing.T) { region3Replay[float64](t) }
func TestRegion3ReplayF32(t *testing.T) { region3Replay[float32](t) }

func region3Replay[T Float](t *testing.T) {
	t.Helper()
	rep := replay2(t, "region3", Region3[T])
	t.Logf("region3 replay: %+v", rep)
	rep.Worst = 0
	expect(t, rep == replayReport{Rows: 784, Errors: 96, TRows: 18}, rep)
}

// oracleReplay replays a table of tests/data: the argument columns, the error
// column, then o, scale and k (bound k*scale*eps); a table with the mono
// columns checks that each "up" group rises in both the first argument and
// the value. The result counts rows, error rows and checked pairs (TRows).
func oracleReplay[T Float](t *testing.T, file string, nargs int, call func(name string, a []T) (State[T], error)) replayReport {
	t.Helper()
	var rep replayReport
	groups := map[string][2]float64{}
	for _, r := range dataRows[T](t, file) {
		args := make([]T, nargs)
		for i := range args {
			args[i] = fromF64[T](number(t, r[1+i]))
		}
		name, field, _ := strings.Cut(r[0], ".")
		got, err := call(name, args)
		rep.Rows++
		if want := r[nargs+1]; want != "-" {
			rep.Errors++
			expect(t, errorMatches(want, err), r, err)
			continue
		}
		expect(t, err == nil, r, err)
		y, o := stateField(got, field), number(t, r[nargs+2])
		bound := number(t, r[nargs+3]) * number(t, r[nargs+4]) * epsilon[T]()
		expect(t, math.Abs(y-o) <= bound, r, y, o, bound)
		if bound > 0 {
			rep.Worst = math.Max(rep.Worst, math.Abs(y-o)/bound)
		}
		if len(r) == 11 && r[9] == "up" {
			old, ok := groups[r[10]]
			groups[r[10]] = [2]float64{float64(args[0]), y}
			if ok {
				expect(t, float64(args[0]) > old[0] && y > old[1], r)
				rep.TRows++
			}
		}
	}
	return rep
}

func region3PtReplay[T Float](t *testing.T) {
	t.Helper()
	rep := oracleReplay(t, "region3_pt", 2, func(_ string, a []T) (State[T], error) { return Region3Pt(a[0], a[1]) })
	t.Logf("region3_pt replay: %+v", rep)
	expect(t, rep.Rows == 197 && rep.Errors == 22 && rep.TRows == 28, rep)
}

func TestRegion3PtOracleF64(t *testing.T) { region3PtReplay[float64](t) }
func TestRegion3PtOracleF32(t *testing.T) { region3PtReplay[float32](t) }

func saturatedReplay[T Float](t *testing.T) {
	t.Helper()
	rep := oracleReplay(t, "saturation_region3", 1, func(name string, a []T) (State[T], error) {
		if name == "saturated_liquid_region3" {
			return SaturatedLiquidRegion3(a[0])
		}
		expect(t, name == "saturated_vapor_region3", name)
		return SaturatedVaporRegion3(a[0])
	})
	t.Logf("saturation_region3 replay: %+v", rep)
	expect(t, rep.Rows == 88 && rep.Errors == 8, rep)
}

func TestSaturatedLiquidRegion3OracleF64(t *testing.T) { saturatedReplay[float64](t) }
func TestSaturatedVaporRegion3OracleF32(t *testing.T)  { saturatedReplay[float32](t) }

func TestRegion3ThermodynamicIdentities(t *testing.T) {
	for _, c := range [][2]float64{{500, 650}, {200, 650}, {500, 750}} {
		s, err := Region3(c[0], c[1])
		expect(t, err == nil, c, err)
		energy := s.U + 1000*s.P*s.V
		expect(t, math.Abs(s.H-energy) <= 1e-12*math.Abs(s.H), c, s.H, energy)
		expect(t, s.Cp > s.Cv && s.Cv > 0, c)
		expect(t, s.Rho == c[0] && s.T == c[1], c)
		expect(t, math.Abs(s.V*s.Rho-1) <= 1e-15, c)
	}
}

func TestRegion3PressureRisesWithDensity(t *testing.T) {
	previous := math.Inf(-1)
	for _, rho := range []float64{100, 300, 500, 700} {
		s, err := Region3(rho, 700.0)
		expect(t, err == nil && s.P > previous, rho, err)
		previous = s.P
	}
}

func TestRegion3InputChecks(t *testing.T) {
	var invalid *InvalidInputError
	var outside *OutOfRangeError
	_, err := Region3(0.0, 700.0)
	expect(t, errors.As(err, &invalid) && invalid.Name == "rho", err)
	_, err = Region3(500.0, 900.0)
	expect(t, errors.As(err, &outside) && outside.Name == "t", err)
}

func TestRegion3F32IsTheRoundedF64(t *testing.T) {
	narrow, err1 := Region3(float32(500), float32(650))
	wide, err2 := Region3(500.0, 650.0)
	expect(t, err1 == nil && err2 == nil, err1, err2)
	expect(t, narrow.P == float32(wide.P) && narrow.W == float32(wide.W), narrow, wide)
}

func TestRegion3F32RangeBounds(t *testing.T) {
	for _, temp := range []float32{623.15, 863.15} {
		_, err := Region3(float32(500), temp)
		expect(t, err == nil, temp, err)
	}
}

func region3RoundTrips[T Float](t *testing.T) int {
	count := 0
	for _, r := range rows[float64](t) {
		if r[0] != "region3.p" || r[7] == "-" || number(t, r[2]) < 647.096 {
			continue
		}
		rho, temp := number(t, r[1]), number(t, r[2])
		s, err := Region3(fromF64[T](rho), fromF64[T](temp))
		expect(t, err == nil, r, err)
		got, err := Region3Pt(s.P, s.T)
		expect(t, err == nil, r, err)
		expect(t, math.Abs(float64(got.Rho)-rho) <= math.Max(256*epsilon[T]()*rho, 1e-8), r, got.Rho)
		count++
	}
	return count
}

func TestRegion3PtReleaseRoundTrips(t *testing.T) {
	expect(t, region3RoundTrips[float64](t) == 3 && region3RoundTrips[float32](t) == 3, "round trip count")
}

func TestRegion3PtBoundariesAndPressureField(t *testing.T) {
	for _, temp := range []float64{647.096, 650, 700, 800} {
		b23, err := B23Pressure(temp)
		expect(t, err == nil, temp, err)
		for _, p := range []float64{b23, 100} {
			s, err := Region3Pt(p, temp)
			expect(t, err == nil && math.Abs(s.P-p) < 1e-9, p, temp, err)
			again, err := Region3(s.Rho, temp)
			expect(t, err == nil && s.P == again.P, p, temp, err)
		}
	}
	_, err := Region3Pt(float32(100), float32(647.096))
	expect(t, err == nil, err)
	var outside *OutOfRangeError
	_, err = Region3Pt(101.0, math.NaN())
	expect(t, errors.As(err, &outside) && outside.Name == "p", err)
}

// The saturated states of Region 1 and Region 2 at 623.15 K are the older
// functions saturated_liquid and saturated_vapor of the Rust crate.
func TestSaturatedLiquidRegion3RouteTAgreesWithRegion1And2(t *testing.T) {
	temp := 623.15
	p, err := SaturationPressure(temp)
	expect(t, err == nil, err)
	liquid, err1 := Region1(p, temp)
	vapor, err2 := Region2(p, temp)
	l3, err3 := SaturatedLiquidRegion3(temp)
	v3, err4 := SaturatedVaporRegion3(temp)
	expect(t, err1 == nil && err2 == nil && err3 == nil && err4 == nil, err1, err2, err3, err4)
	for _, pair := range [][2]State[float64]{{l3, liquid}, {v3, vapor}} {
		a, b := pair[0], pair[1]
		expect(t, math.Abs(a.Rho-b.Rho) <= 2e-4*b.Rho, "rho", a.Rho, b.Rho)
		expect(t, math.Abs(a.H-b.H) <= 2e-4*b.H, "h", a.H, b.H)
		expect(t, math.Abs(a.S-b.S) <= 2e-4*b.S, "s", a.S, b.S)
	}
}

func TestSaturatedLiquidRegion3RouteOrdersAndMonotony(t *testing.T) {
	var rl, rv, d float64
	for i := 0; i <= 47; i++ {
		temp := 623.15 + float64(i)*0.5
		l, err1 := SaturatedLiquidRegion3(temp)
		v, err2 := SaturatedVaporRegion3(temp)
		expect(t, err1 == nil && err2 == nil, temp, err1, err2)
		expect(t, l.Rho > 322 && 322 > v.Rho, temp)
		dh := v.H - l.H
		if i > 0 {
			expect(t, l.Rho < rl && v.Rho > rv && dh < d, temp)
		}
		rl, rv, d = l.Rho, v.Rho, dh
	}
}
