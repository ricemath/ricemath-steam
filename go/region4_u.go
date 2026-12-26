package steam

// satPressureDual is the saturation pressure of t with its derivative (analytic slope).
func satPressureDual(t float64) Dual {
	return Dual{V: satPressure64(t), D: []float64{satSlope64(t)}}
}

// satSlopeDual is dp/dt of the saturation line with its derivative (the slope formula differentiated).
func satSlopeDual(t float64) Dual {
	n := region4N
	c := func(v float64) Dual { return DualConst(v, 1) }
	tv := DualVar(t, 0, 1)
	dt := tv.Shift(-n[9])
	th := tv.Add(c(n[8]).Div(dt))
	thp := c(1).Sub(c(n[8]).Div(dt.Mul(dt)))
	a := th.Shift(n[0]).Mul(th).Shift(n[1])
	b := th.Scale(n[2]).Shift(n[3]).Mul(th).Shift(n[4])
	ap := th.Scale(2).Shift(n[0]).Mul(thp)
	bp := th.Scale(2 * n[2]).Shift(n[3]).Mul(thp)
	cp := th.Scale(2 * n[5]).Shift(n[6]).Mul(thp)
	beta := satPressureDual(t).Pow(0.5).Pow(0.5)
	betap := ap.Mul(beta).Mul(beta).Add(bp.Mul(beta)).Add(cp).Div(a.Scale(2).Mul(beta).Add(b)).Scale(-1)
	return beta.Mul(beta).Mul(beta).Scale(4).Mul(betap)
}

func satTFormula(eval Eval) Formula {
	return Formula{Inputs: []Input{{"t", 273.15, 647.096}}, Eval: eval}
}

func satPFormula(eval Eval) Formula {
	return Formula{Inputs: []Input{{"p", 0.000611212, 22.064}}, Eval: eval}
}

func satPressureFormula() Formula {
	return satTFormula(lift1(func(t float64) (float64, float64) { return satPressure64(t), satSlope64(t) }))
}

func satPressureSlopeFormula() Formula {
	return satTFormula(lift1(func(t float64) (float64, float64) {
		d := satSlopeDual(t)
		return satSlope64(t), d.D[0]
	}))
}

func satTemperatureFormula() Formula {
	return satPFormula(lift1(func(p float64) (float64, float64) {
		ts := satTemp64(p)
		return ts, 1 / satSlope64(ts)
	}))
}

func satTemperatureSlopeFormula() Formula {
	return satPFormula(func(x []float64) ([]float64, [][]float64, error) {
		ts := satTemp64(x[0])
		s1, s2 := satSlope64(ts), satSlopeDual(ts).D[0]
		return []float64{1 / s1}, [][]float64{{-s2 / (s1 * s1 * s1)}}, nil
	})
}

// SaturationPressureU is SaturationPressure with the uncertainty of t.
func SaturationPressureU[T Numeric](t Measured[T]) (Uncertain[T], error) {
	return uncertainOf(SaturationPressurePropagate([]T{t.Value}, []T{t.StdDev}, nil))
}

// SaturationPressurePropagate takes slices of values and standard deviations and an optional correlation matrix.
func SaturationPressurePropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	return propagateOne(ptrTo(satPressureFormula()), func() error {
		_, e := SaturationPressure(value[0])
		return e
	}, value, stdDev, corr)
}

// SaturationPressureSlopeU is SaturationPressureSlope with the uncertainty of t.
func SaturationPressureSlopeU[T Numeric](t Measured[T]) (Uncertain[T], error) {
	return uncertainOf(SaturationPressureSlopePropagate([]T{t.Value}, []T{t.StdDev}, nil))
}

// SaturationPressureSlopePropagate takes slices of values and standard deviations and an optional correlation matrix.
func SaturationPressureSlopePropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	return propagateOne(ptrTo(satPressureSlopeFormula()), func() error {
		_, e := SaturationPressureSlope(value[0])
		return e
	}, value, stdDev, corr)
}

// SaturationTemperatureU is SaturationTemperature with the uncertainty of p.
func SaturationTemperatureU[T Numeric](p Measured[T]) (Uncertain[T], error) {
	return uncertainOf(SaturationTemperaturePropagate([]T{p.Value}, []T{p.StdDev}, nil))
}

// SaturationTemperaturePropagate takes slices of values and standard deviations and an optional correlation matrix.
func SaturationTemperaturePropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	return propagateOne(ptrTo(satTemperatureFormula()), func() error {
		_, e := SaturationTemperature(value[0])
		return e
	}, value, stdDev, corr)
}

// SaturationTemperatureSlopeU is SaturationTemperatureSlope with the uncertainty of p.
func SaturationTemperatureSlopeU[T Numeric](p Measured[T]) (Uncertain[T], error) {
	return uncertainOf(SaturationTemperatureSlopePropagate([]T{p.Value}, []T{p.StdDev}, nil))
}

// SaturationTemperatureSlopePropagate takes slices of values and standard deviations and an optional correlation matrix.
func SaturationTemperatureSlopePropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	return propagateOne(ptrTo(satTemperatureSlopeFormula()), func() error {
		_, e := SaturationTemperatureSlope(value[0])
		return e
	}, value, stdDev, corr)
}

func vaporizationFormula() Formula {
	return Formula{
		Inputs: []Input{{"t", 273.15, 623.15}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			v, err := VaporizationEnthalpy(x[0])
			if err != nil {
				return nil, nil, err
			}
			p := satPressureDual(x[0])
			t := DualVar(x[0], 0, 1)
			pi1, tau1, g1 := region1GibbsDual(p, t)
			pi2, tau2, g2 := region2GibbsDual(p, t)
			h := stateDuals(p, t, pi2, tau2, &g2)[5].Sub(stateDuals(p, t, pi1, tau1, &g1)[5])
			return []float64{v}, [][]float64{h.D}, nil
		},
	}
}

// VaporizationEnthalpyU is VaporizationEnthalpy with the uncertainty of t.
func VaporizationEnthalpyU[T Numeric](t Measured[T]) (Uncertain[T], error) {
	return uncertainOf(VaporizationEnthalpyPropagate([]T{t.Value}, []T{t.StdDev}, nil))
}

// VaporizationEnthalpyPropagate takes slices of values and standard deviations and an optional correlation matrix.
func VaporizationEnthalpyPropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	return propagateOne(ptrTo(vaporizationFormula()), func() error {
		_, e := VaporizationEnthalpy(value[0])
		return e
	}, value, stdDev, corr)
}
