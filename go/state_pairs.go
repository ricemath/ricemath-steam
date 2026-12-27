package steam

import "math"

// Native port of src/state_pairs.rs. Units: pressure MPa, temperature K, v m³/kg, rho kg/m³,
// h kJ/kg, s kJ/(kg K). A mixture has Cp, Cv and W as NaN.

const (
	pairsTMin    = 273.15
	pairsTSatMax = 623.15
	pairsPMax    = 100.0
	pairsPMin    = 1.0e-6
	pairsTol     = 1.0e-10
	pairsEdgeTol = 1.0e-12
	pairsSteps   = 100
)

func pairsOut(name, reason string) error { return &OutOfRangeError{Name: name, Reason: reason} }

func pairsFinite[T Float](name string, y T) (float64, error) {
	if !isFinite(y) {
		return 0, &InvalidInputError{Name: name, Reason: "must be finite"}
	}
	return float64(y), nil
}

type pairsFn = func(float64) (float64, error)

// pairsBrent is Brent's method on [a, b] with f(a) and f(b) of different sign (or zero).
func pairsBrent(f pairsFn, a, b, fa, fb float64) (float64, error) {
	if fa == 0 {
		return a, nil
	}
	if fb == 0 {
		return b, nil
	}
	c, fc := a, fa
	d := b - a
	e := d
	for range pairsSteps {
		if (fb > 0) == (fc > 0) {
			c, fc = a, fa
			d = b - a
			e = d
		}
		if math.Abs(fc) < math.Abs(fb) {
			a, b, c = b, c, b
			fa, fb, fc = fb, fc, fb
		}
		tol := 2*epsilon[float64]()*math.Abs(b) + 0.5*pairsTol*math.Abs(b)
		m := 0.5 * (c - b)
		if math.Abs(m) <= tol || fb == 0 {
			return b, nil
		}
		if math.Abs(e) < tol || math.Abs(fa) <= math.Abs(fb) {
			d, e = m, m
		} else {
			s := fb / fa
			var p, q float64
			if math.Float64bits(a) == math.Float64bits(c) {
				p, q = 2*m*s, 1-s
			} else {
				q = fa / fc
				r := fb / fc
				p = s * (2*m*q*(q-r) - (b-a)*(r-1))
				q = (q - 1) * (r - 1) * (s - 1)
			}
			if p > 0 {
				q = -q
			} else {
				p = -p
			}
			if 2*p < math.Min(3*m*q-math.Abs(tol*q), math.Abs(e*q)) {
				e = d
				d = p / q
			} else {
				d, e = m, m
			}
		}
		a, fa = b, fb
		switch {
		case math.Abs(d) > tol:
			b += d
		case m > 0:
			b += tol
		default:
			b -= tol
		}
		var err error
		if fb, err = f(b); err != nil {
			return 0, err
		}
	}
	return 0, pairsOut("solver", "no convergence in 100 steps")
}

type pairsRoots struct {
	v [3]float64
	n int
}

func (r *pairsRoots) push(x float64) {
	if r.n < 3 {
		r.v[r.n] = x
	}
	r.n++
}

// pairsExtremum handles a flat extremum of the residual that may cross zero between grid
// points. xs and fs hold the three grid points around the extremum.
func pairsExtremum(f pairsFn, xs, fs [3]float64, roots *pairsRoots) error {
	sign := 1.0
	if fs[1] < 0 {
		sign = -1.0
	}
	lo, hi := xs[0], xs[2]
	const g = 0.381_966_011_250_105
	for range 60 {
		a, b := lo+g*(hi-lo), hi-g*(hi-lo)
		fa, err := f(a)
		if err != nil {
			return err
		}
		fb, err := f(b)
		if err != nil {
			return err
		}
		if sign*fa < sign*fb {
			hi = b
		} else {
			lo = a
		}
	}
	xm := (lo + hi) / 2
	fm, err := f(xm)
	if err != nil {
		return err
	}
	if (fm < 0) == (fs[1] < 0) {
		return nil
	}
	for _, c := range [2][4]float64{{xs[0], fs[0], xm, fm}, {xm, fm, xs[2], fs[2]}} {
		r, err := pairsBrent(f, c[0], c[2], c[1], c[3])
		if err != nil {
			return err
		}
		roots.push(r)
	}
	return nil
}

