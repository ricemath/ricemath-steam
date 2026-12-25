package steam

import "math"

// Native port of src/ionization.rs (IAPWS R11-24, ionization constant of water).
const (
	ionMW   = 18.015268
	ionN    = 6.0
	ionA0   = -0.702132
	ionA1   = 8681.05
	ionA2   = -24145.1
	ionB0   = 0.813876
	ionB1   = -51.4471
	ionB2   = -0.469920
	ionTMin = 273.15
	ionTMax = 1273.15
	ionRho  = 1690.0
)

func ionCheck[T Float](name string, v T, lo, hi float64, rng string) (float64, error) {
	if !isFinite(v) {
		return 0, &InvalidInputError{Name: name, Reason: "not a finite number"}
	}
	x := float64(v)
	if x < lo || x > hi {
		return 0, &OutOfRangeError{Name: name, Reason: rng}
	}
	return x, nil
}

func ionPkw(t, rho float64) float64 {
	z := rho * math.Exp(ionA0+ionA1/t+ionA2/(t*t)*math.Pow(rho, 2.0/3.0))
	bracket := math.Log10(1+z) - z/(z+1)*rho*(ionB0+ionB1/t+ionB2*rho)
	pkg := 0.61415 + 48251.33/t - 67707.93/(t*t) + 10_102_100.0/(t*t*t)
	return -2*ionN*bracket + pkg + 2*math.Log10(ionMW/1000)
}

func ionFinish[T Float](v float64) (T, error) {
	if math.IsNaN(v) || math.IsInf(v, 0) {
		return 0, &NoValueError{Reason: "the ionization constant is not a finite number"}
	}
	return fromF64[T](v), nil
}

// IonizationPkw returns pKw of water (IAPWS R11-24) from temperature t (K, 273.15..1273.15) and
// density rho (kg/m³, 0..1690). InvalidInputError for nonfinite input; OutOfRangeError for range.
func IonizationPkw[T Float](t, rho T) (T, error) {
	tv, err := ionCheck("t", t, ionTMin, ionTMax, "273.15 K <= t <= 1273.15 K")
	if err != nil {
		return 0, err
	}
	r, err := ionCheck("rho", rho, 0, ionRho, "0 <= rho <= 1690 kg/m^3")
	if err != nil {
		return 0, err
	}
	return ionFinish[T](ionPkw(tv, r/1000))
}

// IonizationPkwPt returns pKw from pressure p (MPa, 0 < p <= 1000) and temperature t (K); the
// density comes from StatePt.
func IonizationPkwPt[T Float](p, t T) (T, error) {
	pv, err := ionCheck("p", p, 2.2250738585072014e-308, 1000, "0 < p <= 1000 MPa")
	if err != nil {
		return 0, err
	}
	tv, err := ionCheck("t", t, ionTMin, ionTMax, "273.15 K <= t <= 1273.15 K")
	if err != nil {
		return 0, err
	}
	s, err := StatePt(pv, tv)
	if err != nil {
		return 0, err
	}
	return ionFinish[T](ionPkw(tv, s.Rho/1000))
}

// IonizationPkwSaturatedLiquid returns pKw of the saturated liquid at temperature t (K, 273.15..647.096).
func IonizationPkwSaturatedLiquid[T Float](t T) (T, error) {
	tv, err := ionCheck("t", t, ionTMin, 647.096, "273.15 K <= t <= 647.096 K")
	if err != nil {
		return 0, err
	}
	s, err := SaturatedLiquid(tv)
	if err != nil {
		return 0, err
	}
	return ionFinish[T](ionPkw(tv, s.Rho/1000))
}

// NeutralPh returns pKw / 2, the pH of neutral water at pressure p (MPa) and temperature t (K).
func NeutralPh[T Float](p, t T) (T, error) {
	k, err := IonizationPkwPt(p, t)
	if err != nil {
		return 0, err
	}
	return ionFinish[T](float64(k) / 2)
}
