package steam

import "math"

const b23N3, b23N5 = 0.10192970039326e-2, 0.13918839778870e2

func b23PressureFormula() Formula {
	return Formula{
		Inputs: []Input{{"t", 623.15, 863.15}},
		Eval: lift1(func(t float64) (float64, float64) {
			return b23Pressure(t), 2*b23N3*t + -0.11671859879975e1
		}),
	}
}

func b23TemperatureFormula() Formula {
	return Formula{
		Inputs: []Input{{"p", 16.5291643, 100}},
		Eval: lift1(func(p float64) (float64, float64) {
			r := math.Sqrt((p - b23N5) / b23N3)
			return 0.57254459862746e3 + r, 0.5 / (b23N3 * r)
		}),
	}
}

// B23PressureU is B23Pressure with the uncertainty of t. The value has the bits of B23Pressure.
func B23PressureU[T Numeric](t Measured[T]) (Uncertain[T], error) {
	return uncertainOf(B23PressurePropagate([]T{t.Value}, []T{t.StdDev}, nil))
}

// B23PressurePropagate takes slices of values and standard deviations and an optional correlation matrix.
func B23PressurePropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	return propagateOne(ptrTo(b23PressureFormula()), func() error {
		_, e := B23Pressure(value[0])
		return e
	}, value, stdDev, corr)
}

// B23TemperatureU is B23Temperature with the uncertainty of p.
func B23TemperatureU[T Numeric](p Measured[T]) (Uncertain[T], error) {
	return uncertainOf(B23TemperaturePropagate([]T{p.Value}, []T{p.StdDev}, nil))
}

// B23TemperaturePropagate takes slices of values and standard deviations and an optional correlation matrix.
func B23TemperaturePropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	return propagateOne(ptrTo(b23TemperatureFormula()), func() error {
		_, e := B23Temperature(value[0])
		return e
	}, value, stdDev, corr)
}
