package steam

import (
	"fmt"
	"math"
	"strings"
	"testing"
)

func replayB23[T Float](t *testing.T, printed int) {
	t.Helper()
	for i, report := range []replayReport{replay1(t, "b23_pressure", B23Pressure[T]), replay1(t, "b23_temperature", B23Temperature[T])} {
		t.Logf("B23 %d: %+v", i, report)
		if report.Rows != 14 || report.Errors != 7 || report.TRows != printed {
			t.Errorf("unexpected report: %+v", report)
		}
	}
}
func TestReplayF64(t *testing.T) { replayB23[float64](t, 1) }
func TestReplayF32(t *testing.T) { replayB23[float32](t, 0) }
func TestB23RoundTrip(t *testing.T) {
	for _, temp := range []float64{623.15, 700, 800, 863.15} {
		p, err := B23Pressure(temp)
		if err != nil {
			t.Fatal(err)
		}
		back, err := B23Temperature(math.Max(16.5291643, math.Min(100, p)))
		if err != nil || math.Abs(back-temp) > 1e-9*temp {
			t.Fatalf("%g: %g, %v", temp, back, err)
		}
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
			if err != nil || y <= prev {
				t.Fatalf("not rising: %g %v", y, err)
			}
			prev = y
		}
		for _, x := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -1, 0} {
			_, err := tc.f(T(x))
			if !errorMatches("InvalidInput:"+tc.name, err) {
				t.Errorf("%s(%g): %v", tc.name, x, err)
			}
		}
		for _, x := range []float64{tc.points[0] - 0.01, tc.points[3] + 0.01} {
			_, err := tc.f(T(x))
			if !errorMatches("OutOfRange:"+tc.name, err) {
				t.Errorf("%s(%g): %v", tc.name, x, err)
			}
		}
	}
}
func TestB23BothRiseAndInputChecks(t *testing.T) { b23Inputs[float64](t); b23Inputs[float32](t) }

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
		if len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows") {
			t.Fatalf("mutation %g: %v", delta, c.messages)
		}
	}
	c := &replayCapture{T: t}
	replay1(c, "absent", B23Pressure[float64])
	if len(c.messages) != 1 {
		t.Fatal("missing rows accepted")
	}
}
