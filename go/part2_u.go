package steam

import "math"

// This file holds the U and Propagate forms of the second half of the missing list (see CHANGELOG.md).

// regionDuals are the ten state fields of region 1, 2 or 5 at dual p and t.
func regionDuals(r Region, p, t Dual) [10]Dual {
	gd := region1GibbsDual
	if r == RegionTwo {
		gd = region2GibbsDual
	}
	if r == RegionFive {
		gd = region5GibbsDual
	}
	pi, tau, g := gd(p, t)
	return stateDuals(p, t, pi, tau, &g)
}

// regionOrZero is the region of p and t; an input outside the range gives the zero region, as the plain call has rejected it before.
func regionOrZero(p, t float64) Region {
	r, err := RegionOf(p, t)
	if err != nil {
		return 0
	}
	return r
}

func valuesOf(d *[10]Dual) []float64 {
	v := make([]float64, len(d))
	for i, x := range d {
		v[i] = x.V
	}
	return v
}

func stepBetween(a, b *[10]Dual) []float64 {
	s := make([]float64, len(a))
	for i := range a {
		s[i] = math.Abs(a[i].V - b[i].V)
	}
	return s
}

// otherRegion is the region on the other side of the seam of a region 1, 2 or 5 point.
func otherRegion(r Region, saturation bool) Region {
	if saturation {
		if r == RegionOne {
			return RegionTwo
		}
		return RegionOne
	}
	if r == RegionFive {
		return RegionTwo
	}
	return RegionFive
}

// ptSeams are the two seams of the p-t formulas: the saturation line (t <= 623.15 K) and 1073.15 K (p <= 50 MPa).
// The seam that does not apply to the point has an infinite distance and no gradient.
func ptSeams(nStep func(r, o Region, p, t float64) []float64) []Seam {
	far := func(n int) (float64, []float64) { return math.Inf(1), make([]float64, n) }
	return []Seam{{
		Input: "p",
		Distance: func(x []float64) (float64, []float64) {
			if x[1] > 623.15 {
				return far(2)
			}
			return x[0] - satPressure64(x[1]), []float64{1, -satSlope64(x[1])}
		},
		Step: func(x []float64) []float64 {
			r := regionOrZero(x[0], x[1])
			return nStep(r, otherRegion(r, true), satPressure64(x[1]), x[1])
		},
	}, {
		Input: "t",
		Distance: func(x []float64) (float64, []float64) {
			if x[1] <= 623.15 || x[0] > 50 {
				return far(2)
			}
			return x[1] - 1073.15, []float64{0, 1}
		},
		Step: func(x []float64) []float64 {
			r := regionOrZero(x[0], x[1])
			return nStep(r, otherRegion(r, false), x[0], 1073.15)
		},
	}}
}

// seamRegion is the region of the formula on the other side of the seam flagged in flip.
func seamRegion(x []float64, flip []bool) Region {
	r := regionOrZero(x[0], x[1])
	return otherRegion(r, flip[0])
}

func statePtFormula(pmax float64) Formula {
	eval := func(x []float64, r Region) ([]float64, [][]float64, error) {
		d := regionDuals(r, DualVar(x[0], 0, 2), DualVar(x[1], 1, 2))
		return valuesOf(&d), gradsOf(&d), nil
	}
	return Formula{
		Inputs: []Input{{"p", 0, pmax}, {"t", 273.15, 2273.15}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			s, err := StatePt(x[0], x[1])
			if err != nil {
				return nil, nil, err
			}
			r := regionOrZero(x[0], x[1])
			_, g, err := eval(x, r)
			if err != nil {
				return nil, nil, err
			}
			return stateVals(s), g, nil
		},
		Seams: ptSeams(func(r, o Region, p, t float64) []float64 {
			c := func(q Region) [10]Dual { return regionDuals(q, DualConst(p, 2), DualConst(t, 2)) }
			cr, co := c(r), c(o)
			return stepBetween(&cr, &co)
		}),
		Side: func(x []float64, flip []bool) ([]float64, [][]float64, error) {
			return eval(x, seamRegion(x, flip))
		},
	}
}

func stateOfRegion[T Numeric](f *Formula, plain func() error, value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	return stateOf(f, plain, value, stdDev, corr)
}

// StatePtU is StatePt with the uncertainty of p and t, in plain-call order. At a region seam an output with a jump is unavailable.
func StatePtU[T Numeric](p, t Measured[T]) (UncertainState[T], error) {
	return StatePtPropagate([]T{p.Value, t.Value}, []T{p.StdDev, t.StdDev}, nil)
}

