package steam

import "math"

const gasConstant = 0.461526

// State holds IF97 properties from Gibbs or Helmholtz derivatives. Construction
// returns NoValueError if any rounded property is nonfinite, in field order.
type State[T Float] struct {
	P   T // Pressure, MPa.
	T   T // Temperature, K.
	Rho T // Density = 1/V, kg/m³.
	V   T // Specific volume, m³/kg.
	U   T // Specific internal energy, kJ/kg.
	H   T // Specific enthalpy = U + 1000 P V, kJ/kg.
	S   T // Specific entropy, kJ/(kg K).
	Cp  T // Isobaric heat capacity, kJ/(kg K).
	Cv  T // Isochoric heat capacity, kJ/(kg K).
	W   T // Speed of sound, m/s.
}

// gibbs holds g, g_pi, g_pipi, g_tau, g_tautau, g_pitau.
type gibbs [6]float64

func fromGibbs[T Float](p, t, pi, tau float64, d gibbs) (State[T], error) {
	g, gp, gpp, gt, gtt, gpt := d[0], d[1], d[2], d[3], d[4], d[5]
	rt := gasConstant * t
	v := rt * (pi * gp) / (p * 1000)
	tt := tau * tau
	a := gp - float64(tau*gpt)
	raw := [10]float64{p, t, 1 / v, v, rt * (float64(tau*gt) - float64(pi*gp)), rt * (tau * gt), gasConstant * (float64(tau*gt) - g), -(gasConstant * (tt * gtt)), gasConstant * (a*a/gpp - float64(tt*gtt)), math.Sqrt(1000 * rt * (gp * gp) / (a*a/(tt*gtt) - gpp))}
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
