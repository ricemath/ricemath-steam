package steam

import "math"

// This file holds the U and Propagate forms of ThermalConductivity and ThermalConductivityRhoT.
// The four density rows of the reference susceptibility are seams (C1 to C4); the region seams of
// ThermalConductivity are the seams of the state selector (S3, S4).

var criticalRange = [4]float64{0.310559006, 0.776397516, 1.242236025, 1.863354037}

const criticalRelease = 0.46151805

// densityName marks the warning of a density row until the input that causes it is known.
const densityName = "\x00density"

func atanDual(a Dual) Dual { return a.lin(a, math.Atan(a.V), 1/(1+a.V*a.V), 0) }

func clampDual(v Dual) Dual {
	if math.IsNaN(v.V) || v.V < 0 || v.V > 1e13 {
		return DualConst(1e13, len(v.D))
	}
	return v
}

// zetaRefDual is 1/zeta_ref(d); row >= 0 forces a density row, at (not NaN) evaluates it at a fixed density.
func zetaRefDual(d Dual, row int, at float64) Dual {
	j := row
	if j < 0 {
		j = 0
		for _, b := range criticalRange {
			if d.V > b {
				j++
			}
		}
	}
	x := d
	if !math.IsNaN(at) {
		x = DualConst(at, len(d.D))
	}
	return DualConst(1, len(d.D)).Div(hornerDual(criticalA[min(j, 4)][:], x))
}

// viscosityDual is the viscosity of a state in micro Pa s.
func viscosityDual(st *[10]Dual) Dual {
	return transportDual(st[2], st[1], viscosityH0, viscosityRows(), 1e-4).Scale(1e6)
}

// lambda2Dual is the critical enhancement; mu is in micro Pa s.
func lambda2Dual(st *[10]Dual, mu Dual, row int, at float64) Dual {
	n := len(mu.D)
	t, rho, cp, cv, w := st[1], st[2], st[7], st[8], st[9]
	zero := DualConst(0, n)
	if rho.V <= 0 {
		return zero
	}
	d, tb := rho.Scale(1/322.0), t.Scale(1/647.096)
	zeta, cpc := clampDual(cp.Scale(1e6).Div(cv.Mul(w).Mul(w))), clampDual(cp)
	inner := d.Mul(zeta.Scale(22.064 / 322).Sub(zetaRefDual(d, row, at).Scale(1.5).Div(tb)))
	if inner.V <= 0 {
		return zero
	}
	y := inner.Scale(1 / 0.06).Pow(0.630 / 1.239).Scale(0.13 / 0.40)
	if y.V < 1.2e-7 {
		return zero
	}
	kappa, one := cp.Div(cv), DualConst(1, n)
	ker := one.Sub(one.Div(kappa)).Mul(atanDual(y)).Add(y.Div(kappa))
	cut := one.Sub(one.Div(one.Div(y).Add(y.Mul(y).Div(d.Mul(d).Scale(3)))).Scale(-1).Exp())
	z := one.Scale(2 / math.Pi).Div(y).Mul(ker.Sub(cut))
	return d.Mul(cpc.Scale(1 / criticalRelease)).Mul(tb).Div(mu).Mul(z).Scale(1e-3 * 177.8514)
}

func backgroundDual(st *[10]Dual) Dual {
	return transportDual(st[2], st[1], conductivityL0, conductivityRows(), 1e-3)
}

func totalDual(st *[10]Dual, row int, at float64) Dual {
	return backgroundDual(st).Add(lambda2Dual(st, viscosityDual(st), row, at))
}

// conductivityOf is the conductivity of a state of region r: region 5 has no enhancement.
func conductivityOf(r Region, st *[10]Dual) Dual {
	if r == RegionFive {
		return backgroundDual(st)
	}
	return totalDual(st, -1, math.NaN())
}

func farSeam(n int) (distance float64, gradient []float64) { return math.Inf(1), make([]float64, n) }

