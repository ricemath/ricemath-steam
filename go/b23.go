package steam

import "math"

// B23Pressure returns boundary pressure in MPa at t in K using
// (n3*t+n2)*t+n1 in float64, rounded to T. InvalidInputError names t for
// nonfinite or nonpositive input; OutOfRangeError names t outside
// 623.15..863.15 K; NoValueError denotes a nonfinite rounded result.
func B23Pressure[T Float](t T) (T, error) {
	x, err := check("t", t, 623.15, 863.15, false, "623.15 <= t <= 863.15 K")
	if err != nil {
		return 0, err
	}
	return value[T](b23Pressure(x))
}

func b23Pressure(t float64) float64 {
	return float64((float64(0.10192970039326e-2*t)-0.11671859879975e1)*t) + 0.34805185628969e3
}

// B23Temperature returns boundary temperature in K at p in MPa using
// n4+sqrt((p-n5)/n3) in float64, rounded to T. InvalidInputError names p
// for nonfinite or nonpositive input; OutOfRangeError names p outside
// 16.5291643..100 MPa; NoValueError denotes a nonfinite rounded result.
func B23Temperature[T Float](p T) (T, error) {
	x, err := check("p", p, 16.5291643, 100, false, "16.5291643 <= p <= 100 MPa")
	if err != nil {
		return 0, err
	}
	return value[T](0.57254459862746e3 + math.Sqrt((x-0.13918839778870e2)/0.10192970039326e-2))
}
