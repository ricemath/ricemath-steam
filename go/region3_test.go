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

func TestRegion3InputChecks(t *testing.T) {
	var invalid *InvalidInputError
	var outside *OutOfRangeError
	_, err := Region3(0.0, 700.0)
	expect(t, errors.As(err, &invalid) && invalid.Name == "rho", err)
	_, err = Region3(500.0, 900.0)
	expect(t, errors.As(err, &outside) && outside.Name == "t", err)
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
