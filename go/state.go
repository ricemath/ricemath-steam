package steam

import "math"

const gasConstant = 0.461526

// State holds IF97 properties; construction returns NoValueError for nonfinite fields, in field order.
type State[T Float] struct {
	P   T // Pressure, MPa.
	T   T // Temperature, K.
	Rho T // Density = 1/V, kg/m³.
	V   T // Specific volume = R*T*(pi*g_pi)/(1000*P), m³/kg.
	U   T // Internal energy = R*T*(tau*g_tau-pi*g_pi), kJ/kg.
	H   T // Specific enthalpy = U + 1000 P V, kJ/kg.
	S   T // Entropy = R*(tau*g_tau-g), kJ/(kg K).
	Cp  T // Isobaric heat capacity = -R*tau²*g_tautau, kJ/(kg K).
	Cv  T // Isochoric heat capacity = R*(a²/g_pipi-tau²*g_tautau), kJ/(kg K); a=g_pi-tau*g_pitau.
	W   T // Speed of sound = sqrt(1000*R*T*g_pi²/(a²/(tau²*g_tautau)-g_pipi)), m/s.
}

type gibbs [6]float64 // g, g_pi, g_pipi, g_tau, g_tautau, g_pitau.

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