// densitySeams are the four density rows; state gives the state fields of the nominal point.
func densitySeams(state func(x []float64) [10]Dual, input string) []Seam {
	seams := make([]Seam, len(criticalRange))
	for k, b := range criticalRange {
		seams[k] = Seam{
			Input: input,
			Distance: func(x []float64) (float64, []float64) {
				r := state(x)[2]
				g := make([]float64, len(r.D))
				for i, v := range r.D {
					g[i] = v / 322
				}
				return r.V/322 - b, g
			},
			Step: func(x []float64) []float64 {
				st := state(x)
				return []float64{math.Abs(totalDual(&st, k, b).V - totalDual(&st, k+1, b).V)}
			},
		}
	}
	return seams
}

// densitySide is the conductivity with the density rows flagged in flip (offset off) exchanged.
func densitySide(state func(x []float64) [10]Dual, x []float64, flip []bool, off int) (values []float64, grads [][]float64, err error) {
	st := state(x)
	d := st[2].V / 322
	nominal := 0
	for _, b := range criticalRange {
		if d > b {
			nominal++
		}
	}
	row := nominal
	for k := range criticalRange {
		if off+k < len(flip) && flip[off+k] {
			switch {
			case k >= nominal:
				row = max(row, k+1)
			case row == nominal:
				row = k
			default:
				row = min(row, k)
			}
		}
	}
	g := totalDual(&st, row, math.NaN())
	return []float64{g.V}, [][]float64{g.D}, nil
}

func conductivityRhoTState(x []float64) [10]Dual {
	return region3Duals(DualVar(x[0], 0, 2), DualVar(x[1], 1, 2))
}

func conductivityRhoTFormula() Formula {
	return Formula{
		Inputs: []Input{{"rho", 0, math.Inf(1)}, {"t", 623.15, 863.15}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			v, err := ThermalConductivityRhoT(x[0], x[1])
			if err != nil {
				return nil, nil, err
			}
			st := conductivityRhoTState(x)
			g := totalDual(&st, -1, math.NaN())
			return []float64{v}, [][]float64{g.D}, nil
		},
		Seams: densitySeams(conductivityRhoTState, "rho"),
		Side: func(x []float64, flip []bool) ([]float64, [][]float64, error) {
			return densitySide(conductivityRhoTState, x, flip, 0)
		},
	}
}

// ThermalConductivityRhoTU is ThermalConductivityRhoT with the uncertainty of rho and t.
// A density row of the reference susceptibility is a corner (warning) or a jump (unavailable).
func ThermalConductivityRhoTU[T Numeric](rho, t Measured[T]) (Uncertain[T], error) {
	return uncertainOf(ThermalConductivityRhoTPropagate([]T{rho.Value, t.Value}, []T{rho.StdDev, t.StdDev}, nil))
}

// ThermalConductivityRhoTPropagate takes slices of values and standard deviations and an optional correlation matrix.
func ThermalConductivityRhoTPropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	r, err := propagateOne(ptrTo(conductivityRhoTFormula()), func() error {
		_, e := ThermalConductivityRhoT(value[0], value[1])
		return e
	}, value, stdDev, corr)
	if err == nil && r.Output.Warning != nil && r.Output.Warning.Input == densityName {
		r.Output.Warning.Input = "rho"
	}
	return r, err
}

// conductivityRegionDuals is the state of region r at dual p and t; region 3 uses the implicit density.
func conductivityRegionDuals(r Region, p, t Dual) [10]Dual {
	if r != RegionThree {
		return regionDuals(r, p, t)
	}
	s, err := Region3Pt(p.V, t.V)
	if err != nil {
		nan := DualConst(math.NaN(), len(t.D))
		return [10]Dual{nan, nan, nan, nan, nan, nan, nan, nan, nan, nan}
	}
	pd := region3Duals(DualVar(s.Rho, 0, 2), DualVar(t.V, 1, 2))[0]
	rho := Dual{V: s.Rho, D: []float64{1 / pd.D[0], -pd.D[1] / pd.D[0]}}
	st := region3Duals(rho, DualVar(t.V, 1, 2))
	st[0] = p
	return st
}

func conductivityPtState(x []float64) [10]Dual {
	r := regionOrZero(x[0], x[1])
	return conductivityRegionDuals(r, DualVar(x[0], 0, 2), DualVar(x[1], 1, 2))
}