// StatePtPropagate takes slices of values and standard deviations and an optional correlation matrix.
func StatePtPropagate[T Numeric](value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	pmax := 100.0
	if len(value) == 2 && toF64(value[1]) > 1073.15 {
		pmax = 50
	}
	return stateOfRegion(ptr(statePtFormula(pmax)), func() error { _, e := StatePt(value[0], value[1]); return e }, value, stdDev, corr)
}

func coefDuals(r Region, p, t Dual) []Dual {
	pi, tau, g := region1GibbsDual(p, t)
	if r == RegionTwo {
		pi, tau, g = region2GibbsDual(p, t)
	}
	gp, gpp, gtt, gpt := g[1], g[2], g[4], g[5]
	one := DualConst(1, len(p.D))
	alpha := one.Sub(tau.Mul(gpt).Div(gp)).Div(t)
	kappa := pi.Mul(gpp).Div(gp).Div(p).Scale(-1)
	v := t.Scale(gasConstant).Mul(pi.Mul(gp)).Div(p.Scale(1000))
	cp := tau.Mul(tau).Mul(gtt).Scale(-gasConstant)
	mu := v.Scale(1000).Mul(t.Mul(alpha).Shift(-1)).Div(cp)
	return []Dual{alpha, kappa, mu}
}

func coefOut(d []Dual) (vals []float64, jac [][]float64, err error) {
	g := make([][]float64, len(d))
	v := make([]float64, len(d))
	for i, x := range d {
		v[i], g[i] = x.V, x.D
	}
	return v, g, nil
}

func thermalCoefficientsPtFormula() Formula {
	eval := func(x []float64, r Region) ([]float64, [][]float64, error) {
		return coefOut(coefDuals(r, DualVar(x[0], 0, 2), DualVar(x[1], 1, 2)))
	}
	seams := ptSeams(func(r, o Region, p, t float64) []float64 {
		a, b := coefDuals(r, DualConst(p, 2), DualConst(t, 2)), coefDuals(o, DualConst(p, 2), DualConst(t, 2))
		s := make([]float64, len(a))
		for i := range a {
			s[i] = math.Abs(a[i].V - b[i].V)
		}
		return s
	})
	// The seam at 1073.15 K leads to region 5, which has no coefficients here (the plain call limits t to region 1 and 2).
	seams[1].Distance = func([]float64) (float64, []float64) { return math.Inf(1), make([]float64, 2) }
	return Formula{
		Inputs: []Input{{"p", 0, 100}, {"t", 273.15, 1073.15}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			c, err := ThermalCoefficientsPt(x[0], x[1])
			if err != nil {
				return nil, nil, err
			}
			r := regionOrZero(x[0], x[1])
			_, g, err := eval(x, r)
			if err != nil {
				return nil, nil, err
			}
			return c[:], g, nil
		},
		Seams: seams,
		Side: func(x []float64, flip []bool) ([]float64, [][]float64, error) {
			return eval(x, seamRegion(x, flip))
		},
	}
}

// ThermalCoefficientsPtU is ThermalCoefficientsPt with the uncertainty of p and t. The outputs are alpha, kappa and mu.
func ThermalCoefficientsPtU[T Numeric](p, t Measured[T]) ([3]Propagated[T], error) {
	return ThermalCoefficientsPtPropagate([]T{p.Value, t.Value}, []T{p.StdDev, t.StdDev}, nil)
}

// ThermalCoefficientsPtPropagate takes slices of values and standard deviations and an optional correlation matrix.
func ThermalCoefficientsPtPropagate[T Numeric](value, stdDev []T, corr [][]float64) ([3]Propagated[T], error) {
	out, err := propagateMulti(ptr(thermalCoefficientsPtFormula()), func() error {
		_, e := ThermalCoefficientsPt(value[0], value[1])
		return e
	}, value, stdDev, corr)
	var r [3]Propagated[T]
	copy(r[:], out)
	return r, err
}

func saturatedFormula(liquid bool) Formula {
	plain, r := SaturatedVapor[float64], RegionTwo
	if liquid {
		plain, r = SaturatedLiquid[float64], RegionOne
	}
	return Formula{
		Inputs: []Input{{"t", 273.15, 623.15}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			s, err := plain(x[0])
			if err != nil {
				return nil, nil, err
			}
			pv := Dual{V: satPressure64(x[0]), D: []float64{satSlope64(x[0])}}
			dv := regionDuals(r, pv, DualVar(x[0], 0, 1))
			return stateVals(s), gradsOf(&dv), nil
		},
	}
}

// SaturatedLiquidU is SaturatedLiquid with the uncertainty of t. The slope of p is the saturation slope.
func SaturatedLiquidU[T Numeric](t Measured[T]) (UncertainState[T], error) {
	return SaturatedLiquidPropagate([]T{t.Value}, []T{t.StdDev}, nil)
}

