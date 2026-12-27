package steam

import (
	"errors"
	"math"
	"testing"
)

func conductivityCases() []struct {
	name string
	x, h []float64
	f    func(x []float64) (float64, error)
	prop func(v, s []float64, c [][]float64) (Propagated[float64], error)
} {
	pt := func(x []float64) (float64, error) { return ThermalConductivity(x[0], x[1]) }
	rt := func(x []float64) (float64, error) { return ThermalConductivityRhoT(x[0], x[1]) }
	type c = struct {
		name string
		x, h []float64
		f    func(x []float64) (float64, error)
		prop func(v, s []float64, c [][]float64) (Propagated[float64], error)
	}
	return []c{
		{"region1", []float64{10, 500}, []float64{1e-4, 1e-3}, pt, ThermalConductivityPropagate[float64]},
		{"region2", []float64{0.1, 800}, []float64{1e-5, 1e-3}, pt, ThermalConductivityPropagate[float64]},
		{"region3", []float64{40, 700}, []float64{1e-4, 1e-3}, pt, ThermalConductivityPropagate[float64]},
		{"region5", []float64{3, 1100}, []float64{1e-4, 1e-3}, pt, ThermalConductivityPropagate[float64]},
		{"rho_t 500", []float64{500, 650}, []float64{1e-3, 1e-3}, rt, ThermalConductivityRhoTPropagate[float64]},
		{"rho_t 200", []float64{200, 700}, []float64{1e-3, 1e-3}, rt, ThermalConductivityRhoTPropagate[float64]},
		{"rho_t 322", []float64{322, 647.2}, []float64{1e-3, 1e-4}, rt, ThermalConductivityRhoTPropagate[float64]},
	}
}

func TestConductivityGradientsAndPlainBits(t *testing.T) {
	for _, c := range conductivityCases() {
		want, err := c.f(c.x)
		if err != nil {
			t.Fatal(c.name, err)
		}
		r, err := c.prop(c.x, make([]float64, len(c.x)), nil)
		if err != nil || r.Output.Value != want || r.Output.StdDev != 0 {
			t.Fatalf("%s exact: %+v %v", c.name, r, err)
		}
		if math.Float64bits(r.Output.Value) != math.Float64bits(want) {
			t.Fatalf("%s value bits", c.name)
		}
		fd := fdGrad(c.f, c.x, c.h)
		for i := range fd {
			if math.Abs(r.Gradient[i]-fd[i]) > 1e-5*math.Abs(fd[i])+1e-9 {
				t.Errorf("%s grad[%d] %v fd %v", c.name, i, r.Gradient[i], fd[i])
			}
		}
	}
}

func TestConductivityCorrelatedUsesFullGradient(t *testing.T) {
	x, s := []float64{10, 500}, []float64{0.01, 1}
	corr := [][]float64{{1, 0.6}, {0.6, 1}}
	r, err := ThermalConductivityPropagate(x, s, corr)
	if err != nil {
		t.Fatal(err)
	}
	want := StdDevOf(r.Gradient, s, corr)
	if r.Output.StdDev != want || want == StdDevOf(r.Gradient, s, nil) {
		t.Fatalf("std_dev %v, full gradient %v, uncorrelated %v", r.Output.StdDev, want, StdDevOf(r.Gradient, s, nil))
	}
	if r.Gradient[0] == 0 || r.Gradient[1] == 0 {
		t.Fatalf("gradient %v", r.Gradient)
	}
	rr, err := ThermalConductivityRhoTPropagate([]float64{500, 650}, []float64{1, 0.5}, corr)
	if err != nil || rr.Output.StdDev != StdDevOf(rr.Gradient, []float64{1, 0.5}, corr) {
		t.Fatalf("rho_t %+v %v", rr, err)
	}
}

