package steam

import "math"

// SurfaceTension returns water-vapor surface tension in N/m:
// sigma = 0.2358 * tau^1.256 * (1 - 0.625*tau), tau = (647.096-t)/647.096.
// Temperature t is in K, with bounds 273.15..647.096 rounded to T.
// At the critical temperature the result is exactly positive zero.
// InvalidInputError names t for nonfinite or nonpositive inputs;
// OutOfRangeError names t outside the bounds. NoValueError denotes a nonfinite
// rounded result. Evaluation uses float64 and rounds the final result to T.
func SurfaceTension[T Float](t T) (T, error) {
	temp, err := check("t", t, 273.15, 647.096, false, "273.15 <= t <= 647.096 K")
	if err != nil {
		return 0, err
	}
	tau := (647.096 - temp) / 647.096
	sigma := 0.0
	if tau > 0 {
		sigma = float64(0.2358*math.Pow(tau, 1.256)) * (1.0 - float64(0.625*tau))
	}
	return value[T](sigma)
}