// pairsScan finds up to two roots of f on the grid x(i), i = 0..n. Cells where f gives an
// error are skipped. n = 4 in the result means "four or more".
func pairsScan(x func(int) float64, n int, f pairsFn) (pairsRoots, error) {
	var roots pairsRoots
	var prevX, prevF, beforeX, beforeF float64
	hasPrev, hasBefore := false, false
	for i := 0; i <= n; i++ {
		xi := x(i)
		fi, err := f(xi)
		if err != nil {
			hasPrev, hasBefore = false, false
			continue
		}
		if hasBefore && hasPrev {
			same := (beforeF < 0) == (prevF < 0) && (prevF < 0) == (fi < 0)
			if same && math.Abs(prevF) < math.Abs(beforeF) && math.Abs(prevF) < math.Abs(fi) && math.Abs(prevF) < 1.0e-3 {
				if perr := pairsExtremum(f, [3]float64{beforeX, prevX, xi}, [3]float64{beforeF, prevF, fi}, &roots); perr != nil {
					return roots, perr
				}
			}
		}
		edge := (i == 0 || i == n) && math.Abs(fi) <= pairsEdgeTol
		if edge && (!hasPrev || (prevF < 0) == (fi < 0)) {
			roots.push(xi)
		} else if hasPrev && (prevF < 0) != (fi < 0) {
			r, err := pairsBrent(f, prevX, xi, prevF, fi)
			if err != nil {
				return roots, err
			}
			roots.push(r)
		}
		beforeX, beforeF, hasBefore = prevX, prevF, hasPrev
		prevX, prevF, hasPrev = xi, fi, true
	}
	if roots.n > 4 {
		roots.n = 4
	}
	return roots, nil
}

func pairsOneRoot(name string, r pairsRoots) (float64, error) {
	switch r.n {
	case 0:
		return 0, pairsOut(name, "no state with this value in the supported regions")
	case 1:
		return r.v[0], nil
	}
	return 0, pairsOut(name, "ambiguous: two or more states have this value")
}

func pairsPTop(t float64) float64 {
	if t > 1073.15 {
		return 50
	}
	return pairsPMax
}

func pairsGeometric(hi float64, n int) func(int) float64 {
	const lo = pairsPMin
	ratio := hi / lo
	return func(i int) float64 {
		if i >= n {
			return hi
		}
		return lo * math.Pow(ratio, float64(i)/float64(n))
	}
}

func pairsTGrid(i int) float64 {
	if i <= 1600 {
		return pairsTMin + 0.5*float64(i)
	}
	return 1073.15 + 5*float64(i-1600)
}

const pairsTGridN = 1600 + 240

func pairsRound[T Float](s State[float64]) (State[T], error) {
	var out State[T]
	for i, dst := range []*T{&out.P, &out.T, &out.Rho, &out.V, &out.U, &out.H, &out.S} {
		v, err := value[T]([]float64{s.P, s.T, s.Rho, s.V, s.U, s.H, s.S}[i])
		if err != nil {
			return State[T]{}, err
		}
		*dst = v
	}
	out.Cp, out.Cv, out.W = fromF64[T](s.Cp), fromF64[T](s.Cv), fromF64[T](s.W)
	return out, nil
}

func pairsMix(liquid, vapor State[float64], x float64) State[float64] {
	if x <= 0 {
		return liquid
	}
	if x >= 1 {
		return vapor
	}
	m := func(a, b float64) float64 { return a + x*(b-a) }
	v := m(liquid.V, vapor.V)
	nan := math.NaN()
	return State[float64]{P: liquid.P, T: liquid.T, Rho: 1 / v, V: v, U: m(liquid.U, vapor.U), H: m(liquid.H, vapor.H), S: m(liquid.S, vapor.S), Cp: nan, Cv: nan, W: nan}
}

func pairsQuality(y, lo, hi, floor float64) (float64, bool) {
	slack := func(e float64) float64 { return 1.0e-12 * math.Max(math.Abs(e), floor) }
	if y >= lo-slack(lo) && y <= hi+slack(hi) {
		return math.Min(1, math.Max(0, (y-lo)/(hi-lo))), true
	}
	return 0, false
}

func pairsCheckX[T Float](x T) (float64, error) {
	v, err := pairsFinite("x", x)
	if err != nil {
		return 0, err
	}
	if v < 0 || v > 1 {
		return 0, pairsOut("x", "0 <= x <= 1")
	}
	return v, nil
}

// StatePx returns the state at pressure p (MPa) and vapor quality x on the saturation line.
// Range: saturation pressure at 273.15 K to that at 623.15 K, 0 <= x <= 1. InvalidInputError for a
// nonfinite argument (p first); OutOfRangeError for p or x outside the range.
func StatePx[T Float](p, x T) (State[T], error) {
	pv, err := check("p", p, satPressure64(pairsTMin), satPressure64(pairsTSatMax), false, "saturation pressure at 273.15 K <= p <= saturation pressure at 623.15 K")
	if err != nil {
		return State[T]{}, err
	}
	xv, err := pairsCheckX(x)
	if err != nil {
		return State[T]{}, err
	}
	l, v, err := wetPhases(pv)
	if err != nil {
		return State[T]{}, err
	}
	return pairsRound[T](pairsMix(l, v, xv))
}

