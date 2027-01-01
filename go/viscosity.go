package steam

import "math"

var (
	viscosityH0 = []float64{1.67752, 2.20462, 0.6366564, -0.241605}
	viscosityH1 = [6][7]float64{
		{5.20094e-1, 2.22531e-1, -2.81378e-1, 1.61913e-1, -3.25372e-2, 0, 0},
		{8.50895e-2, 9.99115e-1, -9.06851e-1, 2.57399e-1, 0, 0, 0},
		{-1.08374, 1.88797, -7.72479e-1, 0, 0, 0, 0},
		{-2.89555e-1, 1.26613, -4.89837e-1, 0, 6.98452e-2, 0, -4.35673e-3},
		{0, 0, -2.57040e-1, 0, 0, 8.72102e-3, 0},
		{0, 1.20573e-1, 0, 0, 0, 0, -5.93264e-4},
	}
)

// Viscosity returns industrial IAPWS 2008 dynamic viscosity in Pa s:
// mu = 1e-4 * mu0(t) * exp(d*s), where d = rho/322 and s is the
// residual polynomial in d-1 and (647.096-t)/t, evaluated by Horner rule.
// The critical enhancement factor mu2 is 1. Density rho is in kg/m³;
// temperature t is in K. The caller selects a physically valid pair.
// InvalidInputError names nonfinite or negative rho, or nonfinite/nonpositive t;
// OutOfRangeError names t outside 273.15..1173.15 K. Checks run rho, then t.
// NoValueError denotes a nonfinite rounded result. Bounds round to T;
// computation uses float64 and rounds the final result to T.
func Viscosity[T Float](rho, t T) (T, error) {
	r, err := check("rho", rho, 0, math.Inf(1), true, "rho >= 0 kg/m^3")
	if err != nil {
		return 0, err
	}
	temp, err := check("t", t, 273.15, 1173.15, false, "273.15 K <= t <= 1173.15 K")
	if err != nil {
		return 0, err
	}
	tb, rinv, dt := temp/647.096, 647.096/temp, (647.096-temp)/temp
	d := r / 322.0
	dm := d - 1.0
	zero := math.Sqrt(tb) / horner(viscosityH0, rinv)
	s := 0.0
	for i := len(viscosityH1) - 1; i >= 0; i-- {
		s = float64(s*dt) + horner(viscosityH1[i][:], dm)
	}
	return value[T](float64(1e-4*zero) * transportExp(d*s))
}
