package steam

// UncertainState holds the ten fields of State, each with its standard deviation and gradient.
// A field that has no correct standard deviation has NaN values and Err set (see Propagated).
type UncertainState[T Float] struct {
	P, T, Rho, V, U, H, S, Cp, Cv, W Propagated[T]
}

// Fields returns the fields in the order of State.
func (s UncertainState[T]) Fields() [10]Propagated[T] {
	return [10]Propagated[T]{s.P, s.T, s.Rho, s.V, s.U, s.H, s.S, s.Cp, s.Cv, s.W}
}

func stateFrom[T Float](f [10]Propagated[T]) UncertainState[T] {
	return UncertainState[T]{f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7], f[8], f[9]}
}

// seriesDual is the sum of n*x^i*y^j and its partial derivatives with dual arguments.
func seriesDual(table []term, x, y Dual) [6]Dual {
	n := len(x.D)
	f, fx, fxx, fy, fyy, fxy := DualConst(0, n), DualConst(0, n), DualConst(0, n), DualConst(0, n), DualConst(0, n), DualConst(0, n)
	for _, t := range table {
		i, j, c := float64(t.i), float64(t.j), t.n
		add := func(acc Dual, k float64, ei, ej float64) Dual {
			if k == 0 {
				return acc
			}
			return acc.Add(x.Pow(ei).Mul(y.Pow(ej)).Scale(c * k))
		}
		f = add(f, 1, i, j)
		fx = add(fx, i, i-1, j)
		fxx = add(fxx, i*(i-1), i-2, j)
		fy = add(fy, j, i, j-1)
		fyy = add(fyy, j*(j-1), i, j-2)
		fxy = add(fxy, i*j, i-1, j-1)
	}
	return [6]Dual{f, fx, fxx, fy, fyy, fxy}
}

// idealDual is the sum of n*y^j and its first and second derivatives.
func idealDual(table []term, y Dual) (s0, s1, s2 Dual) {
	n := len(y.D)
	s0, s1, s2 = DualConst(0, n), DualConst(0, n), DualConst(0, n)
	for _, t := range table {
		j, c := float64(t.j), t.n
		s0 = s0.Add(y.Pow(j).Scale(c))
		if j != 0 {
			s1 = s1.Add(y.Pow(j - 1).Scale(c * j))
		}
		if j != 0 && j != 1 {
			s2 = s2.Add(y.Pow(j - 2).Scale(c * j * (j - 1)))
		}
	}
	return
}

type gibbsDual [6]Dual

func region1GibbsDual(p, t Dual) (pi, tau Dual, g gibbsDual) {
	pi, tau = p.Scale(1/16.53), DualConst(1386, len(t.D)).Div(t)
	sd := seriesDual(region1Table, pi.Scale(-1).Shift(7.1), tau.Shift(-1.222))
	f, fx, fxx, fy, fyy, fxy := sd[0], sd[1], sd[2], sd[3], sd[4], sd[5]
	return pi, tau, gibbsDual{f, fx.Scale(-1), fxx, fy, fyy, fxy.Scale(-1)}
}

func region2GibbsDual(p, t Dual) (pi, tau Dual, g gibbsDual) {
	tau = DualConst(540, len(t.D)).Div(t)
	sd := seriesDual(region2Residual, p, tau.Shift(-0.5))
	f, fx, fxx, fy, fyy, fxy := sd[0], sd[1], sd[2], sd[3], sd[4], sd[5]
	i0, i1, i2 := idealDual(region2Ideal, tau)
	return p, tau, idealGibbs(p, f, fx, fxx, fy, fyy, fxy, i0, i1, i2)
}

func region5GibbsDual(p, t Dual) (pi, tau Dual, g gibbsDual) {
	tau = DualConst(1000, len(t.D)).Div(t)
	sd := seriesDual(region5Residual, p, tau)
	f, fx, fxx, fy, fyy, fxy := sd[0], sd[1], sd[2], sd[3], sd[4], sd[5]
	i0, i1, i2 := idealDual(region5Ideal, tau)
	return p, tau, idealGibbs(p, f, fx, fxx, fy, fyy, fxy, i0, i1, i2)
}

func idealGibbs(pi, f, fx, fxx, fy, fyy, fxy, i0, i1, i2 Dual) gibbsDual {
	one := DualConst(1, len(pi.D))
	return gibbsDual{pi.Log().Add(i0).Add(f), one.Div(pi).Add(fx), fxx.Sub(one.Div(pi.Mul(pi))), i1.Add(fy), i2.Add(fyy), fxy}
}