// StateTx returns the state at temperature t (K) and vapor quality x on the saturation line.
// Range: 273.15 <= t <= 623.15, 0 <= x <= 1. Errors as StatePx, t first.
func StateTx[T Float](t, x T) (State[T], error) {
	tv, err := check("t", t, pairsTMin, pairsTSatMax, false, "273.15 K <= t <= 623.15 K")
	if err != nil {
		return State[T]{}, err
	}
	xv, err := pairsCheckX(x)
	if err != nil {
		return State[T]{}, err
	}
	p := satPressure64(tv)
	l, err := region1Eval[float64](p, tv)
	if err != nil {
		return State[T]{}, err
	}
	v, err := region2Eval[float64](p, tv)
	if err != nil {
		return State[T]{}, err
	}
	return pairsRound[T](pairsMix(l, v, xv))
}

func pairsSatT(t float64) (l, v State[float64], ok bool, err error) {
	if t > pairsTSatMax {
		return l, v, false, nil
	}
	p := satPressure64(t)
	if l, err = region1Eval[float64](p, t); err != nil {
		return l, v, false, err
	}
	v, err = region2Eval[float64](p, t)
	return l, v, err == nil, err
}

func pairsPt(p, t float64) (State[float64], error) { return StatePt(p, t) }

// pairsSolve scans f on the grid, takes the one root and builds the rounded state from it.
func pairsSolve[T Float](name string, x func(int) float64, n int, f pairsFn, build func(float64) (State[float64], error)) (State[T], error) {
	found, err := pairsScan(x, n, f)
	if err != nil {
		return State[T]{}, err
	}
	r, err := pairsOneRoot(name, found)
	if err != nil {
		return State[T]{}, err
	}
	st, err := build(r)
	if err != nil {
		return State[T]{}, err
	}
	return pairsRound[T](st)
}

func pairsMixIn[T Float](y float64, l, g State[float64], yl, yg, floor float64) (State[T], bool, error) {
	x, in := pairsQuality(y, yl, yg, floor)
	if !in {
		return State[T]{}, false, nil
	}
	st, err := pairsRound[T](pairsMix(l, g, x))
	return st, true, err
}

// PressuresTsResult holds the pressures (MPa) of the single-phase states with one entropy at one
// temperature. Two is true when a second state exists (liquid below 277.2 K); then P2 is set.
type PressuresTsResult[T Float] struct {
	P1  T
	P2  T
	Two bool
}

// PressuresTs returns the pressures (MPa) of the single-phase states with entropy s (kJ/(kg K)) at
// temperature t (K). Errors as StateTs, except that two roots are the result.
func PressuresTs[T Float](t, s T) (PressuresTsResult[T], error) {
	tv, err := check("t", t, pairsTMin, 2273.15, false, "273.15 K <= t <= 2273.15 K")
	if err != nil {
		return PressuresTsResult[T]{}, err
	}
	sv, err := pairsFinite("s", s)
	if err != nil {
		return PressuresTsResult[T]{}, err
	}
	f := func(p float64) (float64, error) {
		st, perr := pairsPt(p, tv)
		return (st.S - sv) / math.Max(math.Abs(sv), 0.461526), perr
	}
	found, err := pairsScan(pairsGeometric(pairsPTop(tv), 600), 600, f)
	if err != nil {
		return PressuresTsResult[T]{}, err
	}
	ps := satPressure64(tv)
	var roots pairsRoots
	for _, r := range found.v[:min(found.n, 3)] {
		if tv > pairsTSatMax || math.Abs(r-ps) > 1.0e-8*ps {
			roots.push(r)
		}
	}
	n := roots.n
	if found.n > 3 {
		n = 3
	}
	switch n {
	case 0:
		return PressuresTsResult[T]{}, pairsOut("s", "no state with this entropy in the supported regions")
	case 1:
		return PressuresTsResult[T]{P1: fromF64[T](roots.v[0])}, nil
	case 2:
		return PressuresTsResult[T]{P1: fromF64[T](roots.v[0]), P2: fromF64[T](roots.v[1]), Two: true}, nil
	}
	return PressuresTsResult[T]{}, pairsOut("s", "ambiguous: three or more states have this entropy")
}

