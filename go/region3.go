package steam

import "math"

const region3N1 = 0.10658070028513e1

var region3Table = []term{
	{0, 0, -0.15732845290239e2},
	{0, 1, 0.20944396974307e2},
	{0, 2, -0.76867707878716e1},
	{0, 7, 0.26185947787954e1},
	{0, 10, -0.28080781148620e1},
	{0, 12, 0.12053369696517e1},
	{0, 23, -0.84566812812502e-2},
	{1, 2, -0.12654315477714e1},
	{1, 6, -0.11524407806681e1},
	{1, 15, 0.88521043984318},
	{1, 17, -0.64207765181607},
	{2, 0, 0.38493460186671},
	{2, 2, -0.85214708824206},
	{2, 6, 0.48972281541877e1},
	{2, 7, -0.30502617256965e1},
	{2, 22, 0.39420536879154e-1},
	{2, 26, 0.12558408424308},
	{3, 0, -0.27999329698710},
	{3, 2, 0.13899799569460e1},
	{3, 4, -0.20189915023570e1},
	{3, 16, -0.82147637173963e-2},
	{3, 26, -0.47596035734923},
	{4, 0, 0.43984074473500e-1},
	{4, 2, -0.44476435428739},
	{4, 4, 0.90572070719733},
	{4, 26, 0.70522450087967},
	{5, 1, 0.10770512626332},
	{5, 3, -0.32913623258954},
	{5, 26, -0.50871062041158},
	{6, 0, -0.22175400873096e-1},
	{6, 2, 0.94260751665092e-1},
	{6, 26, 0.16436278447961},
	{7, 2, -0.13503372241348e-1},
	{8, 26, -0.14834345352472e-1},
	{9, 2, 0.57922953628084e-3},
	{9, 26, 0.32308904703711e-2},
	{10, 0, 0.80964802996215e-4},
	{10, 1, -0.16557679795037e-3},
	{11, 26, -0.44923899061815e-4},
}

// Region3 returns the IF97 state at density rho in kg/m³ and t in K from the
// Helmholtz function phi=n1 ln(delta)+sum n delta^I tau^J, delta=rho/322 and
// tau=647.096/t; State documents output units, p is in MPa. Range: rho>0 and
// 623.15..863.15 K with bounds rounded to T; region boundaries are unchecked.
// InvalidInputError names rho then t for nonfinite or nonpositive input;
// OutOfRangeError names t outside the range; NoValueError denotes a nonfinite field.
func Region3[T Float](rho T, t T) (State[T], error) {
	d, err := check("rho", rho, 0, math.Inf(1), false, "rho > 0 kg/m^3")
	if err != nil {
		return State[T]{}, err
	}
	k, err := check("t", t, 623.15, 863.15, false, "623.15 K <= t <= 863.15 K")
	if err != nil {
		return State[T]{}, err
	}
	return region3Eval[T](d, k)
}

func region3Eval[T Float](rho, t float64) (State[T], error) {
	delta, tau := rho/322, 647.096/t
	d := series(region3Table, delta, tau)
	f := float64(region3N1*math.Log(delta)) + d.f
	fd := region3N1/delta + d.fx
	fdd := d.fxx - region3N1/float64(delta*delta)
	ft, ftt, fdt := d.fy, d.fyy, d.fxy
	rt := gasConstant * t
	tt := tau * tau
	dfd, tft := float64(delta*fd), float64(tau*ft)
	b := dfd - float64(float64(delta*tau)*fdt)
	c := float64(float64(2*delta)*fd) + float64(float64(delta*delta)*fdd)
	raw := [10]float64{
		float64(float64(rho*rt)*dfd) / 1000, t, rho, 1 / rho, rt * tft, rt * (tft + dfd),
		gasConstant * (tft - f), gasConstant * (float64(b*b)/c - float64(tt*ftt)),
		-(gasConstant * float64(tt*ftt)),
		math.Sqrt(float64(1000*rt) * (c - float64(b*b)/float64(tt*ftt))),
	}
	var out [10]T
	for i, x := range raw {
		y, err := value[T](x)
		if err != nil {
			return State[T]{}, err
		}
		out[i] = y
	}
	return State[T]{out[0], out[1], out[2], out[3], out[4], out[5], out[6], out[7], out[8], out[9]}, nil
}