// stateDuals are the ten state fields with derivatives, from the Gibbs derivatives.
func stateDuals(p, t, pi, tau Dual, d *gibbsDual) [10]Dual {
	g, gp, gpp, gt, gtt, gpt := d[0], d[1], d[2], d[3], d[4], d[5]
	rt := t.Scale(gasConstant)
	v := rt.Mul(pi.Mul(gp)).Div(p.Scale(1000))
	tt := tau.Mul(tau)
	a := gp.Sub(tau.Mul(gpt))
	w := rt.Scale(1000).Mul(gp.Mul(gp)).Div(a.Mul(a).Div(tt.Mul(gtt)).Sub(gpp)).Sqrt()
	one := DualConst(1, len(p.D))
	return [10]Dual{
		p, t, one.Div(v), v, rt.Mul(tau.Mul(gt).Sub(pi.Mul(gp))), rt.Mul(tau.Mul(gt)),
		tau.Mul(gt).Sub(g).Scale(gasConstant), tt.Mul(gtt).Scale(-gasConstant),
		a.Mul(a).Div(gpp).Sub(tt.Mul(gtt)).Scale(gasConstant), w,
	}
}

func stateFormula(in []Input, plain func(p, t float64) (State[float64], error), gd func(p, t Dual) (Dual, Dual, gibbsDual)) Formula {
	return Formula{
		Inputs: in,
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			s, err := plain(x[0], x[1])
			if err != nil {
				return nil, nil, err
			}
			p, t := DualVar(x[0], 0, 2), DualVar(x[1], 1, 2)
			pi, tau, g := gd(p, t)
			d := stateDuals(p, t, pi, tau, &g)
			vals := []float64{s.P, s.T, s.Rho, s.V, s.U, s.H, s.S, s.Cp, s.Cv, s.W}
			grads := make([][]float64, 10)
			for k := range grads {
				grads[k] = d[k].D
			}
			return vals, grads, nil
		},
	}
}

func region1Formula() Formula {
	return stateFormula([]Input{{"p", 0, 100}, {"t", 273.15, 623.15}}, Region1[float64], region1GibbsDual)
}

func region2Formula() Formula {
	return stateFormula([]Input{{"p", 0, 100}, {"t", 273.15, 1073.15}}, Region2[float64], region2GibbsDual)
}

func region5Formula() Formula {
	return stateFormula([]Input{{"p", 0, 50}, {"t", 1073.15, 2273.15}}, Region5[float64], region5GibbsDual)
}

func propagateState[T Numeric](f *Formula, plain func() error, value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	in, err := measuredOf(value, stdDev, 2)
	if err != nil {
		return UncertainState[T]{}, err
	}
	u := []float64{toF64(in[0].StdDev), toF64(in[1].StdDev)}
	if inputErr := CheckInputs(u, []string{"p", "t"}, corr); inputErr != nil {
		return UncertainState[T]{}, inputErr
	}
	if plainErr := plain(); plainErr != nil {
		return UncertainState[T]{}, plainErr
	}
	out, err := PropagateAll(*f, in, corr)
	if err != nil {
		return UncertainState[T]{}, err
	}
	var fields [10]Propagated[T]
	copy(fields[:], out)
	return stateFrom(fields), nil
}

// Region1U is Region1 with the uncertainty of p and t, in plain-call order.
func Region1U[T Numeric](p, t Measured[T]) (UncertainState[T], error) {
	return Region1Propagate([]T{p.Value, t.Value}, []T{p.StdDev, t.StdDev}, nil)
}

// Region1Propagate takes slices of values and standard deviations and an optional correlation matrix.
func Region1Propagate[T Numeric](value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	return propagateState(ptrTo(region1Formula()), func() error { _, e := Region1(value[0], value[1]); return e }, value, stdDev, corr)
}

// Region2U is Region2 with the uncertainty of p and t, in plain-call order.
func Region2U[T Numeric](p, t Measured[T]) (UncertainState[T], error) {
	return Region2Propagate([]T{p.Value, t.Value}, []T{p.StdDev, t.StdDev}, nil)
}

// Region2Propagate takes slices of values and standard deviations and an optional correlation matrix.
func Region2Propagate[T Numeric](value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	return propagateState(ptrTo(region2Formula()), func() error { _, e := Region2(value[0], value[1]); return e }, value, stdDev, corr)
}

// Region5U is Region5 with the uncertainty of p and t, in plain-call order.
func Region5U[T Numeric](p, t Measured[T]) (UncertainState[T], error) {
	return Region5Propagate([]T{p.Value, t.Value}, []T{p.StdDev, t.StdDev}, nil)
}

// Region5Propagate takes slices of values and standard deviations and an optional correlation matrix.
func Region5Propagate[T Numeric](value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	return propagateState(ptrTo(region5Formula()), func() error { _, e := Region5(value[0], value[1]); return e }, value, stdDev, corr)
}
