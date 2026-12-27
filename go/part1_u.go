package steam

// This file holds the U and Propagate forms of the first half of the missing list (see CHANGELOG.md).

// propagateMulti checks the inputs, runs the plain call for its error, and propagates all outputs.
func propagateMulti[T Numeric](f *Formula, plain func() error, value, stdDev []T, corr [][]float64) ([]Propagated[T], error) {
	in, err := measuredOf(value, stdDev, len(f.Inputs))
	if err != nil {
		return nil, err
	}
	u, names := make([]float64, len(in)), make([]string, len(in))
	for i, m := range in {
		u[i], names[i] = toF64(m.StdDev), f.Inputs[i].Name
	}
	if err := CheckInputs(u, names, corr); err != nil {
		return nil, err
	}
	if err := plain(); err != nil {
		return nil, err
	}
	return PropagateAll(*f, in, corr)
}

func region5CoefficientsFormula() Formula {
	return Formula{
		Inputs: []Input{{"p", 0, 50}, {"t", 1073.15, 2273.15}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			c, err := Region5ThermalCoefficients(x[0], x[1])
			if err != nil {
				return nil, nil, err
			}
			p, t := DualVar(x[0], 0, 2), DualVar(x[1], 1, 2)
			pi, tau, g := region5GibbsDual(p, t)
			gp, gpp, gtt, gpt := g[1], g[2], g[4], g[5]
			one := DualConst(1, 2)
			alpha := one.Sub(tau.Mul(gpt).Div(gp)).Div(t)
			kappa := pi.Mul(gpp).Div(gp).Div(p).Scale(-1)
			v := t.Scale(gasConstant).Mul(pi.Mul(gp)).Div(p.Scale(1000))
			cp := tau.Mul(tau).Mul(gtt).Scale(-gasConstant)
			mu := v.Scale(1000).Mul(t.Mul(alpha).Shift(-1)).Div(cp)
			return c[:], [][]float64{alpha.D, kappa.D, mu.D}, nil
		},
	}
}

// Region5ThermalCoefficientsU is Region5ThermalCoefficients with the uncertainty of p and t.
// The outputs are alpha, kappa and mu, in plain-call order.
func Region5ThermalCoefficientsU[T Numeric](p, t Measured[T]) ([3]Propagated[T], error) {
	return Region5ThermalCoefficientsPropagate([]T{p.Value, t.Value}, []T{p.StdDev, t.StdDev}, nil)
}

// Region5ThermalCoefficientsPropagate takes slices of values and standard deviations and an optional correlation matrix.
func Region5ThermalCoefficientsPropagate[T Numeric](value, stdDev []T, corr [][]float64) ([3]Propagated[T], error) {
	out, err := propagateMulti(ptr(region5CoefficientsFormula()), func() error {
		_, e := Region5ThermalCoefficients(value[0], value[1])
		return e
	}, value, stdDev, corr)
	var r [3]Propagated[T]
	copy(r[:], out)
	return r, err
}

// region5InverseState is the state at the root t of X(p,t)=x with the implicit derivative of t.
func region5InverseState(name string) Formula {
	entropy := name == "s"
	plain := Region5Ph[float64]
	idx := 5
	if entropy {
		plain, idx = Region5Ps[float64], 6
	}
	return Formula{
		Inputs: []Input{{"p", 0, 50}, {name, -1e300, 1e300}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			s, err := plain(x[0], x[1])
			if err != nil {
				return nil, nil, err
			}
			p, t := DualVar(x[0], 0, 2), DualVar(s.T, 1, 2)
			_, _, g := region5GibbsDual(p, t)
			xd := stateDuals(p, t, p, DualConst(1000, 2).Div(t), &g)[idx].D
			// Implicit derivative of X(p,t)=x: dt/dp = -X_p/X_t, dt/dx = 1/X_t.
			tn := Dual{V: s.T, D: []float64{-xd[0] / xd[1], 1 / xd[1]}}
			pn := DualVar(x[0], 0, 2)
			_, tau, gn := region5GibbsDual(pn, tn)
			d := stateDuals(pn, tn, pn, tau, &gn)
			vals := []float64{s.P, s.T, s.Rho, s.V, s.U, s.H, s.S, s.Cp, s.Cv, s.W}
			grads := make([][]float64, 10)
			for k := range grads {
				grads[k] = d[k].D
			}
			return vals, grads, nil
		},
	}
}

func region5InverseOf[T Numeric](name string, value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	plain := func() error { _, e := Region5Ph(value[0], value[1]); return e }
	if name == "s" {
		plain = func() error { _, e := Region5Ps(value[0], value[1]); return e }
	}
	out, err := propagateMulti(ptr(region5InverseState(name)), plain, value, stdDev, corr)
	if err != nil {
		return UncertainState[T]{}, err
	}
	// The limits of h and s depend on p: add their near_limit warning.
	p, x, ux := toF64(value[0]), toF64(value[1]), toF64(stdDev[1])
	prop := func(t float64) float64 {
		s, err := region5Eval[float64](p, t)
		if err != nil {
			return 0
		}
		if name == "s" {
			return s.S
		}
		return s.H
	}
	lo, hi := float64(fromF64[T](prop(1073.15))), float64(fromF64[T](prop(2273.15)))
	if w := nearRange(name, x, ux, lo, hi); w != nil {
		for i := range out {
			if out[i].Err == nil && out[i].Output.Warning == nil {
				out[i].Output.Warning = w
			}
		}
	}
	var fields [10]Propagated[T]
	copy(fields[:], out)
	return stateFrom(fields), nil
}

// Region5PhU is Region5Ph with the uncertainty of p and h. The slope is the implicit slope of h(p,t)=h.
func Region5PhU[T Numeric](p, h Measured[T]) (UncertainState[T], error) {
	return Region5PhPropagate([]T{p.Value, h.Value}, []T{p.StdDev, h.StdDev}, nil)
}

// Region5PhPropagate takes slices of values and standard deviations and an optional correlation matrix.
func Region5PhPropagate[T Numeric](value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	return region5InverseOf("h", value, stdDev, corr)
}

// Region5PsU is Region5Ps with the uncertainty of p and s. The slope is the implicit slope of s(p,t)=s.
func Region5PsU[T Numeric](p, s Measured[T]) (UncertainState[T], error) {
	return Region5PsPropagate([]T{p.Value, s.Value}, []T{p.StdDev, s.StdDev}, nil)
}

// Region5PsPropagate takes slices of values and standard deviations and an optional correlation matrix.
func Region5PsPropagate[T Numeric](value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	return region5InverseOf("s", value, stdDev, corr)
}
