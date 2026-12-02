package steam

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-steam-rust/go/internal/fixture"
)

func TestRegion5Replay(t *testing.T) {
	t.Run("replay_f64", region5Replay[float64])
	t.Run("replay_f32", region5Replay[float32])
}

func region5Replay[T Float](t *testing.T) {
	t.Helper()
	rep := replay2(t, "region5", Region5[T])
	t.Logf("region5 replay: %+v", rep)
	expect(t, rep.Rows == 584 && rep.Errors == 104 && rep.TRows == 18, rep)
}

// Given the Rust range points, when evaluated, then energy and stability hold.
func TestRegion5ThermodynamicIdentities(t *testing.T) {
	for _, a := range [][2]float64{{1e-6, 1073.15}, {0.5, 1500}, {30, 2000}, {50, 1073.15}, {50, 2273.15}} {
		s, err := Region5(a[0], a[1])
		expect(t, err == nil, a, err)
		energy := s.U + 1000*s.P*s.V
		expect(t, math.Abs(s.H-energy) <= 1e-12*math.Abs(energy), a, s)
		expect(t, s.Cp > s.Cv && s.Cv > 0 && math.Abs(s.Rho*s.V-1) <= 1e-15, a, s)
	}
}

func TestRegion5F32IsTheRoundedF64(t *testing.T) {
	a, err := Region5(float32(30), 1500)
	expect(t, err == nil, err)
	b, err := Region5(30.0, 1500)
	expect(t, err == nil, err)
	expect(t, math.Float32bits(a.H) == math.Float32bits(float32(b.H)), a, b)
	expect(t, math.Float32bits(a.W) == math.Float32bits(float32(b.W)), a, b)
}

// Given invalid inputs, when either forward API runs, then the first error names its input.
func TestRegion5InputChecks(t *testing.T) {
	cases := []struct {
		p, temp float64
		want    string
	}{
		{math.NaN(), math.NaN(), "InvalidInput:p"},
		{51, math.NaN(), "OutOfRange:p"},
		{1, 1073, "OutOfRange:t"},
		{1, 2273.16, "OutOfRange:t"},
		{0, 1500, "InvalidInput:p"},
		{-1, 1500, "InvalidInput:p"},
		{math.Inf(1), 1500, "InvalidInput:p"},
		{1, math.NaN(), "InvalidInput:t"},
		{1, 0, "InvalidInput:t"},
		{1, -1, "InvalidInput:t"},
		{1, math.Inf(1), "InvalidInput:t"},
	}
	for _, c := range cases {
		_, err := Region5(c.p, c.temp)
		expect(t, errorMatches(c.want, err), c, err)
		_, err = Region5ThermalCoefficients(c.p, c.temp)
		expect(t, errorMatches(c.want, err), c, err)
	}
}

func TestRegion5F32RangeBounds(t *testing.T) {
	for _, temp := range []float32{1073.15, 2273.15} {
		for _, p := range []float32{50, 1e-6} {
			_, err := Region5(p, temp)
			expect(t, err == nil, p, temp, err)
			_, err = Region5ThermalCoefficients(p, temp)
			expect(t, err == nil, p, temp, err)
		}
	}
}

func TestRegion5ThermalCoefficientsOracle(t *testing.T) {
	t.Run("oracle_f64", region5CoefficientsReplay[float64])
	t.Run("oracle_f32", region5CoefficientsReplay[float32])
}

func region5CoefficientsReplay[T Float](t *testing.T) {
	t.Helper()
	name := "region5_coefficients"
	if is32[T]() {
		name += "_f32"
	}
	table, err := fixture.Read("../tests/data/" + name + ".tsv")
	expect(t, err == nil, err)
	// This table has no header: the reader's Columns are the first data row.
	all := append([][]string{table.Columns}, table.Rows...)
	var rep replayReport
	for _, r := range all {
		expect(t, len(r) == 13 && r[0] == "region5_thermal_coefficients", r)
		got, err := Region5ThermalCoefficients(fromF64[T](number(t, r[1])), fromF64[T](number(t, r[2])))
		rep.Rows++
		if r[3] != "-" {
			rep.Errors++
			expect(t, errorMatches(r[3], err), r, err)
			continue
		}
		expect(t, err == nil, r, err)
		for i, component := range got {
			y, o := float64(component), number(t, r[4+3*i])
			scale := number(t, r[5+3*i])
			bound := scale * number(t, r[6+3*i]) * epsilon[T]()
			expect(t, math.Abs(y-o) <= bound, r, i, y, bound)
			expect(t, i == 2 || y > 0, r, i, y)
			rep.Worst = math.Max(rep.Worst, math.Abs(y-o)/(epsilon[T]()*scale))
		}
	}
	t.Logf("%s replay: %+v", name, rep)
	expect(t, rep.Rows == 30 && rep.Errors == 10, rep)
}

func region5ReleaseRows(t *testing.T) [][]string {
	t.Helper()
	var out [][]string
	for _, r := range rows[float64](t) {
		if r[0] == "region5.h" && r[7] != "-" {
			out = append(out, r)
		}
	}
	expect(t, len(out) == 3, len(out))
	return out
}

