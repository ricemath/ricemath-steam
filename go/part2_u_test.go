package steam

import (
	"errors"
	"math"
	"testing"
)

func bitsEqual(a, b float64) bool { return math.Float64bits(a) == math.Float64bits(b) }

func TestPart2ValuesHaveThePlainBits(t *testing.T) {
	s, err := StatePtU(Measured[float64]{10, 0.01}, Measured[float64]{500, 1})
	plain, plainErr := StatePt(10.0, 500.0)
	if plainErr != nil {
		t.Fatal(plainErr)
	}
	if err != nil || !bitsEqual(s.H.Output.Value, plain.H) || !bitsEqual(s.W.Output.Value, plain.W) {
		t.Fatalf("StatePtU: %v %v", s.H, err)
	}
	h, hErr := StatePh(10.0, plain.H)
	if hErr != nil {
		t.Fatal(hErr)
	}
	ph, err := StatePhU(Measured[float64]{10, 0.01}, Measured[float64]{plain.H, 1})
	if err != nil || !bitsEqual(ph.T.Output.Value, h.T) {
		t.Fatalf("StatePhU: %v", err)
	}
	l, lErr := SaturatedLiquid(400.0)
	if lErr != nil {
		t.Fatal(lErr)
	}
	sl, err := SaturatedLiquidU(Measured[float64]{400, 0.5})
	if err != nil || !bitsEqual(sl.H.Output.Value, l.H) || sl.P.Output.StdDev <= 0 {
		t.Fatalf("SaturatedLiquidU: %v", err)
	}
	c, cErr := ThermalCoefficientsPt(10.0, 500.0)
	if cErr != nil {
		t.Fatal(cErr)
	}
	cu, err := ThermalCoefficientsPtU(Measured[float64]{10, 0.01}, Measured[float64]{500, 1})
	if err != nil || !bitsEqual(cu[2].Output.Value, c[2]) {
		t.Fatalf("ThermalCoefficientsPtU: %v", err)
	}
	w, wErr := WetPropertiesPx(1.0, 0.5)
	if wErr != nil {
		t.Fatal(wErr)
	}
	wu, err := WetPropertiesPxU(Measured[float64]{1, 0.01}, Measured[float64]{0.5, 0.01})
	if err != nil || !bitsEqual(wu[3].Output.Value, w[3]) {
		t.Fatalf("WetPropertiesPxU: %v", err)
	}
	q, qErr := QualityPh(1.0, 1500.0)
	if qErr != nil {
		t.Fatal(qErr)
	}
	qu, err := QualityPhU(Measured[float64]{1, 0.01}, Measured[float64]{1500, 1})
	if err != nil || !bitsEqual(qu.Value, q) {
		t.Fatalf("QualityPhU: %v", err)
	}
}

func TestPart2PlainErrorsPass(t *testing.T) {
	_, err := StatePtU(Measured[float64]{10, 0}, Measured[float64]{300, 0})
	if err != nil {
		t.Fatalf("region 1: %v", err)
	}
	_, err = StatePtPropagate([]float64{30, 650}, []float64{0, 0}, nil)
	var oor *OutOfRangeError
	if !errors.As(err, &oor) {
		t.Fatalf("region 3 want OutOfRangeError, got %v", err)
	}
	if _, err = QualityPsU(Measured[float64]{1, 0}, Measured[float64]{50, 0}); !errors.As(err, &oor) {
		t.Fatalf("quality out of the dome: %v", err)
	}
	if _, err = WetPropertiesPxU(Measured[float64]{1, 0}, Measured[float64]{0.5, -1}); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("negative std_dev: %v", err)
	}
}

// A correlated case: the variance uses the full gradient and the matrix.
func TestPart2CorrelatedVariance(t *testing.T) {
	v, u := []float64{10, 500}, []float64{0.1, 2}
	for _, rho := range []float64{0.7, -0.5} {
		corr := [][]float64{{1, rho}, {rho, 1}}
		r, err := StatePtPropagate(v, u, corr)
		if err != nil {
			t.Fatal(err)
		}
		g := r.H.Gradient
		want := math.Sqrt(g[0]*g[0]*u[0]*u[0] + g[1]*g[1]*u[1]*u[1] + 2*rho*g[0]*g[1]*u[0]*u[1])
		if math.Abs(r.H.Output.StdDev-want) > 1e-12*want {
			t.Errorf("rho %v: std_dev %v, want %v", rho, r.H.Output.StdDev, want)
		}
	}
	w, err := WetPropertiesPxPropagate([]float64{1, 0.5}, []float64{0.02, 0.05}, [][]float64{{1, 0.4}, {0.4, 1}})
	if err != nil {
		t.Fatal(err)
	}
	g := w[2].Gradient
	want := math.Sqrt(g[0]*g[0]*4e-4 + g[1]*g[1]*25e-4 + 2*0.4*g[0]*g[1]*0.02*0.05)
	if math.Abs(w[2].Output.StdDev-want) > 1e-12*want {
		t.Errorf("wet h std_dev %v, want %v", w[2].Output.StdDev, want)
	}
}

