package steam

import "math"

// Saturation equation coefficients n1 to n10 of IAPWS-IF97.
var region4N = [10]float64{0.11670521452767e4, -0.72421316703206e6, -0.17073846940092e2, 0.12020824702470e5, -0.32325550322333e7, 0.14915108613530e2, -0.48232657361591e4, 0.40511340542057e6, -0.23855557567849, 0.65017534844798e3}

// hq evaluates (a*x+b)*x+c with every product rounded before the sum.
func hq(x, a, b, c float64) float64 {
	return float64(float64(float64(a*x)+b)*x) + c
}

// satPressure64 is the unchecked saturation pressure in MPa at t in K.
func satPressure64(t float64) float64 {
	n := region4N
	th := t + n[8]/(t-n[9])
	a, b, c := hq(th, 1, n[0], n[1]), hq(th, n[2], n[3], n[4]), hq(th, n[5], n[6], n[7])
	x := float64(2*c) / (-b + math.Sqrt(float64(b*b)-float64(float64(4*a)*c)))
	x2 := x * x
	return x2 * x2
}

// SaturationPressure returns the saturation pressure in MPa at t in K.
// Formula: A*beta^2+B*beta+C=0 with theta=t+n9/(t-n10), beta^4=p, solved
// as x=2C/(-B+sqrt(B^2-4AC)). Range: 273.15..647.096 K, bounds rounded to T.
// InvalidInputError names t when it is nonfinite or not above 0; OutOfRangeError
// names t outside the range; NoValueError denotes a nonfinite rounded result.
func SaturationPressure[T Float](t T) (T, error) {
	x, err := check("t", t, 273.15, 647.096, false, "273.15 K <= t <= 647.096 K")
	if err != nil {
		return 0, err
	}
	return value[T](satPressure64(x))
}

// SaturationPressureSlope returns dp/dT in MPa/K at t in K, the derivative of
// the saturation equation: 4*beta^3*beta' with beta=p^(1/4) and
// beta'=-(A'beta^2+B'beta+C')/(2A beta+B). Range: 273.15..647.096 K.
// InvalidInputError names t when it is nonfinite or not above 0; OutOfRangeError
// names t outside the range; NoValueError denotes a nonfinite rounded result.
func SaturationPressureSlope[T Float](t T) (T, error) {
	x, err := check("t", t, 273.15, 647.096, false, "273.15 K <= t <= 647.096 K")
	if err != nil {
		return 0, err
	}
	return value[T](satSlope64(x))
}

func satSlope64(t float64) float64 {
	n := region4N
	th := t + n[8]/(t-n[9])
	thp := 1 - n[8]/float64((t-n[9])*(t-n[9]))
	a, b := hq(th, 1, n[0], n[1]), hq(th, n[2], n[3], n[4])
	ap := float64(float64(2*th)+n[0]) * thp
	bp := float64(float64(float64(2*n[2])*th)+n[3]) * thp
	cp := float64(float64(float64(2*n[5])*th)+n[6]) * thp
	beta := math.Sqrt(math.Sqrt(satPressure64(t)))
	num := float64(float64(float64(ap*beta)*beta)+float64(bp*beta)) + cp
	betap := -num / (float64(float64(2*a)*beta) + b)
	return float64(float64(float64(4*beta)*beta)*beta) * betap
}

// SaturationTemperatureSlope returns dT/dp in K/MPa at p in MPa as
// 1/(dp/dT) at the saturation temperature of p, computed in float64.
// Range: 0.000611213..22.064 MPa, bounds rounded to T.
// InvalidInputError names p when it is nonfinite or not above 0; OutOfRangeError
// names p outside the range (or the float64 recheck); NoValueError denotes a
// nonfinite result.
func SaturationTemperatureSlope[T Float](p T) (T, error) {
	x, err := check("p", p, 0.000611213, 22.064, false, "0.000611213 MPa <= p <= 22.064 MPa")
	if err != nil {
		return 0, err
	}
	t, err := SaturationTemperature(x)
	if err != nil {
		return 0, err
	}
	slope, err := SaturationPressureSlope(t)
	if err != nil {
		return 0, err
	}
	return value[T](1 / slope)
}

// VaporizationEnthalpy returns h_vapor-h_liquid in kJ/kg at t in K, where both
// enthalpies are Region 2 and Region 1 states at the saturation pressure,
// rounded to T. Range: 273.15..623.15 K, bounds rounded to T.
// InvalidInputError names t when it is nonfinite or not above 0; OutOfRangeError
// names t outside the range; NoValueError denotes a nonfinite field or result.
func VaporizationEnthalpy[T Float](t T) (T, error) {
	x, err := check("t", t, 273.15, 623.15, false, "273.15 K <= t <= 623.15 K")
	if err != nil {
		return 0, err
	}
	p := satPressure64(x)
	vapor, err := region2Eval[T](p, x)
	if err != nil {
		return 0, err
	}
	liquid, err := region1Eval[T](p, x)
	if err != nil {
		return 0, err
	}
	return value[T](float64(vapor.H) - float64(liquid.H))
}

// SaturationTemperature returns the saturation temperature in K at p in MPa,
// T=2c/(b+sqrt(b^2-4c)) with b=n10+D, c=n9+n10*D and D from the inverse
// quadratic in beta=p^(1/4). Range: 0.000611213..22.064 MPa, bounds rounded to T.
// InvalidInputError names p when it is nonfinite or not above 0; OutOfRangeError
// names p outside the range; NoValueError denotes a nonfinite rounded result.
func SaturationTemperature[T Float](p T) (T, error) {
	x, err := check("p", p, 0.000611213, 22.064, false, "0.000611213 MPa <= p <= 22.064 MPa")
	if err != nil {
		return 0, err
	}
	n := region4N
	beta := math.Sqrt(math.Sqrt(x))
	e, f, g := hq(beta, 1, n[2], n[5]), hq(beta, n[0], n[3], n[6]), hq(beta, n[1], n[4], n[7])
	d := float64(2*g) / (-f - math.Sqrt(float64(f*f)-float64(float64(4*e)*g)))
	big, small := n[9]+d, n[8]+float64(n[9]*d)
	return value[T](float64(2*small) / (big + math.Sqrt(float64(big*big)-float64(4*small))))
}
