package steam

import (
	"errors"
	"math"
	"testing"
)

// fdGrad is the central-difference gradient of a plain function of n inputs.
func fdGrad(f func(x []float64) (float64, error), x, h []float64) []float64 {
	g := make([]float64, len(x))
	for i := range x {
		a, b := append([]float64(nil), x...), append([]float64(nil), x...)
		a[i] += h[i]
		b[i] -= h[i]
		fa, errA := f(a)
		fb, errB := f(b)
		if errA != nil || errB != nil {
			return nil
		}
		g[i] = (fa - fb) / (2 * h[i])
	}
	return g
}

func TestDielectricRefractiveGradients(t *testing.T) {
	cases := []struct {
		name string
		x, h []float64
		f    func(x []float64) (float64, error)
		prop func(v, s []float64, c [][]float64) (Propagated[float64], error)
	}{
		{
			"dielectric",
			[]float64{400, 500},
			[]float64{1e-3, 1e-3},
			func(x []float64) (float64, error) { return DielectricConstant(x[0], x[1]) }, DielectricConstantPropagate[float64],
		},
		{
			"refractive",
			[]float64{300, 900, 0.6},
			[]float64{1e-3, 1e-3, 1e-6},
			func(x []float64) (float64, error) { return RefractiveIndex(x[0], x[1], x[2]) }, RefractiveIndexPropagate[float64],
		},
	}
	for _, c := range cases {
		want, err := c.f(c.x)
		if err != nil {
			t.Fatal(err)
		}
		s := make([]float64, len(c.x))
		r, err := c.prop(c.x, s, nil)
		if err != nil || r.Output.Value != want || r.Output.StdDev != 0 {
			t.Fatalf("%s exact: %+v %v", c.name, r, err)
		}
		fd := fdGrad(c.f, c.x, c.h)
		for i := range fd {
			if math.Abs(r.Gradient[i]-fd[i]) > 1e-5*math.Abs(fd[i])+1e-10 {
				t.Fatalf("%s grad[%d] %v fd %v", c.name, i, r.Gradient[i], fd[i])
			}
		}
		// Correlation 1 between the inputs adds the cross terms.
		for i := range s {
			s[i] = 0.01
		}
		corr := make([][]float64, len(s))
		for i := range corr {
			corr[i] = make([]float64, len(s))
			for j := range corr[i] {
				corr[i][j] = 1
			}
		}
		ind, errInd := c.prop(c.x, s, nil)
		cor, err := c.prop(c.x, s, corr)
		if errInd != nil || err != nil || cor.Output.StdDev == ind.Output.StdDev {
			t.Fatalf("%s correlation: %v %v", c.name, cor.Output.StdDev, ind.Output.StdDev)
		}
		sum := 0.0
		for i := range s {
			sum += r.Gradient[i] * s[i]
		}
		if math.Abs(cor.Output.StdDev-math.Abs(sum)) > 1e-12*math.Abs(sum) {
			t.Fatalf("%s full correlation %v want %v", c.name, cor.Output.StdDev, math.Abs(sum))
		}
	}
}

func TestDielectricDiagnostics(t *testing.T) {
	// The range error of the plain call, the order of the inputs, and the warning.
	_, err := DielectricConstantU(Measured[float64]{Value: 400, StdDev: 1}, Measured[float64]{Value: 2000, StdDev: 1})
	var oor *OutOfRangeError
	if !errors.As(err, &oor) || oor.Name != "rho" {
		t.Fatalf("%v", err)
	}
	u, err := DielectricConstantU(Measured[float64]{Value: 400, StdDev: 1}, Measured[float64]{Value: 1299, StdDev: 1})
	if err != nil || u.Warning == nil || u.Warning.String() != "near_limit: rho" {
		t.Fatalf("%+v %v", u, err)
	}
	// rho = 0 has a vertical slope in rho only when the std_dev is not zero.
	if _, err = DielectricConstantPropagate([]float64{400, 0}, []float64{0, 0}, nil); err != nil {
		t.Fatalf("exact rho=0: %v", err)
	}
	r, err := RefractiveIndexU(Measured[float64]{Value: 300, StdDev: 0}, Measured[float64]{Value: 900, StdDev: 0}, Measured[float64]{Value: 0.6, StdDev: 0})
	want, errW := RefractiveIndex(300., 900., 0.6)
	if errW != nil || err != nil || r.Value != want || r.StdDev != 0 {
		t.Fatalf("%+v %v", r, err)
	}
}
