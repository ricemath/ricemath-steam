package steam

import "math"

func dielectricDual(t, rho Dual) Dual {
	n := len(t.D)
	c := func(v float64) Dual { return DualConst(v, n) }
	eps0 := 1 / (4e-7 * math.Pi * 299792458. * 299792458.)
	molar := rho.Scale(1 / 0.018015268)
	delta := molar.Scale(1 / (322 / 0.018015268))
	tau := c(647.096).Div(t)
	g := c(1)
	for _, row := range dielectricTable {
		g = g.Add(delta.Pow(row[1]).Mul(tau.Pow(row[2])).Scale(row[0]))
	}
	g = g.Add(delta.Mul(t.Scale(1.0 / 228).Shift(-1).Pow(-1.2)).Scale(0.196096504426e-2))
	a := molar.Mul(g).Div(t).Scale(6.0221367e23 * 6.138e-30 * 6.138e-30 / (eps0 * 1.380658e-23))
	b := molar.Scale(6.0221367e23 * 1.636e-40 / (3 * eps0))
	root := a.Scale(2).Shift(9).Add(b.Scale(18)).Add(a.Mul(a)).Add(a.Mul(b).Scale(10)).Add(b.Mul(b).Scale(9)).Sqrt()
	return a.Shift(1).Add(b.Scale(5)).Add(root).Div(b.Scale(-4).Shift(4))
}

func refractiveDual(t, rho, lam Dual) Dual {
	n := len(t.D)
	c := func(v float64) Dual { return DualConst(v, n) }
	tb, rb, lb := t.Scale(1/273.15), rho.Scale(1/1000.), lam.Scale(1/0.589)
	l2 := lb.Mul(lb)
	sum := c(0.244257733).Add(rb.Scale(9.74634476e-3)).Add(tb.Scale(-3.73234996e-3))
	sum = sum.Add(l2.Mul(tb).Scale(2.68678472e-4)).Add(c(1.58920570e-3).Div(l2))
	sum = sum.Add(c(2.45934259e-3).Div(l2.Shift(-0.2292020 * 0.2292020)))
	sum = sum.Add(c(0.900704920).Div(l2.Shift(-5.432937 * 5.432937))).Add(rb.Mul(rb).Scale(-1.66626219e-2))
	x := rb.Mul(sum)
	return x.Scale(2).Shift(1).Div(x.Scale(-1).Shift(1)).Sqrt()
}

func dielectricFormula() Formula {
	return Formula{
		Inputs: []Input{{"t", 238, 873}, {"rho", 0, 1300}},
		ZeroOK: []bool{false, true},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			v, err := DielectricConstant(x[0], x[1])
			if err != nil {
				return nil, nil, err
			}
			return []float64{v}, [][]float64{dielectricDual(DualVar(x[0], 0, 2), DualVar(x[1], 1, 2)).D}, nil
		},
	}
}

func refractiveFormula() Formula {
	return Formula{
		Inputs: []Input{{"t", 261.15, 773.15}, {"rho", 0, 1060}, {"wavelength", 0.2, 1.1}},
		ZeroOK: []bool{false, true, false},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			v, err := RefractiveIndex(x[0], x[1], x[2])
			if err != nil {
				return nil, nil, err
			}
			return []float64{v}, [][]float64{refractiveDual(DualVar(x[0], 0, 3), DualVar(x[1], 1, 3), DualVar(x[2], 2, 3)).D}, nil
		},
	}
}

// DielectricConstantU is DielectricConstant with the uncertainty of t and rho, in plain-call order.
func DielectricConstantU[T Numeric](t, rho Measured[T]) (Uncertain[T], error) {
	return uncertainOf(DielectricConstantPropagate([]T{t.Value, rho.Value}, []T{t.StdDev, rho.StdDev}, nil))
}

// DielectricConstantPropagate takes slices of values and standard deviations and an optional correlation matrix.
func DielectricConstantPropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	return propagateOne(ptrTo(dielectricFormula()), func() error {
		_, e := DielectricConstant(value[0], value[1])
		return e
	}, value, stdDev, corr)
}

// RefractiveIndexU is RefractiveIndex with the uncertainty of t, rho and wavelength, in plain-call order.
func RefractiveIndexU[T Numeric](t, rho, wavelength Measured[T]) (Uncertain[T], error) {
	return uncertainOf(RefractiveIndexPropagate([]T{t.Value, rho.Value, wavelength.Value},
		[]T{t.StdDev, rho.StdDev, wavelength.StdDev}, nil))
}

// RefractiveIndexPropagate takes slices of values and standard deviations and an optional correlation matrix.
func RefractiveIndexPropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	return propagateOne(ptrTo(refractiveFormula()), func() error {
		_, e := RefractiveIndex(value[0], value[1], value[2])
		return e
	}, value, stdDev, corr)
}