// SaturatedLiquidPropagate takes slices of values and standard deviations and an optional correlation matrix.
func SaturatedLiquidPropagate[T Numeric](value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	return stateOf(ptr(saturatedFormula(true)), func() error { _, e := SaturatedLiquid(value[0]); return e }, value, stdDev, corr)
}

// SaturatedVaporU is SaturatedVapor with the uncertainty of t. The slope of p is the saturation slope.
func SaturatedVaporU[T Numeric](t Measured[T]) (UncertainState[T], error) {
	return SaturatedVaporPropagate([]T{t.Value}, []T{t.StdDev}, nil)
}

// SaturatedVaporPropagate takes slices of values and standard deviations and an optional correlation matrix.
func SaturatedVaporPropagate[T Numeric](value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	return stateOf(ptr(saturatedFormula(false)), func() error { _, e := SaturatedVapor(value[0]); return e }, value, stdDev, corr)
}

// gapWarning is the near_limit warning of the inverse input x against the limits of its phase at p.
func gapWarning(p, x, u float64, name string) *Warning {
	var liquidEnd, vaporStart float64
	if p <= satPressure64(623.15) {
		if p < satPressure64(273.15) {
			return nil
		}
		t, err := SaturationTemperature(p)
		if err != nil {
			return nil
		}
		liquidEnd, vaporStart = t, t
	} else {
		t, err := B23Temperature(p)
		if err != nil {
			return nil
		}
		liquidEnd, vaporStart = 623.15, t
	}
	a, err := inverseProperty(p, liquidEnd, true, name)
	if err != nil {
		return nil
	}
	b, err := inverseProperty(p, vaporStart, false, name)
	if err != nil {
		return nil
	}
	return nearRange(name, x, u, a, b)
}

func inverseFormula(name string) Formula {
	plain, idx := StatePh[float64], 5
	if name == "s" {
		plain, idx = StatePs[float64], 6
	}
	return Formula{
		Inputs: []Input{{"p", 0, 100}, {name, -1e300, 1e300}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			s, err := plain(x[0], x[1])
			if err != nil {
				return nil, nil, err
			}
			r := regionOrZero(x[0], s.T)
			d := regionDuals(r, DualVar(x[0], 0, 2), DualVar(s.T, 1, 2))
			fx := d[idx].D
			tn := Dual{V: s.T, D: []float64{-fx[0] / fx[1], 1 / fx[1]}}
			dv := regionDuals(r, DualVar(x[0], 0, 2), tn)
			return stateVals(s), gradsOf(&dv), nil
		},
	}
}

func inverseOf[T Numeric](name string, value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	plain := func() error { _, e := StatePh(value[0], value[1]); return e }
	if name == "s" {
		plain = func() error { _, e := StatePs(value[0], value[1]); return e }
	}
	s, err := stateOf(ptr(inverseFormula(name)), plain, value, stdDev, corr)
	if err != nil {
		return s, err
	}
	if w := gapWarning(toF64(value[0]), toF64(value[1]), toF64(stdDev[1]), name); w != nil {
		f := s.Fields()
		for i := range f {
			if f[i].Err == nil && f[i].Output.Warning == nil {
				f[i].Output.Warning = w
			}
		}
		s = stateFrom(f)
	}
	return s, nil
}

// StatePhU is StatePh with the uncertainty of p and h. The slope of t is the implicit slope of h(p,t)=h.
func StatePhU[T Numeric](p, h Measured[T]) (UncertainState[T], error) {
	return StatePhPropagate([]T{p.Value, h.Value}, []T{p.StdDev, h.StdDev}, nil)
}

// StatePhPropagate takes slices of values and standard deviations and an optional correlation matrix.
func StatePhPropagate[T Numeric](value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	return inverseOf("h", value, stdDev, corr)
}

// StatePsU is StatePs with the uncertainty of p and s. The slope of t is the implicit slope of s(p,t)=s.
func StatePsU[T Numeric](p, s Measured[T]) (UncertainState[T], error) {
	return StatePsPropagate([]T{p.Value, s.Value}, []T{p.StdDev, s.StdDev}, nil)
}

// StatePsPropagate takes slices of values and standard deviations and an optional correlation matrix.
func StatePsPropagate[T Numeric](value, stdDev []T, corr [][]float64) (UncertainState[T], error) {
	return inverseOf("s", value, stdDev, corr)
}

