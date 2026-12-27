package steam

import (
	"errors"
	"math"
	"testing"
)

// fdSlope is a central difference of plain f at x.
func fdSlope(f func(float64) (float64, error), x, h float64) float64 {
	a, errA := f(x + h)
	b, errB := f(x - h)
	if errA != nil || errB != nil {
		return math.NaN()
	}
	return (a - b) / (2 * h)
}

type group1 struct {
	name  string
	x, h  float64
	plain func(float64) (float64, error)
	u     func(Measured[float64]) (Uncertain[float64], error)
	prop  func(v, s []float64, c [][]float64) (Propagated[float64], error)
	bad   float64
}

func oneInputGroups() []group1 {
	return []group1{
		{"B23Pressure", 700, 1e-3, B23Pressure[float64], B23PressureU[float64], B23PressurePropagate[float64], 500},
		{"B23Temperature", 30, 1e-4, B23Temperature[float64], B23TemperatureU[float64], B23TemperaturePropagate[float64], 5},
		{"SaturationPressure", 400, 1e-3, SaturationPressure[float64], SaturationPressureU[float64], SaturationPressurePropagate[float64], 100},
		{"SaturationPressureSlope", 400, 1e-3, SaturationPressureSlope[float64], SaturationPressureSlopeU[float64], SaturationPressureSlopePropagate[float64], 100},
		{"SaturationTemperature", 1.5, 1e-5, SaturationTemperature[float64], SaturationTemperatureU[float64], SaturationTemperaturePropagate[float64], 30},
		{"VaporizationEnthalpy", 400, 1e-3, VaporizationEnthalpy[float64], VaporizationEnthalpyU[float64], VaporizationEnthalpyPropagate[float64], 700},
		{"SaturationTemperatureSlope", 1.5, 1e-5, SaturationTemperatureSlope[float64], SaturationTemperatureSlopeU[float64], SaturationTemperatureSlopePropagate[float64], 30},
	}
}

func TestOneInputGroups(t *testing.T) {
	for _, g := range oneInputGroups() {
		want, err := g.plain(g.x)
		if err != nil {
			t.Fatal(g.name, err)
		}
		// Nominal bits and the zero standard deviation of an exact input.
		r, err := g.prop([]float64{g.x}, []float64{0}, nil)
		if err != nil || r.Output.Value != want || r.Output.StdDev != 0 {
			t.Fatalf("%s exact: %+v %v want %v", g.name, r, err, want)
		}
		// The gradient agrees with a central difference.
		fd := fdSlope(g.plain, g.x, g.h)
		if math.Abs(r.Gradient[0]-fd) > 1e-5*math.Abs(fd)+1e-12 {
			t.Fatalf("%s slope %v fd %v", g.name, r.Gradient[0], fd)
		}
		// U equals Propagate for the same std_dev.
		u, err := g.u(Measured[float64]{Value: g.x, StdDev: 1e-3})
		p, errP := g.prop([]float64{g.x}, []float64{1e-3}, [][]float64{{1}})
		if errP != nil || err != nil || u.Value != want || u.StdDev != p.Output.StdDev || u.StdDev == 0 {
			t.Fatalf("%s U: %+v vs %+v", g.name, u, p.Output)
		}
		// A correlation matrix of the wrong size, a bad std_dev and a plain error.
		var bc *BadCorrelationError
		if _, err := g.prop([]float64{g.x}, []float64{1}, [][]float64{{1, 0}, {0, 1}}); !errors.As(err, &bc) {
			t.Fatalf("%s corr: %v", g.name, err)
		}
		var bs *BadStdDevError
		if _, err := g.u(Measured[float64]{Value: g.x, StdDev: -1}); !errors.As(err, &bs) {
			t.Fatalf("%s std_dev: %v", g.name, err)
		}
		_, plainErr := g.plain(g.bad)
		if _, err := g.u(Measured[float64]{Value: g.bad, StdDev: 0.1}); err == nil || err.Error() != plainErr.Error() {
			t.Fatalf("%s plain error: %v want %v", g.name, err, plainErr)
		}
	}
}

func TestNearLimitWarning(t *testing.T) {
	u, err := B23PressureU(Measured[float64]{Value: 623.2, StdDev: 1})
	if err != nil || u.Warning == nil || u.Warning.String() != "near_limit: t" {
		t.Fatalf("%+v %v", u, err)
	}
	u, err = B23PressureU(Measured[float64]{Value: 700, StdDev: 1})
	if err != nil || u.Warning != nil {
		t.Fatal("unexpected warning")
	}
}

func TestFloat32Forms(t *testing.T) {
	want, errW := SaturationPressure(float32(400))
	if errW != nil {
		t.Fatal(errW)
	}
	u, err := SaturationPressureU(Measured[float32]{Value: 400, StdDev: 0.5})
	if err != nil || u.Value != want {
		t.Fatalf("%v %v want %v", u, err, want)
	}
}
