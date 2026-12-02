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

// satCheck applies the checks of t (273.15..647.096 K) or p (0.000611213..22.064 MPa).
func satCheck[T Float](name string, x T) (float64, error) {
	if name == "t" {
		return check("t", x, 273.15, 647.096, false, "273.15 K <= t <= 647.096 K")
	}
	return check("p", x, 0.000611213, 22.064, false, "0.000611213 MPa <= p <= 22.064 MPa")
}

// satEval checks the input and applies f in float64, rounding to T.
func satEval[T Float](name string, x T, f func(float64) float64) (T, error) {
	v, err := satCheck(name, x)
	if err != nil {
		return 0, err
	}
	return value[T](f(v))
}

// SaturationPressure returns the saturation pressure in MPa at t in K.
// Formula: A*beta^2+B*beta+C=0, theta=t+n9/(t-n10), beta^4=p, x=2C/(-B+sqrt(B^2-4AC)).
// InvalidInputError names t if nonfinite or not above 0; OutOfRangeError names t
// outside 273.15..647.096 K; NoValueError denotes a nonfinite result.
func SaturationPressure[T Float](t T) (T, error) {
	return satEval("t", t, satPressure64)
}

// SaturationPressureSlope returns dp/dT in MPa/K at t in K: 4*beta^3*beta' with
// beta=p^(1/4) and beta'=-(A'beta^2+B'beta+C')/(2A beta+B).
// InvalidInputError names t if nonfinite or not above 0; OutOfRangeError names t
// outside 273.15..647.096 K; NoValueError denotes a nonfinite result.
func SaturationPressureSlope[T Float](t T) (T, error) {
	return satEval("t", t, satSlope64)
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

// SaturationTemperatureSlope returns dT/dp in K/MPa at p in MPa as 1/(dp/dT)
// at the saturation temperature of p, in float64.
// InvalidInputError names p if nonfinite or not above 0; OutOfRangeError names p
// outside 0.000611213..22.064 MPa; NoValueError denotes a nonfinite result.
func SaturationTemperatureSlope[T Float](p T) (T, error) {
	x, err := satCheck("p", p)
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

// VaporizationEnthalpy returns h_vapor-h_liquid in kJ/kg at t in K from the
// Region 2 and Region 1 states at the saturation pressure, rounded to T.
// InvalidInputError names t if nonfinite or not above 0; OutOfRangeError names t
// outside 273.15..623.15 K; NoValueError denotes a nonfinite field or result.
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
// T=2c/(b+sqrt(b^2-4c)) with b=n10+D, c=n9+n10*D, D from the inverse quadratic
// in beta=p^(1/4). InvalidInputError names p if nonfinite or not above 0;
// OutOfRangeError names p outside 0.000611213..22.064 MPa; NoValueError
// denotes a nonfinite result.
func SaturationTemperature[T Float](p T) (T, error) {
	return satEval("p", p, satTemp64)
}

func satTemp64(p float64) float64 {
	n := region4N
	beta := math.Sqrt(math.Sqrt(p))
	e, f, g := hq(beta, 1, n[2], n[5]), hq(beta, n[0], n[3], n[6]), hq(beta, n[1], n[4], n[7])
	d := float64(2*g) / (-f - math.Sqrt(float64(f*f)-float64(float64(4*e)*g)))
	big, small := n[9]+d, n[8]+float64(n[9]*d)
	return float64(2*small) / (big + math.Sqrt(float64(big*big)-float64(4*small)))
}