// Seam cases: the saturation line and 1073.15 K.
func TestPart2SeamRules(t *testing.T) {
	ps := satPressure64(450)
	// On the saturation line the step is large: a jump output is unavailable, a warning is set.
	r, err := StatePtPropagate([]float64{ps, 450}, []float64{1e-6, 1e-3}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if r.Rho.Err == nil || !errors.Is(r.Rho.Err, ErrNoValue) {
		t.Errorf("rho at the saturation line: %v", r.Rho.Err)
	}
	if r.P.Err != nil || r.P.Output.Warning == nil || r.P.Output.Warning.Input != "p" {
		t.Errorf("p at the saturation line: %+v", r.P)
	}
	// Far from the seam: no warning.
	far, err := StatePtPropagate([]float64{ps * 3, 450}, []float64{1e-6, 1e-3}, nil)
	if err != nil || far.H.Output.Warning != nil || far.H.Err != nil {
		t.Errorf("far from the seam: %+v %v", far.H, err)
	}
	// At 1073.15 K the seam is a corner or jump of region 2/5; the warning names t.
	b, err := StatePtPropagate([]float64{1, 1073.15}, []float64{1e-6, 1e-3}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if b.P.Output.Warning == nil || b.P.Output.Warning.Input != "t" {
		t.Errorf("1073.15 K warning: %+v", b.P)
	}
	// Thermal coefficients jump at the saturation line too.
	c, err := ThermalCoefficientsPtPropagate([]float64{ps, 450}, []float64{1e-6, 1e-3}, nil)
	var un *UnavailableError
	if !errors.As(err, &un) {
		t.Errorf("coefficients at the saturation line: %+v %v", c[0], err)
	}
}

// Near-limit cases: the warning is set and the value is unchanged.
func TestPart2NearLimitWarnings(t *testing.T) {
	cases := []struct {
		name string
		get  func() (*Warning, error)
		in   string
	}{
		{"saturated_liquid t low", func() (*Warning, error) {
			r, e := SaturatedLiquidPropagate([]float64{273.15}, []float64{0.1}, nil)
			return r.H.Output.Warning, e
		}, "t"},
		{"state_pt t high", func() (*Warning, error) {
			r, e := StatePtPropagate([]float64{1, 2273.15}, []float64{0, 1}, nil)
			return r.H.Output.Warning, e
		}, "t"},
		{"state_pt p above 50 MPa limit", func() (*Warning, error) {
			r, e := StatePtPropagate([]float64{49.99, 1500}, []float64{0.01, 0}, nil)
			return r.H.Output.Warning, e
		}, "p"},
		{"quality_ph p low", func() (*Warning, error) {
			r, e := QualityPhPropagate([]float64{satPressure64(273.15), 1000}, []float64{1e-6, 0}, nil)
			return r.Output.Warning, e
		}, "p"},
		{"wet x high", func() (*Warning, error) {
			r, e := WetPropertiesPxPropagate([]float64{1, 0.999}, []float64{0, 0.01}, nil)
			return r[0].Output.Warning, e
		}, "x"},
		{"state_ph gap", func() (*Warning, error) {
			l, lErr := SaturatedLiquid(400.0)
			if lErr != nil {
				t.Fatal(lErr)
			}
			r, e := StatePhPropagate([]float64{satPressure64(400), l.H}, []float64{0, 1}, nil)
			return r.H.Output.Warning, e
		}, "h"},
	}
	for _, c := range cases {
		w, err := c.get()
		if err != nil || w == nil || w.Kind != NearLimit || w.Input != c.in {
			t.Errorf("%s: warning %v, error %v", c.name, w, err)
		}
	}
}

func TestPart2Float32(t *testing.T) {
	s, err := StatePtU(Measured[float32]{10, 0.01}, Measured[float32]{500, 1})
	plain, plainErr := StatePt(float32(10), float32(500))
	if plainErr != nil {
		t.Fatal(plainErr)
	}
	if err != nil || s.H.Output.Value != plain.H || s.H.Output.StdDev <= 0 {
		t.Fatalf("float32: %v %v", s.H, err)
	}
}