// StateTs returns the state at temperature t (K) and entropy s (kJ/(kg K)). Wet state when
// t <= 623.15 and s lies between the saturated entropies; else the pressure solves s(p, t) = s.
// Two roots give OutOfRangeError with the reason "ambiguous"; PressuresTs gives both pressures.
func StateTs[T Float](t, s T) (State[T], error) {
	tv, err := check("t", t, pairsTMin, 2273.15, false, "273.15 K <= t <= 2273.15 K")
	if err != nil {
		return State[T]{}, err
	}
	sv, err := pairsFinite("s", s)
	if err != nil {
		return State[T]{}, err
	}
	l, v, ok, err := pairsSatT(tv)
	if err != nil {
		return State[T]{}, err
	}
	if ok {
		if st, in, err := pairsMixIn[T](sv, l, v, l.S, v.S, 0.461526); in || err != nil {
			return st, err
		}
	}
	f := func(p float64) (float64, error) {
		st, err := pairsPt(p, tv)
		return (st.S - sv) / math.Max(math.Abs(sv), 0.461526), err
	}
	return pairsSolve[T]("s", pairsGeometric(pairsPTop(tv), 600), 600, f, func(p float64) (State[float64], error) { return StatePt(p, tv) })
}

// StateTv returns the state at temperature t (K) and specific volume v (m³/kg). Wet state when
// v lies between the saturated volumes at t; else the pressure solves v(p, t) = v. Region 3 is
// not covered. InvalidInputError for nonfinite or nonpositive input; OutOfRangeError otherwise.
func StateTv[T Float](t, v T) (State[T], error) {
	tv, err := check("t", t, pairsTMin, 2273.15, false, "273.15 K <= t <= 2273.15 K")
	if err != nil {
		return State[T]{}, err
	}
	vv, err := check("v", v, 0, math.MaxFloat64, false, "v > 0")
	if err != nil {
		return State[T]{}, err
	}
	l, g, ok, err := pairsSatT(tv)
	if err != nil {
		return State[T]{}, err
	}
	if ok {
		if st, in, err := pairsMixIn[T](vv, l, g, l.V, g.V, 0); in || err != nil {
			return st, err
		}
	}
	f := func(p float64) (float64, error) {
		st, err := pairsPt(p, tv)
		return st.V/vv - 1, err
	}
	return pairsSolve[T]("v", pairsGeometric(pairsPTop(tv), 600), 600, f, func(p float64) (State[float64], error) { return StatePt(p, tv) })
}

// StateTrho returns the state at temperature t (K) and density rho (kg/m³); StateTv with v = 1/rho.
func StateTrho[T Float](t, rho T) (State[T], error) {
	r, err := check("rho", rho, 0, math.MaxFloat64, false, "rho > 0")
	if err != nil {
		return State[T]{}, err
	}
	return StateTv(t, fromF64[T](1/r))
}

// StatePv returns the state at pressure p (MPa) and specific volume v (m³/kg). Near 4 °C a liquid
// volume can have two temperatures: that is OutOfRangeError ("ambiguous"). Region 3 is not covered.
func StatePv[T Float](p, v T) (State[T], error) {
	pv, err := check("p", p, 0, pairsPMax, false, "p <= 100 MPa")
	if err != nil {
		return State[T]{}, err
	}
	vv, err := check("v", v, 0, math.MaxFloat64, false, "v > 0")
	if err != nil {
		return State[T]{}, err
	}
	if pv >= satPressure64(pairsTMin) && pv <= satPressure64(pairsTSatMax) {
		l, g, err := wetPhases(pv)
		if err != nil {
			return State[T]{}, err
		}
		if st, in, err := pairsMixIn[T](vv, l, g, l.V, g.V, 0); in || err != nil {
			return st, err
		}
	}
	f := func(t float64) (float64, error) {
		st, err := pairsPt(pv, t)
		return st.V/vv - 1, err
	}
	return pairsSolve[T]("v", pairsTGrid, pairsTGridN, f, func(t float64) (State[float64], error) { return StatePt(pv, t) })
}

// StateHs returns the state at enthalpy h (kJ/kg) and entropy s (kJ/(kg K)). The pressure is the
// root of h(p, s) = h along the isentrope; the two-phase part is the mixture that gives s.
// Region 3 is not covered. OutOfRangeError when no state in the supported regions has the pair.
func StateHs[T Float](h, s T) (State[T], error) {
	hv, err := pairsFinite("h", h)
	if err != nil {
		return State[T]{}, err
	}
	sv, err := pairsFinite("s", s)
	if err != nil {
		return State[T]{}, err
	}
	isentrope := func(p float64) (State[float64], error) {
		if p >= satPressure64(pairsTMin) && p <= satPressure64(pairsTSatMax) {
			l, g, err := wetPhases(p)
			if err != nil {
				return State[float64]{}, err
			}
			if x, in := pairsQuality(sv, l.S, g.S, 0.461526); in {
				return pairsMix(l, g, x), nil
			}
		}
		return StatePs(p, sv)
	}
	f := func(p float64) (float64, error) {
		st, err := isentrope(p)
		return (st.H - hv) / math.Max(math.Abs(hv), 126), err
	}
	return pairsSolve[T]("h", pairsGeometric(pairsPMax, 48), 48, f, isentrope)
}
