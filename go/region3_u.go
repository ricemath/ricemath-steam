package steam

// region3Duals are the ten state fields [p t rho v u h s cp cv w] of region 3 with derivatives.
func region3Duals(rho, t Dual) [10]Dual {
	n := len(t.D)
	one := DualConst(1, n)
	delta, tau := rho.Scale(1.0/322), DualConst(647.096, n).Div(t)
	sd := seriesDual(region3Table, delta, tau)
	f, fd, fdd, ft, ftt, fdt := sd[0], sd[1], sd[2], sd[3], sd[4], sd[5]
	f = f.Add(delta.Log().Scale(region3N1))
	fd = fd.Add(one.Div(delta).Scale(region3N1))
	fdd = fdd.Sub(one.Div(delta.Mul(delta)).Scale(region3N1))
	rt, tt := t.Scale(gasConstant), tau.Mul(tau)
	dfd, tft := delta.Mul(fd), tau.Mul(ft)
	b := dfd.Sub(delta.Mul(tau).Mul(fdt))
	c := delta.Scale(2).Mul(fd).Add(delta.Mul(delta).Mul(fdd))
	return [10]Dual{
		rho.Mul(rt).Mul(dfd).Scale(1.0 / 1000), t, rho, one.Div(rho), rt.Mul(tft), rt.Mul(tft.Add(dfd)),
		tft.Sub(f).Scale(gasConstant), b.Mul(b).Div(c).Sub(tt.Mul(ftt)).Scale(gasConstant), tt.Mul(ftt).Scale(-gasConstant),
		rt.Scale(1000).Mul(c.Sub(b.Mul(b).Div(tt.Mul(ftt)))).Sqrt(),
	}
}

func stateVals(s State[float64]) []float64 {
	return []float64{s.P, s.T, s.Rho, s.V, s.U, s.H, s.S, s.Cp, s.Cv, s.W}
}

func gradsOf(d *[10]Dual) [][]float64 {
	g := make([][]float64, 10)
	for k := range g {
		g[k] = d[k].D
	}
	return g
}

func region3Formula() Formula {
	return Formula{
		Inputs: []Input{{"rho", 0, 1e300}, {"t", 623.15, 863.15}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			s, err := Region3(x[0], x[1])
			if err != nil {
				return nil, nil, err
			}
			dv := region3Duals(DualVar(x[0], 0, 2), DualVar(x[1], 1, 2))
			return stateVals(s), gradsOf(&dv), nil
		},
	}
}

func region3PtFormula() Formula {
	return Formula{
		Inputs: []Input{{"p", 0, 100}, {"t", 647.096, 863.15}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			s, err := Region3Pt(x[0], x[1])
			if err != nil {
				return nil, nil, err
			}
			// Implicit derivative of p(rho,t)=p: drho/dp = 1/p_rho, drho/dt = -p_t/p_rho.
			pd := region3Duals(DualVar(s.Rho, 0, 2), DualVar(x[1], 1, 2))[0]
			rho := Dual{V: s.Rho, D: []float64{1 / pd.D[0], -pd.D[1] / pd.D[0]}}
			d := region3Duals(rho, DualVar(x[1], 1, 2))
			d[0] = DualVar(x[0], 0, 2)
			return stateVals(s), gradsOf(&d), nil
		},
	}
}

func saturatedRegion3Formula(liquid bool) Formula {
	plain := SaturatedVaporRegion3[float64]
	if liquid {
		plain = SaturatedLiquidRegion3[float64]
	}
	return Formula{
		Inputs: []Input{{"t", 623.15, 647.0}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			s, err := plain(x[0])
			if err != nil {
				return nil, nil, err
			}
			// Implicit derivative of p(rho,t)=ps(t): drho/dt = (ps' - p_t)/p_rho.
			pd := region3Duals(DualVar(s.Rho, 0, 2), DualVar(x[0], 1, 2))[0]
			slope := satSlope64(x[0])
			rho := Dual{V: s.Rho, D: []float64{(slope - pd.D[1]) / pd.D[0]}}
			d := region3Duals(rho, DualVar(x[0], 0, 1))
			d[0] = Dual{V: satPressure64(x[0]), D: []float64{slope}}
			return stateVals(s), gradsOf(&d), nil
		},
	}
}

func stateOf[T Numeric](f *Formula, plain func() error, value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	out, err := propagateMulti(f, plain, value, stdDev, corr)
	if err != nil {
		return UncertainState[T]{}, err
	}
	var fields [10]Propagated[T]
	copy(fields[:], out)
	return stateFrom(fields), nil
}

// Region3U is Region3 with the uncertainty of rho and t, in plain-call order.
func Region3U[T Numeric](rho, t Measured[T]) (UncertainState[T], error) {
	return Region3Propagate([]T{rho.Value, t.Value}, []T{rho.StdDev, t.StdDev}, nil)
}