func TestConductivityFloat32AndUForms(t *testing.T) {
	u, err := ThermalConductivityU(Measured[float32]{Value: 10, StdDev: 0.01}, Measured[float32]{Value: 500, StdDev: 1})
	plain, plainErr := ThermalConductivity(float32(10), float32(500))
	if plainErr != nil {
		t.Fatal(plainErr)
	}
	if err != nil || u.Value != plain || u.StdDev <= 0 {
		t.Fatalf("%+v %v", u, err)
	}
	v, err := ThermalConductivityRhoTU(Measured[float64]{Value: 500, StdDev: 1}, Measured[float64]{Value: 650, StdDev: 0.5})
	pv, pvErr := ThermalConductivityRhoT(500., 650.)
	if pvErr != nil {
		t.Fatal(pvErr)
	}
	if err != nil || v.Value != pv || v.StdDev <= 0 || v.Warning != nil {
		t.Fatalf("%+v %v", v, err)
	}
}

func TestConductivityPlainErrorsAndBadStdDev(t *testing.T) {
	if _, err := ThermalConductivityPropagate([]float64{10, 1180}, []float64{0, 0}, nil); err == nil {
		t.Error("t above the transport limit must fail")
	}
	if _, err := ThermalConductivityRhoTPropagate([]float64{0, 650}, []float64{0, 0}, nil); err == nil {
		t.Error("rho = 0 must fail")
	}
	if _, err := ThermalConductivityRhoTPropagate([]float64{500, 650}, []float64{-1, 0}, nil); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("negative std_dev: %v", err)
	}
	if _, err := ThermalConductivityPropagate([]float64{10}, []float64{0}, nil); err == nil {
		t.Error("wrong length must fail")
	}
}

func TestConductivitySeamAndNearLimit(t *testing.T) {
	// Near the saturation line the corner rule gives a warning and the jump rule makes the result unavailable.
	p := satPressure64(500)
	u, err := ThermalConductivityU(Measured[float64]{Value: p, StdDev: 1e-4}, Measured[float64]{Value: 500, StdDev: 1e-3})
	if err == nil && (u.Warning == nil || u.Warning.Input != "p") {
		t.Errorf("saturation seam: %+v", u)
	}
	var un *UnavailableError
	t.Logf("saturation seam: %v %v", u, err)
	if err != nil && !errors.As(err, &un) {
		t.Errorf("saturation seam error %v", err)
	}
	// Region 5 seam at 1073.15 K.
	u, err = ThermalConductivityU(Measured[float64]{Value: 3, StdDev: 0.01}, Measured[float64]{Value: 1073.15, StdDev: 0.5})
	if err == nil && (u.Warning == nil || u.Warning.Input != "t") {
		t.Errorf("1073.15 K seam: %+v", u)
	}
	t.Logf("1073.15 K seam: %v %v", u, err)
}

func TestConductivityDensityRowAndLimits(t *testing.T) {
	var un *UnavailableError
	// A density row of the reference susceptibility.
	v, err := ThermalConductivityRhoTU(Measured[float64]{Value: 100.0000001, StdDev: 0.5}, Measured[float64]{Value: 650, StdDev: 0.1})
	t.Logf("density row: %v %v", v, err)
	switch {
	case err != nil && !errors.As(err, &un):
		t.Errorf("density row error %v", err)
	case err == nil && (v.Warning == nil || v.Warning.Input != "rho"):
		t.Errorf("density row: %+v", v)
	}
	// Near the range limits.
	v, err = ThermalConductivityRhoTU(Measured[float64]{Value: 500, StdDev: 1}, Measured[float64]{Value: 623.5, StdDev: 0.5})
	if err != nil || v.Warning == nil || v.Warning.Input != "t" {
		t.Errorf("t limit: %+v %v", v, err)
	}
	w, err := ThermalConductivityU(Measured[float64]{Value: 100 - 0.01, StdDev: 0.01}, Measured[float64]{Value: 700, StdDev: 0})
	if err != nil || w.Warning == nil || w.Warning.Input != "p" {
		t.Errorf("p limit: %+v %v", w, err)
	}
	// Region 3 near the B23 pressure.
	b := b23Pressure(700)
	w, err = ThermalConductivityU(Measured[float64]{Value: b + 0.01, StdDev: 0.01}, Measured[float64]{Value: 700, StdDev: 0})
	if err != nil || w.Warning == nil || w.Warning.Input != "p" {
		t.Errorf("b23 limit: %+v %v", w, err)
	}
}
