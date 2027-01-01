package steam

import "math"

var (
	conductivityL0 = []float64{2.443221e-3, 1.323095e-2, 6.770357e-3, -3.454586e-3, 4.096266e-4}
	conductivityL1 = [5][6]float64{
		{1.60397357, -0.646013523, 0.111443906, 0.102997357, -0.0504123634, 0.00609859258},
		{2.33771842, -2.78843778, 1.53616167, -0.463045512, 0.0832827019, -0.00719201245},
		{2.19650529, -4.54580785, 3.55777244, -1.40944978, 0.275418278, -0.0205938816},
		{-1.21051378, 1.60812989, -0.621178141, 0.0716373224, 0.0, 0.0},
		{-2.7203370, 4.57586331, -3.18369245, 1.1168348, -0.19268305, 0.012913842},
	}
)

func horner(coeffs []float64, x float64) float64 {
	acc := 0.
	for i := len(coeffs) - 1; i >= 0; i-- {
		acc = float64(acc*x) + coeffs[i]
	}
	return acc
}

// ThermalConductivityBackground returns lambda0(t)*lambda1(rho,t) in W/(m K),
// omitting critical enhancement. Density is in kg/m³ and temperature in K.
// InvalidInputError names nonfinite or negative rho, or nonfinite/nonpositive t;
// OutOfRangeError names t outside 273.15..1173.15 K. Checks run rho, then t.
// NoValueError denotes a nonfinite rounded result. Bounds and results round to T.
func ThermalConductivityBackground[T Float](rho, t T) (T, error) {
	r, err := check("rho", rho, 0, math.Inf(1), true, "rho >= 0")
	if err != nil {
		return 0, err
	}
	temp, err := check("t", t, 273.15, 1173.15, false, "273.15 K <= t <= 1173.15 K")
	if err != nil {
		return 0, err
	}
	tb, rinv, dt := temp/647.096, 647.096/temp, (647.096-temp)/temp
	d := r / 322.
	dm := d - 1
	zero := math.Sqrt(tb) / horner(conductivityL0, rinv)
	s := 0.
	for i := len(conductivityL1) - 1; i >= 0; i-- {
		s = float64(s*dt) + horner(conductivityL1[i][:], dm)
	}
	return value[T](float64(1e-3*zero) * transportExp(d*s))
}