// conductivityPtFormula has the region seams (when regionSeams) and the density rows (when density).
func conductivityPtFormula(pmax float64, regionSeams, density bool) Formula {
	cond := func(r Region, p, t float64) float64 {
		st := conductivityRegionDuals(r, DualConst(p, 2), DualConst(t, 2))
		return conductivityOf(r, &st).V
	}
	seams := ptSeams(func(r, o Region, p, t float64) []float64 {
		return []float64{math.Abs(cond(r, p, t) - cond(o, p, t))}
	})
	dens := densitySeams(conductivityPtState, densityName)
	if !regionSeams {
		for i := range seams {
			seams[i].Distance = func([]float64) (float64, []float64) { return farSeam(2) }
		}
	}
	if !density {
		for i := range dens {
			dens[i].Distance = func([]float64) (float64, []float64) { return farSeam(2) }
		}
	}
	return Formula{
		Inputs: []Input{{"p", 0, pmax}, {"t", 273.15, 1173.15}},
		Eval: func(x []float64) ([]float64, [][]float64, error) {
			v, err := ThermalConductivity(x[0], x[1])
			if err != nil {
				return nil, nil, err
			}
			r := regionOrZero(x[0], x[1])
			st := conductivityPtState(x)
			return []float64{v}, [][]float64{conductivityOf(r, &st).D}, nil
		},
		Seams: append(seams, dens...),
		Side: func(x []float64, flip []bool) ([]float64, [][]float64, error) {
			if flip[0] || flip[1] {
				o := seamRegion(x, flip)
				st := conductivityRegionDuals(o, DualVar(x[0], 0, 2), DualVar(x[1], 1, 2))
				g := conductivityOf(o, &st)
				return []float64{g.V}, [][]float64{g.D}, nil
			}
			return densitySide(conductivityPtState, x, flip, 2)
		},
	}
}

// ThermalConductivityU is ThermalConductivity with the uncertainty of p and t.
// A region seam or a density row is a corner (warning) or a jump (unavailable).
func ThermalConductivityU[T Numeric](p, t Measured[T]) (Uncertain[T], error) {
	return uncertainOf(ThermalConductivityPropagate([]T{p.Value, t.Value}, []T{p.StdDev, t.StdDev}, nil))
}

// ThermalConductivityPropagate takes slices of values and standard deviations and an optional correlation matrix.
func ThermalConductivityPropagate[T Numeric](value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	in, err := measuredOf(value, stdDev, 2)
	if err != nil {
		return Propagated[T]{}, err
	}
	x, u := []float64{toF64(value[0]), toF64(value[1])}, []float64{toF64(stdDev[0]), toF64(stdDev[1])}
	if inputErr := CheckInputs(u, []string{"p", "t"}, corr); inputErr != nil {
		return Propagated[T]{}, inputErr
	}
	if _, plainErr := ThermalConductivity(value[0], value[1]); plainErr != nil {
		return Propagated[T]{}, plainErr
	}
	region := regionOrZero(x[0], x[1])
	pmax := 100.0
	if x[1] > 1073.15 {
		pmax = 50
	}
	regionSeams, density := region != RegionThree, region != RegionFive
	if regionSeams {
		for _, s := range conductivityPtFormula(pmax, true, false).Seams[:2] {
			if d, g := s.Distance(x); StdDevOf(g, u, corr) > 0 && math.Abs(d) <= 2*StdDevOf(g, u, corr) {
				density = false
			}
		}
	}
	r, err := Propagate1(conductivityPtFormula(pmax, regionSeams, density), in, corr)
	if err != nil {
		return r, err
	}
	// The warning order of the Rust core: p range, t range, then (region 3) the B23 limit, then a seam.
	w := nearRange("p", x[0], u[0], 0, pmax)
	if w == nil {
		w = nearRange("t", x[1], u[1], float64(fromF64[T](273.15)), float64(fromF64[T](1173.15)))
	}
	if w == nil && region == RegionThree {
		if b, e := B23Pressure(x[1]); e == nil {
			w = nearRange("p", x[0], u[0], b, 100)
		}
	}
	if w != nil {
		r.Output.Warning = w
	}
	if r.Output.Warning != nil && r.Output.Warning.Input == densityName {
		rho := conductivityPtState(x)[2]
		name := "p"
		if math.Abs(rho.D[0]*u[0]) < math.Abs(rho.D[1]*u[1]) {
			name = "t"
		}
		r.Output.Warning = &Warning{Kind: NearLimit, Input: name}
	}
	return r, nil
}
