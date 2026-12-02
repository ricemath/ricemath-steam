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

// oracleReplay replays a table of tests/data: argument columns, error column,
// then o, scale and k (bound k*scale*eps). It returns the rows and error rows.
func oracleReplay[T Float](t *testing.T, file string, nargs int, call func(name string, a []T) (State[T], error)) replayReport {
	t.Helper()
	var rep replayReport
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
		y, o := stateField(got, field), number(t, r[nargs+2])
		bound := number(t, r[nargs+3]) * number(t, r[nargs+4]) * epsilon[T]()
		expect(t, err == nil && math.Abs(y-o) <= bound, r, y, o, bound, err)
	}
	t.Logf("%s replay: %+v", file, rep)
	return rep
}

func oracleF[T Float](t *testing.T) {
	t.Helper()
	rep := oracleReplay(t, "region3_pt", 2, func(_ string, a []T) (State[T], error) { return Region3Pt(a[0], a[1]) })
	expect(t, rep.Rows == 197 && rep.Errors == 22, rep)
	rep = oracleReplay(t, "saturation_region3", 1, func(name string, a []T) (State[T], error) {
		if name == "saturated_liquid_region3" {
			return SaturatedLiquidRegion3(a[0])
		}
		return SaturatedVaporRegion3(a[0])
	})
	expect(t, rep.Rows == 88 && rep.Errors == 8, rep)
}

func TestRegion3PtAndSaturatedOracleF64(t *testing.T) { oracleF[float64](t) }
func TestRegion3PtAndSaturatedOracleF32(t *testing.T) { oracleF[float32](t) }

func TestRegion3InputChecks(t *testing.T) {
	var invalid *InvalidInputError
	var outside *OutOfRangeError
	_, err := Region3(0.0, 700.0)
	expect(t, errors.As(err, &invalid) && invalid.Name == "rho", err)
	_, err = Region3(500.0, 900.0)
	expect(t, errors.As(err, &outside) && outside.Name == "t", err)
	s, err := Region3(500.0, 650.0)
	expect(t, err == nil && s.Cp > s.Cv && math.Abs(s.V*s.Rho-1) <= 1e-15, s, err)
	back, err := Region3Pt(s.P, s.T)
	expect(t, err == nil && math.Abs(back.Rho-500) <= 1e-6, back, err)
}
