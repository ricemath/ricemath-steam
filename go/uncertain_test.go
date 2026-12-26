package steam

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// product is x*y on 0..10 for both inputs.
func product() Formula {
	return Formula{
		Inputs: []Input{{"x", 0, 10}, {"y", 0, 10}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			return []float64{x[0] * x[1]}, [][]float64{{x[1], x[0]}}, nil
		},
	}
}

// seamed has two branches split at x = 5: left x*y, right x*y + 2(x-5)y + jump.
// Outputs: 0 is the formula, 1 is x*y without a seam (so it stays usable).
func seamed(jump float64) Formula {
	branch := func(x []float64, right bool) ([]float64, [][]float64) {
		if right {
			return []float64{x[0]*x[1] + 2*(x[0]-5)*x[1] + jump, x[0] * x[1]},
				[][]float64{{3 * x[1], 3*x[0] - 10}, {x[1], x[0]}}
		}
		return []float64{x[0] * x[1], x[0] * x[1]}, [][]float64{{x[1], x[0]}, {x[1], x[0]}}
	}
	return Formula{
		Inputs: []Input{{"x", 0, 10}, {"y", 0, 10}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			v, g := branch(x, x[0] >= 5)
			return v, g, nil
		},
		Seams: []Seam{{
			Input:    "x",
			Distance: func(x []float64) (float64, []float64) { return x[0] - 5, []float64{1, 0} },
			Step: func(_ []float64) []float64 {
				return []float64{jump, 0}
			},
		}},
		Side: func(x []float64, flip []bool) ([]float64, [][]float64, error) {
			v, g := branch(x, (x[0] >= 5) != flip[0])
			return v, g, nil
		},
	}
}

func TestIndependentAndCorrelated(t *testing.T) {
	in := []Measured[float64]{{3, 0.1}, {4, 0.2}}
	got, err := Propagate1(product(), in, nil)
	if err != nil {
		t.Fatal(err)
	}
	g, u := []float64{4, 3}, []float64{0.1, 0.2}
	want := math.Sqrt(g[0]*g[0]*u[0]*u[0] + g[1]*g[1]*u[1]*u[1])
	if got.Output.Value != 12 || math.Abs(got.Output.StdDev-want) > 1e-15 || got.Gradient[0] != 4 || got.Gradient[1] != 3 {
		t.Fatalf("independent: %+v want %v", got, want)
	}
	r := 0.5
	got, err = Propagate1(product(), in, [][]float64{{1, r}, {r, 1}})
	if err != nil {
		t.Fatal(err)
	}
	want = math.Sqrt(g[0]*g[0]*u[0]*u[0] + g[1]*g[1]*u[1]*u[1] + 2*g[0]*g[1]*u[0]*u[1]*r)
	if math.Abs(got.Output.StdDev-want) > 1e-15 {
		t.Fatalf("correlated: %v want %v", got.Output.StdDev, want)
	}
	// An explicit identity matrix equals the default.
	id, errID := Propagate1(product(), in, [][]float64{{1, 0}, {0, 1}})
	fatalOn(t, errID)
	if id.Output.StdDev != StdDevOf(g, u, nil) {
		t.Fatal("identity differs from default")
	}
	// All-exact inputs: zero uncertainty, full gradient kept.
	ex, err := Propagate1(product(), []Measured[float64]{Exact(3.0), Exact(4.0)}, nil)
	if err != nil || ex.Output.StdDev != 0 || ex.Gradient[0] != 4 || ex.Output.Warning != nil {
		t.Fatalf("exact: %+v %v", ex, err)
	}
	f32, err := Propagate1(product(), []Measured[float32]{{3, 0.1}, {4, 0.2}}, nil)
	if err != nil || f32.Output.Value != 12 {
		t.Fatalf("float32: %+v %v", f32, err)
	}
	for _, bad := range [][][]float64{{{1, 2}, {2, 1}}, {{1, 0.5}, {0.4, 1}}, {{2, 0}, {0, 1}}, {{1, 0}}} {
		var be *BadCorrelationError
		if _, err := Propagate1(product(), in, bad); !errors.As(err, &be) {
			t.Fatalf("matrix %v: %v", bad, err)
		}
	}
}

func TestInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, s)
		var be *BadStdDevError
		if !errors.As(err, &be) || !strings.Contains(err.Error(), "std_dev") || !errors.Is(err, ErrInvalidInput) {
			t.Fatalf("NewMeasured %v: %v", s, err)
		}
		_, err = Propagate1(product(), []Measured[float64]{{3, 0.1}, {4, s}}, nil)
		if !errors.As(err, &be) || be.Input != "y" || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("propagate %v: %v", s, err)
		}
	}
	if m, err := NewMeasured(1.0, 0); err != nil || m.StdDev != 0 {
		t.Fatal("zero std_dev must be valid")
	}
}

func TestRangeWarningsAndErrors(t *testing.T) {
	got, err := Propagate1(product(), []Measured[float64]{{9.5, 0.4}, {4, 0.2}}, nil)
	if err != nil || got.Output.Warning == nil || got.Output.Warning.Kind != NearLimit || got.Output.Warning.Input != "x" {
		t.Fatalf("warning: %+v %v", got, err)
	}
	if s := got.Output.String(); !strings.Contains(s, "near_limit: x") {
		t.Fatal(s)
	}
	quiet, errQ := Propagate1(product(), []Measured[float64]{{5, 0.4}, {4, 0.2}}, nil)
	fatalOn(t, errQ)
	if quiet.Output.Warning != nil || strings.Contains(quiet.Output.String(), "warning") {
		t.Fatal("unexpected warning")
	}
	_, err = Propagate1(product(), []Measured[float64]{{10.5, 0.1}, {4, 0.2}}, nil)
	var oe *OutOfRangeError
	if !errors.As(err, &oe) || !errors.Is(err, ErrOutOfRange) || oe.Name != "x" {
		t.Fatalf("out of range: %v", err)
	}
}

func TestCornersWithLinkedAndExactInputs(t *testing.T) {
	// Corner: no step; the right gradient (3y, 3x-10) is larger and wins.
	in := []Measured[float64]{{5.01, 0.1}, {4, 0.2}}
	for _, corr := range [][][]float64{nil, {{1, 0.9}, {0.9, 1}}} {
		out, err := PropagateAll(seamed(0), in, corr)
		if err != nil {
			t.Fatal(err)
		}
		o := out[0]
		if o.Err != nil || o.Output.Warning == nil || o.Output.Warning.Input != "x" {
			t.Fatalf("corner: %+v", o)
		}
		u := []float64{0.1, 0.2}
		a := StdDevOf([]float64{4, 5.01}, u, corr)
		b := StdDevOf([]float64{12, 3*5.01 - 10}, u, corr)
		if math.Abs(o.Output.StdDev-max(a, b)) > 1e-12 {
			t.Fatalf("corner std %v want %v", o.Output.StdDev, max(a, b))
		}
	}
	// A step of at most 0.01 of the largest u: std becomes u + s.
	small := 0.001
	out, err := PropagateAll(seamed(small), in, nil)
	if err != nil || out[0].Err != nil {
		t.Fatalf("small step: %v %+v", err, out)
	}
	big := StdDevOf([]float64{12, 3*5.01 - 10}, []float64{0.1, 0.2}, nil)
	if math.Abs(out[0].Output.StdDev-(big+small)) > 1e-12 {
		t.Fatalf("u+s: %v want %v", out[0].Output.StdDev, big+small)
	}
	// Exact inputs: no division by zero, no seam handling, full gradient.
	ex, err := PropagateAll(seamed(5), []Measured[float64]{Exact(5.01), Exact(4.0)}, nil)
	if err != nil || ex[0].Err != nil || ex[0].Output.StdDev != 0 || ex[0].Gradient[0] != 12 || math.IsNaN(ex[0].Gradient[1]) {
		t.Fatalf("exact: %+v %v", ex, err)
	}
	// Only x exact on the seam, y measured: x has no spread, so the seam is not near.
	ys, err := PropagateAll(seamed(5), []Measured[float64]{Exact(5.01), {4, 0.2}}, nil)
	if err != nil || ys[0].Err != nil || ys[0].Output.Warning != nil {
		t.Fatalf("exact x: %+v %v", ys, err)
	}
	// Far from the seam: no warning.
	far, errF := PropagateAll(seamed(5), []Measured[float64]{{8, 0.1}, {4, 0.2}}, nil)
	fatalOn(t, errF)
	if far[0].Err != nil || far[0].Output.Warning != nil {
		t.Fatalf("far: %+v", far[0])
	}
}

