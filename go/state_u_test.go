package steam

import (
	"errors"
	"math"
	"testing"
)

func stateArray(s State[float64]) []float64 {
	return []float64{s.P, s.T, s.Rho, s.V, s.U, s.H, s.S, s.Cp, s.Cv, s.W}
}

func TestStateGroups(t *testing.T) {
	cases := []struct {
		name  string
		x     []float64
		plain func(p, t float64) (State[float64], error)
		prop  func(v, s []float64, c [][]float64) (UncertainState[float64], error)
	}{
		{"region1", []float64{10, 500}, Region1[float64], Region1Propagate[float64]},
		{"region2", []float64{1, 600}, Region2[float64], Region2Propagate[float64]},
		{"region5", []float64{1, 1500}, Region5[float64], Region5Propagate[float64]},
	}
	for _, c := range cases {
		want, err := c.plain(c.x[0], c.x[1])
		if err != nil {
			t.Fatal(c.name, err)
		}
		exact, err := c.prop(c.x, []float64{0, 0}, nil)
		if err != nil {
			t.Fatal(c.name, err)
		}
		h := []float64{1e-5 * c.x[0], 1e-3}
		for k, f := range exact.Fields() {
			if f.Err != nil || f.Output.Value != stateArray(want)[k] || f.Output.StdDev != 0 {
				t.Fatalf("%s field %d exact: %+v", c.name, k, f)
			}
			fd := fdGrad(func(x []float64) (float64, error) {
				s, e := c.plain(x[0], x[1])
				return stateArray(s)[k], e
			}, c.x, h)
			for i := range fd {
				if math.Abs(f.Gradient[i]-fd[i]) > 2e-4*math.Abs(fd[i])+1e-9 {
					t.Fatalf("%s field %d grad[%d] %v fd %v", c.name, k, i, f.Gradient[i], fd[i])
				}
			}
		}
		// Correlated and independent inputs differ; U equals Propagate.
		s := []float64{0.01 * c.x[0], 0.5}
		ind, errInd := c.prop(c.x, s, nil)
		cor, err := c.prop(c.x, s, [][]float64{{1, 0.8}, {0.8, 1}})
		if errInd != nil || err != nil || cor.H.Output.StdDev == ind.H.Output.StdDev {
			t.Fatalf("%s correlation %v", c.name, err)
		}
	}
	u, err := Region1U(Measured[float64]{Value: 10, StdDev: 0.01}, Measured[float64]{Value: 500, StdDev: 1})
	p, errP := Region1Propagate([]float64{10, 500}, []float64{0.01, 1}, nil)
	if errP != nil || err != nil || u.H.Output != p.H.Output || u.H.Output.StdDev <= 0 {
		t.Fatalf("U: %+v %v", u.H, err)
	}
}

func TestStateGroupDiagnostics(t *testing.T) {
	var oor *OutOfRangeError
	_, err := Region2U(Measured[float64]{Value: 1, StdDev: 0}, Measured[float64]{Value: 1200, StdDev: 0})
	if !errors.As(err, &oor) || oor.Name != "t" {
		t.Fatalf("%v", err)
	}
	u, err := Region1U(Measured[float64]{Value: 99.9, StdDev: 0.1}, Measured[float64]{Value: 500, StdDev: 0})
	if err != nil || u.H.Output.Warning == nil || u.H.Output.Warning.String() != "near_limit: p" {
		t.Fatalf("%+v %v", u.H, err)
	}
	// float32 values have the bits of the plain call.
	want, errW := Region5(float32(1), float32(1500))
	if errW != nil {
		t.Fatal(errW)
	}
	r, err := Region5U(Measured[float32]{Value: 1, StdDev: 0.01}, Measured[float32]{Value: 1500, StdDev: 1})
	if err != nil || r.Cp.Output.Value != want.Cp || r.W.Output.Value != want.W {
		t.Fatalf("%+v %v", r.Cp, err)
	}
}
