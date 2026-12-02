package steam

import "math"

// Region 5 terms from the 2007 IF97 Gibbs equation in src/region5.rs.
var region5Ideal = []term{
	{0, 0, -0.13179983674201e2}, {0, 1, 0.68540841634434e1},
	{0, -3, -0.24805148933466e-1}, {0, -2, 0.36901534980333},
	{0, -1, -0.31161318213925e1}, {0, 2, -0.32961626538917},
}

var region5Residual = []term{
	{1, 1, 0.15736404855259e-2}, {1, 2, 0.90153761673944e-3},
	{1, 3, -0.50270077677648e-2}, {2, 3, 0.22440037409485e-5},
	{2, 9, -0.41163275453471e-5}, {3, 7, 0.37919454822955e-7},
}

const region5TemperatureRange = "1073.15 K <= t <= 2273.15 K"

// Region5 evaluates g=ln(p)+sum(n*tau^J)+sum(n*p^I*tau^J), tau=1000/t.
// Inputs p (MPa) then t (K) require positive finite values (InvalidInputError),
// p<=50 and 1073.15<=t<=2273.15 (OutOfRangeError; bounds rounded to T).
// State documents output units; nonfinite outputs give NoValueError. Calculations use float64.
func Region5[T Float](p T, t T) (State[T], error) {
	pressure, temp, err := region5Inputs(p, t)
	if err != nil {
		return State[T]{}, err
	}
	return region5Eval[T](pressure, temp)
}

func region5Inputs[T Float](p, t T) (float64, float64, error) {
	pressure, err := check("p", p, 0, 50, false, "p <= 50 MPa")
	if err != nil {
		return 0, 0, err
	}
	temp, err := check("t", t, 1073.15, 2273.15, false, region5TemperatureRange)
	return pressure, temp, err
}

func region5Eval[T Float](p, t float64) (State[T], error) {
	pi, tau, g := region5Gibbs(p, t)
	return fromGibbs[T](p, t, pi, tau, g)
}

func region5Gibbs(p, t float64) (float64, float64, gibbs) {
	pi, tau := p/1.0, 1000.0/t
	d := series(region5Residual, pi, tau)
	i0, i1, i2 := sums(region5Ideal, tau)
	return pi, tau, gibbs{
		float64(math.Log(pi)+i0) + d.f,
		1/pi + d.fx,
		d.fxx - 1/(pi*pi),
		i1 + d.fy,
		i2 + d.fyy,
		d.fxy,
	}
}

// Region5ThermalCoefficients returns expansion alpha=(1-tau*g_pitau/g_pi)/t
// (1/K), compressibility kappa=-pi*g_pipi/(p*g_pi) (1/MPa), and
// Joule-Thomson mu=1000*v*(t*alpha-1)/cp (K/MPa), in that order.
// Inputs p (MPa), t (K) follow Region5's bounds, rounding, check order and errors.
func Region5ThermalCoefficients[T Float](p T, t T) ([3]T, error) {
	pressure, temp, err := region5Inputs(p, t)
	if err != nil {
		return [3]T{}, err
	}
	pi, tau, g := region5Gibbs(pressure, temp)
	alpha := (1.0 - tau*g[5]/g[1]) / temp
	kappa := -(pi * g[2] / g[1]) / pressure
	v := (gasConstant * temp) * (pi * g[1]) / (pressure * 1000.0)
	cp := -(gasConstant * ((tau * tau) * g[4]))
	mu := 1000.0 * v * (float64(temp*alpha) - 1.0) / cp
	var out [3]T
	for i, x := range [3]float64{alpha, kappa, mu} {
		out[i], err = value[T](x)
		if err != nil {
			return [3]T{}, err
		}
	}
	return out, nil
}

// Region5Ph inverts enthalpy h (kJ/kg) at p (MPa) by bisecting h(p,t)=h.
// It returns the lower adjacent temperature; State documents output units.
// Checks p then h: InvalidInputError for invalid p or nonfinite h; OutOfRangeError
// for p>50 or h outside unrounded endpoint values at 1073.15 and 2273.15 K.
// NoValueError denotes nonfinite results or nonconvergence; only final results round to T.
func Region5Ph[T Float](p T, h T) (State[T], error) {
	return region5Inverse(p, h, "h")
}

// Region5Ps inverts entropy s (kJ/(kg K)) at p (MPa) by bisecting s(p,t)=s.
// It returns the lower adjacent temperature; State documents output units.
// Checks p then s: InvalidInputError for invalid p or nonfinite s; OutOfRangeError
// for p>50 or s outside unrounded endpoint values at 1073.15 and 2273.15 K.
// NoValueError denotes nonfinite results or nonconvergence; only final results round to T.
func Region5Ps[T Float](p T, s T) (State[T], error) {
	return region5Inverse(p, s, "s")
}

func region5Property(p, t float64, name string) (float64, error) {
	s, err := region5Eval[float64](p, t)
	if name == "h" {
		return s.H, err
	}
	return s.S, err
}

func region5Inverse[T Float](p, x T, name string) (State[T], error) {
	pressure, err := check("p", p, 0, 50, false, "p <= 50 MPa")
	if err != nil {
		return State[T]{}, err
	}
	if !isFinite(x) {
		return State[T]{}, &InvalidInputError{Name: name, Reason: "must be finite"}
	}
	lo, hi := 1073.15, 2273.15
	low, err := region5Property(pressure, lo, name)
	if err != nil {
		return State[T]{}, err
	}
	high, err := region5Property(pressure, hi, name)
	if err != nil {
		return State[T]{}, err
	}
	target := float64(x)
	if target < low || target > high {
		return State[T]{}, &OutOfRangeError{Name: name, Reason: region5TemperatureRange}
	}
	if target <= low {
		return region5Eval[T](pressure, lo)
	}
	if target >= high {
		return region5Eval[T](pressure, hi)
	}
	for range 200 {
		mid := lo + float64((hi-lo)*0.5)
		if mid <= lo || mid >= hi {
			return region5Eval[T](pressure, lo)
		}
		y, err := region5Property(pressure, mid, name)
		if err != nil {
			return State[T]{}, err
		}
		if y <= target {
			lo = mid
		} else {
			hi = mid
		}
	}
	return State[T]{}, &NoValueError{Reason: "temperature root did not converge"}
}