// Region3Pt returns the supercritical Region 3 state at p in MPa and t in K.
// Density is bracketed from 322 kg/m³ by factors of 1.25 (at most 40 steps),
// then bisected in float64 (at most 200 steps); the lower end is evaluated and
// rounded to T, and p is the pressure of the equation. Range: 0<p<=100 MPa,
// 647.096..863.15 K, p>=B23(t). InvalidInputError names p then t for nonfinite
// or nonpositive input; OutOfRangeError names p above 100 or below B23, or t
// outside the range; NoValueError denotes a failed bracket, bisection or field.
func Region3Pt[T Float](p T, t T) (State[T], error) {
	pr, err := check("p", p, 0, 100, false, "0 < p <= 100 MPa")
	if err != nil {
		return State[T]{}, err
	}
	k, err := check("t", t, 647.096, 863.15, false, "647.096 K <= t <= 863.15 K")
	if err != nil {
		return State[T]{}, err
	}
	if pr < b23Pressure(k) {
		return State[T]{}, &OutOfRangeError{Name: "p", Reason: "p >= B23(t) in region 3"}
	}
	lo, hi, err := densityBracket(pr, k)
	if err != nil {
		return State[T]{}, err
	}
	return bisectDensity[T](lo, hi, k, func(x float64) bool { return x < pr }, "density bisection did not converge")
}

// densityBracket finds densities with pressure below and at least p.
func densityBracket(p, t float64) (float64, float64, error) {
	lo, hi := 322., 322.
	start, err := region3Eval[float64](lo, t)
	if err != nil {
		return 0, 0, err
	}
	upward := start.P < p
	for range 40 {
		if upward {
			hi *= 1.25
		} else {
			lo /= 1.25
		}
		probe := hi
		if !upward {
			probe = lo
		}
		s, err := region3Eval[float64](probe, t)
		if err != nil {
			return 0, 0, err
		}
		if upward && s.P >= p {
			return lo, hi, nil
		}
		if !upward && s.P < p {
			return lo, hi, nil
		}
		if upward {
			lo = hi
		} else {
			hi = lo
		}
	}
	return 0, 0, &NoValueError{Reason: "density root could not be bracketed"}
}

// bisectDensity halves [lo,hi] while below(p(mid)) picks the lower half and
// returns the state at lo once the interval holds adjacent floats.
func bisectDensity[T Float](lo, hi, t float64, below func(float64) bool, failure string) (State[T], error) {
	for range 200 {
		mid := lo + float64((hi-lo)*0.5)
		if mid <= lo || mid >= hi {
			return region3Eval[T](lo, t)
		}
		s, err := region3Eval[float64](mid, t)
		if err != nil {
			return State[T]{}, err
		}
		if below(s.P) {
			lo = mid
		} else {
			hi = mid
		}
	}
	return State[T]{}, &NoValueError{Reason: failure}
}

const errNoRoot = "no saturation density root found"

// SaturatedLiquidRegion3 returns the saturated liquid at t in K from the
// Region 3 density root of p(rho)=ps, ps the saturation pressure in float64.
// The root is the first sign change of p-ps scanning down from rho=765 in steps
// of 2 to 322 kg/m³, then bisected; the lower end is rounded to T.
// Range: 623.15..647.0 K. InvalidInputError names t for nonfinite or nonpositive
// input; OutOfRangeError names t outside the range; NoValueError denotes no root
// or a nonfinite field.
func SaturatedLiquidRegion3[T Float](t T) (State[T], error) {
	k, err := check("t", t, 623.15, 647.0, false, "623.15 K <= t <= 647.0 K")
	if err != nil {
		return State[T]{}, err
	}
	ps := satPressure64(k)
	for hi := 765.; hi-2 >= 322; hi -= 2 {
		s, err := region3Eval[float64](hi-2, k)
		if err != nil {
			return State[T]{}, err
		}
		if s.P-ps < 0 {
			return bisectDensity[T](hi-2, hi, k, func(x float64) bool { return x-ps < 0 }, errNoRoot)
		}
	}
	return State[T]{}, &NoValueError{Reason: errNoRoot}
}

// SaturatedVaporRegion3 returns the saturated vapor at t in K from the
// Region 3 density root of p(rho)=ps, ps the saturation pressure in float64.
// The root is the first sign change of p-ps scanning up from rho=40 in steps of
// 1 kg/m³, then bisected; the lower end is rounded to T. Range: 623.15..647.0 K.
// InvalidInputError names t for nonfinite or nonpositive input; OutOfRangeError
// names t outside the range; NoValueError denotes no root or a nonfinite field.
func SaturatedVaporRegion3[T Float](t T) (State[T], error) {
	k, err := check("t", t, 623.15, 647.0, false, "623.15 K <= t <= 647.0 K")
	if err != nil {
		return State[T]{}, err
	}
	ps := satPressure64(k)
	for lo := 40.; lo < 322; lo++ {
		s, err := region3Eval[float64](lo+1, k)
		if err != nil {
			return State[T]{}, err
		}
		if s.P-ps >= 0 {
			return bisectDensity[T](lo, lo+1, k, func(x float64) bool { return x-ps < 0 }, errNoRoot)
		}
	}
	return State[T]{}, &NoValueError{Reason: errNoRoot}
}