// Region3Propagate takes slices of values and standard deviations and an optional correlation matrix.
func Region3Propagate[T Numeric](value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	return stateOf(ptr(region3Formula()), func() error { _, e := Region3(value[0], value[1]); return e }, value, stdDev, corr)
}

// Region3PtU is Region3Pt with the uncertainty of p and t. The slope of the density is implicit.
func Region3PtU[T Numeric](p, t Measured[T]) (UncertainState[T], error) {
	return Region3PtPropagate([]T{p.Value, t.Value}, []T{p.StdDev, t.StdDev}, nil)
}

// Region3PtPropagate takes slices of values and standard deviations and an optional correlation matrix.
func Region3PtPropagate[T Numeric](value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	s, err := stateOf(ptr(region3PtFormula()), func() error { _, e := Region3Pt(value[0], value[1]); return e }, value, stdDev, corr)
	if err != nil {
		return s, err
	}
	// The lower limit of p is B23(t): add its near_limit warning (p first, as in the Rust core).
	lo := float64(fromF64[T](max(b23Pressure(toF64(value[1])), 0)))
	if w := nearRange("p", toF64(value[0]), toF64(stdDev[0]), lo, float64(fromF64[T](100))); w != nil {
		f := s.Fields()
		for i := range f {
			if f[i].Err == nil {
				f[i].Output.Warning = w
			}
		}
		s = stateFrom(f)
	}
	return s, nil
}

// SaturatedLiquidRegion3U is SaturatedLiquidRegion3 with the uncertainty of t.
func SaturatedLiquidRegion3U[T Numeric](t Measured[T]) (UncertainState[T], error) {
	return SaturatedLiquidRegion3Propagate([]T{t.Value}, []T{t.StdDev}, nil)
}

// SaturatedLiquidRegion3Propagate takes slices of values and standard deviations and an optional correlation matrix.
func SaturatedLiquidRegion3Propagate[T Numeric](value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	return stateOf(ptr(saturatedRegion3Formula(true)), func() error { _, e := SaturatedLiquidRegion3(value[0]); return e }, value, stdDev, corr)
}

// SaturatedVaporRegion3U is SaturatedVaporRegion3 with the uncertainty of t.
func SaturatedVaporRegion3U[T Numeric](t Measured[T]) (UncertainState[T], error) {
	return SaturatedVaporRegion3Propagate([]T{t.Value}, []T{t.StdDev}, nil)
}

// SaturatedVaporRegion3Propagate takes slices of values and standard deviations and an optional correlation matrix.
func SaturatedVaporRegion3Propagate[T Numeric](value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	return stateOf(ptr(saturatedRegion3Formula(false)), func() error { _, e := SaturatedVaporRegion3(value[0]); return e }, value, stdDev, corr)
}

// setWarning puts w on every usable output that has no warning.
func setWarning[T Float](out []Propagated[T], w *Warning) {
	if w == nil {
		return
	}
	for i := range out {
		if out[i].Err == nil && out[i].Output.Warning == nil {
			out[i].Output.Warning = w
		}
	}
}

func metastableGibbsDual(p, t Dual) (pi, tau Dual, g gibbsDual) {
	tau = DualConst(540, len(t.D)).Div(t)
	sd := seriesDual(metastableResidual, p, tau.Shift(-0.5))
	f, fx, fxx, fy, fyy, fxy := sd[0], sd[1], sd[2], sd[3], sd[4], sd[5]
	i0, i1, i2 := idealDual(metastableIdeal, tau)
	return p, tau, idealGibbs(p, f, fx, fxx, fy, fyy, fxy, i0, i1, i2)
}

// Region2MetastableU is Region2Metastable with the uncertainty of p and t, in plain-call order.
func Region2MetastableU[T Numeric](p, t Measured[T]) (UncertainState[T], error) {
	return Region2MetastablePropagate([]T{p.Value, t.Value}, []T{p.StdDev, t.StdDev}, nil)
}

// Region2MetastablePropagate takes slices of values and standard deviations and an optional correlation matrix.
func Region2MetastablePropagate[T Numeric](value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	f := stateFormula([]Input{{"p", 0.000611657, 10}, {"t", -1e300, 1e300}}, Region2Metastable[float64], metastableGibbsDual)
	s, err := stateOf(&f, func() error { _, e := Region2Metastable(value[0], value[1]); return e }, value, stdDev, corr)
	if err != nil {
		return s, err
	}
	// The limits of t depend on p: the 5% moisture line and the saturation temperature.
	p := toF64(value[0])
	ts, err := SaturationTemperature(p)
	if err != nil {
		return s, err
	}
	lo, err := metastableLower(p, ts)
	if err != nil {
		return s, err
	}
	out := s.Fields()
	setWarning(out[:], nearRange("t", toF64(value[1]), toF64(stdDev[1]), float64(fromF64[T](lo)), float64(fromF64[T](ts))))
	return stateFrom(out), nil
}