func TestRegion5ThermalCoefficientsReleaseHeatCapacityIdentity(t *testing.T) {
	for _, r := range region5ReleaseRows(t) {
		p, temp := number(t, r[1]), number(t, r[2])
		s, err := Region5(p, temp)
		expect(t, err == nil, err)
		c, err := Region5ThermalCoefficients(p, temp)
		expect(t, err == nil, err)
		rhs := 1000 * temp * s.V * c[0] * c[0] / c[1]
		expect(t, math.Abs(s.Cp-s.Cv-rhs) < 1e-9*math.Abs(s.Cp-s.Cv), r, s, c)
	}
}

func TestRegion5ThermalCoefficientsDiluteSteam(t *testing.T) {
	for _, temp := range []float64{1073.15, 1500, 2000, 2273.15} {
		c, err := Region5ThermalCoefficients(0.001, temp)
		expect(t, err == nil, err)
		expect(t, math.Abs(temp*c[0]-1) < 1e-3 && math.Abs(0.001*c[1]-1) < 1e-3, temp, c)
	}
}

func TestRegion5ThermalCoefficientsNonfiniteResult(t *testing.T) {
	_, err := Region5ThermalCoefficients(math.SmallestNonzeroFloat64, 1500)
	expect(t, errorMatches("NoValue", err), err)
}

func region5Solve[T Float](name string, p, x T) (State[T], error) {
	if name == "region5_ph" {
		return Region5Ph(p, x)
	}
	return Region5Ps(p, x)
}

func TestRegion5PhPsOracle(t *testing.T) {
	t.Run("oracle_f64", region5InverseReplay[float64])
	t.Run("oracle_f32", region5InverseReplay[float32])
}

func region5InverseReplay[T Float](t *testing.T) {
	t.Helper()
	var rep replayReport
	groups := make(map[string][2]float64)
	steps := 0
	for _, r := range dataRows[T](t, "region5_inverse") {
		name, field, _ := strings.Cut(r[0], ".")
		p, x := fromF64[T](number(t, r[1])), fromF64[T](number(t, r[2]))
		got, err := region5Solve(name, p, x)
		rep.Rows++
		if r[3] != "-" {
			rep.Errors++
			expect(t, errorMatches(r[3], err), r, err)
			continue
		}
		expect(t, err == nil, r, err)
		expect(t, field == "t" || field == "v" || field == "h" || field == "s", field)
		y, o := stateField(got, field), number(t, r[4])
		scale := number(t, r[5])
		bound := scale * number(t, r[6]) * epsilon[T]()
		expect(t, math.Abs(y-o) <= bound, r, y, bound)
		rep.Worst = math.Max(rep.Worst, math.Abs(y-o)/(epsilon[T]()*scale))
		if r[9] == "up" {
			if prev, ok := groups[r[10]]; ok {
				expect(t, float64(x) > prev[0] && y > prev[1], r, y, prev)
				steps++
			}
			groups[r[10]] = [2]float64{float64(x), y}
		}
	}
	t.Logf("region5_inverse (%s) replay: %+v, monotone steps: %d", fileOf[T](), rep, steps)
	expect(t, rep.Rows == 172 && rep.Errors == 22 && steps == 40, rep, steps)
}

func TestRegion5PhPsReleaseRoundTrips(t *testing.T) {
	t.Run("f64", region5RoundTrips[float64])
	t.Run("f32", region5RoundTrips[float32])
}

func region5RoundTrips[T Float](t *testing.T) {
	t.Helper()
	for _, r := range region5ReleaseRows(t) {
		temp := number(t, r[2])
		s, err := Region5(fromF64[T](number(t, r[1])), fromF64[T](temp))
		expect(t, err == nil, err)
		for name, x := range map[string]T{"region5_ph": s.H, "region5_ps": s.S} {
			got, err := region5Solve(name, s.P, x)
			expect(t, err == nil, err)
			expect(t, math.Abs(float64(got.T)-temp) <= math.Max(32*epsilon[T]()*temp, 1e-9), r, name, got)
		}
	}
}

func TestRegion5PhPsEndpointsAndAdjacentRoots(t *testing.T) {
	for _, p := range []float64{0.001, 0.5, 5, 30, 50} {
		for _, temp := range []float64{1073.15, 2273.15, 1200, 1500, 2000} {
			s, err := Region5(p, temp)
			expect(t, err == nil, err)
			for name, x := range map[string]float64{"region5_ph": s.H, "region5_ps": s.S} {
				got, err := region5Solve(name, p, x)
				expect(t, err == nil, name, err)
				if temp == 1073.15 || temp == 2273.15 {
					expect(t, math.Float64bits(got.T) == math.Float64bits(temp), name, p, temp, got)
					direction := math.Inf(1)
					if temp == 1073.15 {
						direction = math.Inf(-1)
					}
					_, err = region5Solve(name, p, math.Nextafter(x, direction))
					expect(t, errorMatches("OutOfRange:"+strings.TrimPrefix(name, "region5_p"), err), name, err)
					continue
				}
				next, err := Region5(p, math.Nextafter(got.T, math.Inf(1)))
				expect(t, err == nil, err)
				low, high := got.H, next.H
				if name == "region5_ps" {
					low, high = got.S, next.S
				}
				expect(t, low <= x && high > x, name, p, temp, low, x, high)
			}
		}
	}
}
