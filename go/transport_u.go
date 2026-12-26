package steam

import "math"

// hornerDual evaluates a polynomial with constant coefficients at a dual number.
func hornerDual(coeffs []float64, x Dual) Dual {
	acc := DualConst(0, len(x.D))
	for i := len(coeffs) - 1; i >= 0; i-- {
		acc = acc.Mul(x).Shift(coeffs[i])
	}
	return acc
}

// transportDual is the viscosity-type product scale*zero(t)*exp(d*s) with its two partial derivatives.
func transportDual(rho, t Dual, h0 []float64, h1 [][]float64, scale float64) Dual {
	rinv := DualConst(647.096, len(t.D)).Div(t)
	dt := DualConst(647.096, len(t.D)).Sub(t).Div(t)
	d := rho.Scale(1 / 322.0)
	dm := d.Shift(-1)
	zero := t.Scale(1 / 647.096).Sqrt().Div(hornerDual(h0, rinv))
	s := DualConst(0, len(t.D))
	for i := len(h1) - 1; i >= 0; i-- {
		s = s.Mul(dt).Add(hornerDual(h1[i], dm))
	}
	return zero.Scale(scale).Mul(d.Mul(s).Exp())
}

func viscosityRows() [][]float64 {
	out := make([][]float64, len(viscosityH1))
	for i := range viscosityH1 {
		out[i] = viscosityH1[i][:]
	}
	return out
}

func conductivityRows() [][]float64 {
	out := make([][]float64, len(conductivityL1))
	for i := range conductivityL1 {
		out[i] = conductivityL1[i][:]
	}
	return out
}

func viscosityFormula() Formula {
	h1 := viscosityRows()
	return Formula{
		Inputs: []Input{{"rho", 0, math.Inf(1)}, {"t", 273.15, 1173.15}},
		ZeroOK: []bool{true, false},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			v, err := Viscosity(x[0], x[1])
			if err != nil {
				return nil, nil, err
			}
			g := transportDual(DualVar(x[0], 0, 2), DualVar(x[1], 1, 2), viscosityH0, h1, 1e-4)
			return []float64{v}, [][]float64{g.D}, nil
		},
	}
}

func backgroundFormula() Formula {
	l1 := conductivityRows()
	return Formula{
		Inputs: []Input{{"rho", 0, math.Inf(1)}, {"t", 273.15, 1173.15}},
		ZeroOK: []bool{true, false},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			v, err := ThermalConductivityBackground(x[0], x[1])
			if err != nil {
				return nil, nil, err
			}
			g := transportDual(DualVar(x[0], 0, 2), DualVar(x[1], 1, 2), conductivityL0, l1, 1e-3)
			return []float64{v}, [][]float64{g.D}, nil
		},
	}
}

func surfaceFormula() Formula {
	return Formula{
		Inputs: []Input{{"t", 273.15, 647.096}},
		Eval: lift1(func(t float64) (float64, float64) {
			v, err := SurfaceTension(t)
			if err != nil {
				return v, 0
			}
			tau := (647.096 - t) / 647.096
			if tau <= 0 {
				return v, 0
			}
			const scale, exponent, correction = 0.2358, 1.256, 0.625
			return v, -scale * (exponent*math.Pow(tau, exponent-1)*(1-correction*tau) - correction*math.Pow(tau, exponent)) / 647.096
		}),
	}
}

// SurfaceTensionU is SurfaceTension with the uncertainty of t.
func SurfaceTensionU[T Numeric](t Measured[T]) (Uncertain[T], error) {
	return uncertainOf(SurfaceTensionPropagate([]T{t.Value}, []T{t.StdDev}, nil))
}

// SurfaceTensionPropagate takes slices of values and standard deviations and an optional correlation matrix.
func SurfaceTensionPropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	return propagateOne(ptrTo(surfaceFormula()), func() error {
		_, e := SurfaceTension(value[0])
		return e
	}, value, stdDev, corr)
}

// ViscosityU is Viscosity with the uncertainty of rho and t, in plain-call order.
func ViscosityU[T Numeric](rho, t Measured[T]) (Uncertain[T], error) {
	return uncertainOf(ViscosityPropagate([]T{rho.Value, t.Value}, []T{rho.StdDev, t.StdDev}, nil))
}

// ViscosityPropagate takes slices of values and standard deviations and an optional correlation matrix.
func ViscosityPropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	return propagateOne(ptrTo(viscosityFormula()), func() error {
		_, e := Viscosity(value[0], value[1])
		return e
	}, value, stdDev, corr)
}

// ThermalConductivityBackgroundU is ThermalConductivityBackground with the uncertainty of rho and t.
func ThermalConductivityBackgroundU[T Numeric](rho, t Measured[T]) (Uncertain[T], error) {
	return uncertainOf(ThermalConductivityBackgroundPropagate([]T{rho.Value, t.Value}, []T{rho.StdDev, t.StdDev}, nil))
}

// ThermalConductivityBackgroundPropagate takes slices of values and standard deviations and an optional correlation matrix.
func ThermalConductivityBackgroundPropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	return propagateOne(ptrTo(backgroundFormula()), func() error {
		_, e := ThermalConductivityBackground(value[0], value[1])
		return e
	}, value, stdDev, corr)
}
