package steam

import (
	"fmt"
	"math"
	"strings"
	"testing"
)

func expect(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}

func replayB23[T Float](t *testing.T, printed int) {
	t.Helper()
	for i, report := range []replayReport{replay1(t, "b23_pressure", B23Pressure[T]), replay1(t, "b23_temperature", B23Temperature[T])} {
		t.Logf("B23 %d: %+v", i, report)
		expect(t, report.Rows == 14 && report.Errors == 7 && report.TRows == printed, report)
	}
}
func TestReplayF64(t *testing.T) { replayB23[float64](t, 1) }
func TestReplayF32(t *testing.T) { replayB23[float32](t, 0) }
func TestB23PressureRoundTrip(t *testing.T) {
	for _, temp := range []float64{623.15, 700, 800, 863.15} {
		p, err := B23Pressure(temp)
		expect(t, err == nil, err)
		back, err := B23Temperature(math.Max(16.5291643, math.Min(100, p)))
		expect(t, err == nil && math.Abs(back-temp) <= 1e-9*temp, temp, back, err)
	}
}

func b23Inputs[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name   string
		f      func(T) (T, error)
		points []float64
	}{
		{"t", B23Pressure[T], []float64{623.15, 700, 800, 863.15}},
		{"p", B23Temperature[T], []float64{16.5291643, 30, 60, 100}},
	} {
		var prev T
		for _, x := range tc.points {
			y, err := tc.f(T(x))
			expect(t, err == nil && y > prev, "not rising", y, err)
			prev = y
		}
		for _, x := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -1, 0} {
			_, err := tc.f(T(x))
			expect(t, errorMatches("InvalidInput:"+tc.name, err), tc.name, x, err)
		}
		for _, x := range []float64{tc.points[0] - 0.01, tc.points[3] + 0.01} {
			_, err := tc.f(T(x))
			expect(t, errorMatches("OutOfRange:"+tc.name, err), tc.name, x, err)
		}
	}
}

func TestB23PressureAndB23TemperatureBothRiseAndInputChecks(t *testing.T) {
	b23Inputs[float64](t)
	b23Inputs[float32](t)
}

type replayCapture struct {
	*testing.T
	messages []string
}

func (c *replayCapture) Errorf(format string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, args...))
}

func TestReplayRejectsWrongResult(t *testing.T) {
	for _, delta := range []float64{1e-6, math.Ldexp(1, -40)} {
		c := &replayCapture{T: t}
		replay1(c, "b23_pressure", func(x float64) (float64, error) { y, err := B23Pressure(x); return y * (1 + delta), err })
		expect(t, len(c.messages) == 1 && strings.HasPrefix(c.messages[0], "failed rows"), delta, c.messages)
	}
	c := &replayCapture{T: t}
	replay1(c, "absent", B23Pressure[float64])
	expect(t, len(c.messages) == 1, "missing rows accepted")
}

func TestReplayShapes(t *testing.T) {
	c := &replayCapture{T: t}
	reports := []replayReport{
		replay2(c, "viscosity", func(a, b float64) (float64, error) { return a + b, nil }),
		replay1(c, "saturated_liquid", func(a float64) (State[float64], error) { return State[float64]{T: a}, nil }),
		replay2(c, "region1", func(a, b float64) (State[float64], error) { return State[float64]{P: a, T: b}, nil }),
	}
	for _, r := range reports {
		expect(t, r.Rows > 0, r)
	}
	expect(t, len(c.messages) == 3, c.messages)
}
