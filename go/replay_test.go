package steam

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-steam-rust/go/internal/fixture"
)

type replayReporter interface {
	Helper()
	Errorf(string, ...any)
	Fatalf(string, ...any)
}
type replayReport struct {
	Rows, Errors, TRows int
	Worst               float64
}

func fileOf[T Float]() string {
	if is32[T]() {
		return "values_f32.tsv"
	}
	return "values.tsv"
}

func rows[T Float](t replayReporter) [][]string {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + fileOf[T]())
	if err != nil {
		t.Fatalf("fixture: %v", err)
		return nil
	}
	if strings.Join(table.Columns, "\t") != "function\ta1\ta2\terror\to\tscale\tk\tt\ttp\tmono\tgroup" {
		t.Fatalf("fixture column line")
	}
	return table.Rows
}

func number(t replayReporter, s string) float64 {
	t.Helper()
	v, _, err := fixture.Float(s)
	if err != nil {
		t.Fatalf("bad number %q: %v", s, err)
	}
	return v
}

func errorMatches(want string, err error) bool {
	var invalid *InvalidInputError
	var outside *OutOfRangeError
	var missing *NoValueError
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		return errors.As(err, &invalid) && invalid.Name == name
	}
	if name, ok := strings.CutPrefix(want, "OutOfRange:"); ok {
		return errors.As(err, &outside) && outside.Name == name
	}
	return errors.As(err, &missing)
}

func stateField[T Float](s State[T], field string) float64 {
	fields := map[string]T{"p": s.P, "t": s.T, "rho": s.Rho, "v": s.V, "u": s.U, "h": s.H, "s": s.S, "cp": s.Cp, "cv": s.Cv, "w": s.W}
	v, ok := fields[field]
	if !ok {
		panic("a state has no field " + field)
	}
	return float64(v)
}

func scalarField[T Float](v T, field string) float64 {
	if field != "" {
		panic("a value has no field " + field)
	}
	return float64(v)
}

func replay1[T Float](t replayReporter, key string, f func(T) (T, error)) replayReport {
	return replay(t, key, func(a []T) (T, error) { return f(a[0]) }, scalarField[T])
}

func replay2[T Float](t replayReporter, key string, f func(T, T) (T, error)) replayReport {
	return replay(t, key, func(a []T) (T, error) { return f(a[0], a[1]) }, scalarField[T])
}

func replayState1[T Float](t replayReporter, key string, f func(T) (State[T], error)) replayReport {
	return replay(t, key, func(a []T) (State[T], error) { return f(a[0]) }, stateField[T])
}

func replayState2[T Float](t replayReporter, key string, f func(T, T) (State[T], error)) replayReport {
	return replay(t, key, func(a []T) (State[T], error) { return f(a[0], a[1]) }, stateField[T])
}

// replay preserves routes O: |y-o| <= k eps scale, T: |y-t| <= bound+tp,
// and P: no reverse step exceeding twice the larger adjacent bound. NaN fails
// every bound; zero scale requires equality. All failures are reported together.
func replay[T Float, V any](t replayReporter, key string, f func([]T) (V, error), field func(V, string) float64) replayReport {
	t.Helper()
	var report replayReport
	failures := make([]string, 0)
	last := make(map[string][2]float64)
	for _, r := range rows[T](t) {
		name, ok := strings.CutPrefix(r[0], key+".")
		if r[0] == key {
			name, ok = "", true
		}
		if !ok {
			continue
		}
		report.Rows++
		args := make([]T, 0, 2)
		for _, s := range r[1:3] {
			if s != "-" {
				args = append(args, fromF64[T](number(t, s)))
			}
		}
		got, err := f(args)
		at := fmt.Sprintf("%s %s%v", fileOf[T](), r[0], args)
		if r[3] != "-" {
			report.Errors++
			if !errorMatches(r[3], err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, r[3], err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: unexpected error %v", at, err))
			continue
		}
		y, o := field(got, name), number(t, r[4])
		scale := number(t, r[5])
		bound := number(t, r[6]) * epsilon[T]() * scale
		diff := math.Abs(y - o)
		if scale != 0 {
			report.Worst = math.Max(report.Worst, diff/(epsilon[T]()*scale))
		} else if diff != 0 {
			report.Worst = math.Inf(1)
		}
		if !(diff <= bound) {
			failures = append(failures, fmt.Sprintf("%s: route O: got %g oracle %g bound %g", at, y, o, bound))
		}
		if r[7] != "-" && r[8] != "-" {
			report.TRows++
			if !(math.Abs(y-number(t, r[7])) <= bound+number(t, r[8])) {
				failures = append(failures, at+": route T")
			}
		}
		if r[9] != "-" {
			if prev, exists := last[r[10]]; exists {
				step := y - prev[0]
				if r[9] != "up" {
					step = prev[0] - y
				}
				if !(-step <= 2*math.Max(bound, prev[1])) {
					failures = append(failures, at+": route P")
				}
			}
			last[r[10]] = [2]float64{y, bound}
		}
	}
	if report.Rows == 0 {
		failures = append(failures, "no rows of "+key)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %s %s\n%s", fileOf[T](), key, strings.Join(failures, "\n"))
	}
	return report
}

// Keep the testing reporter contract checked even for captured mutation failures.
var _ replayReporter = (*testing.T)(nil)