// wetDuals are [v u h s] of the saturated liquid and vapor at p, with the derivative along the saturation line.
func wetDuals(p, t float64) (lo, hi [4]Dual) {
	pv := DualVar(p, 0, 2)
	tv := Dual{V: t, D: []float64{1 / satSlope64(t), 0}}
	pick := func(d [10]Dual) [4]Dual { return [4]Dual{d[3], d[4], d[5], d[6]} }
	return pick(regionDuals(RegionOne, pv, tv)), pick(regionDuals(RegionTwo, pv, tv))
}

func wetPBounds() (pmin, pmax float64) { return satPressure64(273.15), satPressure64(623.15) }

func qualityFormula(name string) Formula {
	pmin, pmax := wetPBounds()
	k := 2
	if name == "s" {
		k = 3
	}
	plain := QualityPh[float64]
	if name == "s" {
		plain = QualityPs[float64]
	}
	return Formula{
		Inputs: []Input{{"p", pmin, pmax}, {name, -1e300, 1e300}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			q, err := plain(x[0], x[1])
			if err != nil {
				return nil, nil, err
			}
			liquid, _, err := wetPhases(x[0])
			if err != nil {
				return nil, nil, err
			}
			lo, hi := wetDuals(x[0], liquid.T)
			a, b := lo[k], hi[k]
			d := DualVar(x[1], 1, 2).Sub(a).Div(b.Sub(a))
			return []float64{q}, [][]float64{d.D}, nil
		},
	}
}

func qualityOf[T Numeric](name string, value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	plain := func() error { _, e := QualityPh(value[0], value[1]); return e }
	if name == "s" {
		plain = func() error { _, e := QualityPs(value[0], value[1]); return e }
	}
	r, err := propagateOne(ptrTo(qualityFormula(name)), plain, value, stdDev, corr)
	if err != nil || r.Output.Warning != nil {
		return r, err
	}
	liquid, vapor, err := wetPhases(toF64(value[0]))
	if err == nil {
		ya, yb := liquid.H, vapor.H
		if name == "s" {
			ya, yb = liquid.S, vapor.S
		}
		r.Output.Warning = nearRange(name, toF64(value[1]), toF64(stdDev[1]), ya, yb)
	}
	return r, nil
}

// QualityPhU is QualityPh with the uncertainty of p and h.
func QualityPhU[T Numeric](p, h Measured[T]) (Uncertain[T], error) {
	r, err := QualityPhPropagate([]T{p.Value, h.Value}, []T{p.StdDev, h.StdDev}, nil)
	return uncertainOf(r, err)
}

// QualityPhPropagate takes slices of values and standard deviations and an optional correlation matrix.
func QualityPhPropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	return qualityOf("h", value, stdDev, corr)
}

// QualityPsU is QualityPs with the uncertainty of p and s.
func QualityPsU[T Numeric](p, s Measured[T]) (Uncertain[T], error) {
	r, err := QualityPsPropagate([]T{p.Value, s.Value}, []T{p.StdDev, s.StdDev}, nil)
	return uncertainOf(r, err)
}

// QualityPsPropagate takes slices of values and standard deviations and an optional correlation matrix.
func QualityPsPropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	return qualityOf("s", value, stdDev, corr)
}

func wetFormula() Formula {
	pmin, pmax := wetPBounds()
	return Formula{
		Inputs: []Input{{"p", pmin, pmax}, {"x", 0, 1}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			c, err := WetPropertiesPx(x[0], x[1])
			if err != nil {
				return nil, nil, err
			}
			liquid, _, err := wetPhases(x[0])
			if err != nil {
				return nil, nil, err
			}
			lo, hi := wetDuals(x[0], liquid.T)
			xv := DualVar(x[1], 1, 2)
			g := make([][]float64, 4)
			for i := range g {
				g[i] = lo[i].Add(xv.Mul(hi[i].Sub(lo[i]))).D
			}
			return c[:], g, nil
		},
	}
}

// WetPropertiesPxU is WetPropertiesPx with the uncertainty of p and x. The outputs are v, u, h and s.
func WetPropertiesPxU[T Numeric](p, x Measured[T]) ([4]Propagated[T], error) {
	return WetPropertiesPxPropagate([]T{p.Value, x.Value}, []T{p.StdDev, x.StdDev}, nil)
}

// WetPropertiesPxPropagate takes slices of values and standard deviations and an optional correlation matrix.
func WetPropertiesPxPropagate[T Numeric](value, stdDev []T, corr [][]float64) ([4]Propagated[T], error) {
	out, err := propagateMulti(ptr(wetFormula()), func() error {
		_, e := WetPropertiesPx(value[0], value[1])
		return e
	}, value, stdDev, corr)
	var r [4]Propagated[T]
	copy(r[:], out)
	return r, err
}

// ptr is the address of a copy of v: it passes a Formula by pointer.
func ptr[V any](v V) *V { return &v }