func TestJumpsAndUnavailableOutputs(t *testing.T) {
	in := []Measured[float64]{{5.01, 0.1}, {4, 0.2}}
	out, err := PropagateAll(seamed(1), in, nil)
	if err != nil {
		t.Fatal(err)
	}
	var ue *UnavailableError
	if !math.IsNaN(out[0].Output.Value) || !math.IsNaN(out[0].Output.StdDev) || !errors.As(out[0].Err, &ue) || ue.Reason == "" {
		t.Fatalf("jump output: %+v", out[0])
	}
	// The second output has no step (NaN), so it is unavailable too: use a formula where it is usable.
	f := seamed(1)
	f.Seams[0].Step = func([]float64) []float64 { return []float64{1, 0} }
	out, err = PropagateAll(f, in, nil)
	if err != nil || out[0].Err == nil || out[1].Err != nil || out[1].Output.Value != 5.01*4 || out[1].Output.StdDev == 0 {
		t.Fatalf("unaffected output: %+v %v", out, err)
	}
	// Single-output call and a call with no usable output return an error.
	if _, err := Propagate1(seamed(1), in, nil); !errors.As(err, &ue) {
		t.Fatalf("single: %v", err)
	}
	f.Seams[0].Step = func([]float64) []float64 { return []float64{1, 1} }
	f.Side = func(_ []float64, _ []bool) ([]float64, [][]float64, error) {
		return nil, nil, errors.New("no value")
	}
	if _, err := PropagateAll(f, in, nil); !errors.As(err, &ue) || !errors.Is(err, ErrNoValue) {
		t.Fatalf("none usable: %v", err)
	}
}

func TestMultipleSeamCombinations(t *testing.T) {
	// Two seams, x = 5 and y = 4, both near: three other combinations are evaluated.
	seen := map[[2]bool]bool{}
	f := product()
	f.Seams = []Seam{
		{"x", func(x []float64) (float64, []float64) { return x[0] - 5, []float64{1, 0} }, func([]float64) []float64 { return []float64{0} }},
		{"y", func(x []float64) (float64, []float64) { return x[1] - 4, []float64{0, 1} }, func([]float64) []float64 { return []float64{0} }},
	}
	f.Side = func(_ []float64, flip []bool) ([]float64, [][]float64, error) {
		seen[[2]bool{flip[0], flip[1]}] = true
		return []float64{0}, [][]float64{{1, 1}}, nil
	}
	out, err := PropagateAll(f, []Measured[float64]{{5.01, 0.1}, {4.01, 0.1}}, nil)
	if err != nil || len(seen) != 3 || out[0].Err != nil || out[0].Output.Warning.Input != "x" {
		t.Fatalf("%v %v %+v", err, seen, out)
	}
}

func TestPropagationGuardrails(t *testing.T) {
	_ = Measured[float32]{}
	if _, ok := any(&BadStdDevError{}).(interface{ Is(error) bool }); !ok {
		t.Fatal("typed error lacks Is")
	}
	if _, err := Propagate1(product(), []Measured[float64]{{1, 0}}, nil); !errors.Is(err, ErrInvalidInput) {
		t.Fatal("wrong input count must fail")
	}
}

// fatalOn stops the test when err is set.
func fatalOn(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}
