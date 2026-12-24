package steam

import (
	"math"
	"testing"
)

func TestTransportAndSurfaceGradients(t *testing.T) {
	cases := []struct {
		name string
		x, h []float64
		f    func(x []float64) (float64, error)
		prop func(v, s []float64, c [][]float64) (Propagated[float64], error)
	}{
		{
			"surface",
			[]float64{400},
			[]float64{1e-4},
			func(x []float64) (float64, error) { return SurfaceTension(x[0]) }, SurfaceTensionPropagate[float64],
		},
		{
			"viscosity",
			[]float64{998, 300},
			[]float64{1e-3, 1e-4},
			func(x []float64) (float64, error) { return Viscosity(x[0], x[1]) }, ViscosityPropagate[float64],
		},
		{
			"background",
			[]float64{800, 500},
			[]float64{1e-3, 1e-4},
			func(x []float64) (float64, error) { return ThermalConductivityBackground(x[0], x[1]) }, ThermalConductivityBackgroundPropagate[float64],
		},
		{
			"background rho 0",
			[]float64{0.01, 900},
			[]float64{1e-6, 1e-4},
			func(x []float64) (float64, error) { return ThermalConductivityBackground(x[0], x[1]) }, ThermalConductivityBackgroundPropagate[float64],
		},
	}
	for _, c := range cases {
		want, err := c.f(c.x)
		if err != nil {
			t.Fatal(c.name, err)
		}
		r, err := c.prop(c.x, make([]float64, len(c.x)), nil)
		if err != nil || r.Output.Value != want || r.Output.StdDev != 0 {
			t.Fatalf("%s exact: %+v %v", c.name, r, err)
		}
		fd := fdGrad(c.f, c.x, c.h)
		for i := range fd {
			if math.Abs(r.Gradient[i]-fd[i]) > 1e-5*math.Abs(fd[i])+1e-10 {
				t.Fatalf("%s grad[%d] %v fd %v", c.name, i, r.Gradient[i], fd[i])
			}
		}
	}
}

func TestTransportDiagnostics(t *testing.T) {
	// rho = 0 is valid for both transport functions and gives the near_limit warning for rho.
	u, err := ViscosityU(Measured[float64]{Value: 0, StdDev: 0.1}, Measured[float64]{Value: 300, StdDev: 0})
	if err != nil || u.Warning == nil || u.Warning.String() != "near_limit: rho" {
		t.Fatalf("%+v %v", u, err)
	}
	// Surface tension at the critical temperature is zero with zero slope (clamp S2).
	r, err := SurfaceTensionPropagate([]float64{647.096}, []float64{0.1}, nil)
	if err != nil || r.Output.Value != 0 || r.Gradient[0] != 0 {
		t.Fatalf("%+v %v", r, err)
	}
	// A plain error comes back unchanged.
	_, err = ThermalConductivityBackgroundU(Measured[float64]{Value: 1, StdDev: 0}, Measured[float64]{Value: 100, StdDev: 0})
	_, plain := ThermalConductivityBackground(1., 100.)
	if err == nil || err.Error() != plain.Error() {
		t.Fatalf("%v want %v", err, plain)
	}
}
