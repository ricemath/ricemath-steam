package steam

import "math"

var metastableIdeal = []term{{0, 0, -0.96937268393049e1}, {0, 1, 0.10087275970006e2}, {0, -5, -0.56087911283020e-2}, {0, -4, 0.71452738081455e-1}, {0, -3, -0.40710498223928}, {0, -2, 0.14240819171444e1}, {0, -1, -0.43839511319450e1}, {0, 2, -0.28408632460772}, {0, 3, 0.21268463753307e-1}}

var metastableResidual = []term{{1, 0, -0.73362260186506e-2}, {1, 2, -0.88223831943146e-1}, {1, 5, -0.72334555213245e-1}, {1, 11, -0.40813178534455e-2}, {2, 1, 0.20097803380207e-2}, {2, 7, -0.53045921898642e-1}, {2, 16, -0.76190409086970e-2}, {3, 4, -0.63498037657313e-2}, {3, 16, -0.86043093028588e-1}, {4, 7, 0.75321581522770e-2}, {4, 10, -0.79238375446139e-2}, {5, 9, -0.22888160778447e-3}, {5, 10, -0.26456501482810e-2}}

var criticalA = [5][6]float64{
	{6.53786807199516, -5.61149954923348, 3.39624167361325, -2.27492629730878, 10.2631854662709, 1.97815050331519},
	{6.52717759281799, -6.30816983387575, 8.08379285492595, -9.82240510197603, 12.1358413791395, -5.54349664571295},
	{5.35500529896124, -3.96415689925446, 8.91990208918795, -12.033872950579, 9.19494865194302, -2.16866274479712},
	{1.55225959906681, 0.464621290821181, 8.93237374861479, -11.0321960061126, 6.1678099993336, -0.965458722086812},
	{1.11999926419994, 0.595748562571649, 9.8895256507892, -10.325505114704, 4.66861294457414, -0.503243546373828},
}

var dielectricTable = [11][3]float64{
	{0.978224486826, 1.0, 0.25},
	{-0.957771379375, 1.0, 1.0},
	{0.237511794148, 1.0, 2.5},
	{0.714692244396, 2.0, 1.5},
	{-0.298217036956, 3.0, 1.5},
	{-0.108863472196, 3.0, 2.5},
	{0.949327488264e-1, 4.0, 2.0},
	{-0.980469816509e-2, 5.0, 2.0},
	{0.165167634970e-4, 6.0, 5.0},
	{0.937359795772e-4, 7.0, 0.5},
	{-0.123179218720e-9, 10.0, 10.0},
}

// metastableLower is the temperature of the 5% moisture line at p (ts is the saturation temperature at p).
func metastableLower(pressure, ts float64) (float64, error) {
	liquid, err := region1Eval[float64](pressure, ts)
	if err != nil {
		return 0, err
	}
	vapor, err := region2Eval[float64](pressure, ts)
	if err != nil {
		return 0, err
	}
	target := vapor.H - float64(0.05*(vapor.H-liquid.H))
	lo, hi := ts*0.5, ts
	for range 64 {
		mid := lo + (hi-lo)*0.5
		tau := 540 / mid
		_, gt, _ := sums(metastableIdeal, tau)
		h := gasConstant * mid * (tau * (gt + series(metastableResidual, pressure, tau-0.5).fy))
		if h < target {
			lo = mid
		} else {
			hi = mid
		}
	}
	return lo + (hi-lo)*0.5, nil
}

// Region2Metastable returns a metastable vapor State at p in MPa and t in K.
// Checks p (0.000611657..10), then t (5% moisture line..saturation).
// Errors are InvalidInputError, OutOfRangeError or NoValueError; bounds round to T.
func Region2Metastable[T Float](p, t T) (State[T], error) {
	pressure, err := check("p", p, 0.000611657, 10, false, "0.000611657 MPa <= p <= 10 MPa")
	if err != nil {
		return State[T]{}, err
	}
	if _, err = check("t", t, 0, math.MaxFloat64, false, "t must be positive"); err != nil {
		return State[T]{}, err
	}
	ts, err := SaturationTemperature(pressure)
	if err != nil {
		return State[T]{}, err
	}
	lo, err := metastableLower(pressure, ts)
	if err != nil {
		return State[T]{}, err
	}
	temp, err := check("t", t, lo, ts, false, "5% equilibrium moisture temperature <= t <= saturation temperature at p")
	if err != nil {
		return State[T]{}, err
	}
	tau := 540 / temp
	s := series(metastableResidual, pressure, tau-0.5)
	i0, i1, i2 := sums(metastableIdeal, tau)
	return fromGibbs[T](pressure, temp, pressure, tau, gibbs{float64(math.Log(pressure)+i0) + s.f, 1/pressure + s.fx, s.fxx - 1/(pressure*pressure), i1 + s.fy, i2 + s.fyy, s.fxy})
}

func criticalClamp(v float64) float64 {
	if math.IsNaN(v) || v < 0 || v > 1e13 {
		return 1e13
	}
	return v
}

func criticalTotal(s State[float64]) (float64, error) {
	bg, err := ThermalConductivityBackground(s.Rho, s.T)
	if err != nil {
		return 0, err
	}
	d, tb := s.Rho/322, s.T/647.096
	j := 0
	for _, bound := range []float64{0.310559006, 0.776397516, 1.242236025, 1.863354037} {
		if d > bound {
			j++
		}
	}
	zeta := criticalClamp(1e6 * s.Cp / (s.Cv * s.W * s.W))
	dchi := math.Max(d*(22.064/322*zeta-1/horner(criticalA[j][:], d)*1.5/tb), 0)
	y := 0.13 * math.Pow(dchi/0.06, 0.630/1.239) / 0.40
	if y < 1.2e-7 || s.Rho <= 0 {
		return bg, nil
	}
	kappa := s.Cp / s.Cv
	inner := float64((1-1/kappa)*math.Atan(y)) + y/kappa
	cut := 1 - math.Exp(-1/(1/y+y*y/(3*d*d)))
	z := 2 / (math.Pi * y) * (inner - cut)
	mu, err := Viscosity(s.Rho, s.T)
	if err != nil {
		return 0, err
	}
	return bg + float64(1e-3*177.8514*d*(criticalClamp(s.Cp)/0.46151805)*tb/(mu*1e6)*z), nil
}

// ThermalConductivity returns conductivity including critical enhancement in W/(m K).
// Inputs p (MPa), t (K) and errors match RegionOf and Region3Pt; results round once to T.
// Region 5 uses the background value and its temperature limit (1173.15 K).
func ThermalConductivity[T Float](p, t T) (T, error) {
	region, err := RegionOf(p, t)
	if err != nil {
		return 0, err
	}
	var s State[float64]
	switch region {
	case RegionOne:
		s, err = region1Eval[float64](float64(p), float64(t))
	case RegionTwo:
		s, err = region2Eval[float64](float64(p), float64(t))
	case RegionThree:
		s, err = Region3Pt(float64(p), float64(t))
	case RegionFive:
		s, err = region5Eval[float64](float64(p), float64(t))
		if err != nil {
			return 0, err
		}
		bg, e := ThermalConductivityBackground(s.Rho, s.T)
		if e != nil {
			return 0, e
		}
		return value[T](bg)
	}
	if err != nil {
		return 0, err
	}
	total, err := criticalTotal(s)
	if err != nil {
		return 0, err
	}
	return value[T](total)
}

// ThermalConductivityRhoT returns conductivity in W/(m K) for region 3.
// Checks rho > 0 (kg/m³), then t in 623.15..863.15 K; errors match Region3.
func ThermalConductivityRhoT[T Float](rho, t T) (T, error) {
	r, err := check("rho", rho, 0, math.Inf(1), false, "rho > 0 kg/m^3")
	if err != nil {
		return 0, err
	}
	temp, err := check("t", t, 623.15, 863.15, false, "623.15 K <= t <= 863.15 K")
	if err != nil {
		return 0, err
	}
	s, err := region3Eval[float64](r, temp)
	if err != nil {
		return 0, err
	}
	total, err := criticalTotal(s)
	if err != nil {
		return 0, err
	}
	return value[T](total)
}

// DielectricConstant returns dimensionless relative permittivity at t (K), rho (kg/m³).
// Checks t in 238..873, then rho in 0..1300; returns the usual named input/range errors or NoValueError.
func DielectricConstant[T Float](t, rho T) (T, error) {
	temp, err := check("t", t, 238, 873, false, "238 <= t <= 873 K")
	if err != nil {
		return 0, err
	}
	r, err := check("rho", rho, 0, 1300, true, "0 <= rho <= 1300 kg/m^3")
	if err != nil {
		return 0, err
	}
	eps0 := 1 / (4e-7 * math.Pi * 299792458. * 299792458.)
	molar := r / 0.018015268
	delta, tau := molar/(322/0.018015268), 647.096/temp
	g := 1.
	for _, row := range dielectricTable {
		g = float64(row[0]*math.Pow(delta, row[1])*math.Pow(tau, row[2])) + g
	}
	g = float64(0.196096504426e-2*delta*math.Pow(temp/228-1, -1.2)) + g
	a := 6.0221367e23 * 6.138e-30 * 6.138e-30 * molar * g / (eps0 * 1.380658e-23 * temp)
	b := 6.0221367e23 * 1.636e-40 * molar / (3 * eps0)
	root := math.Sqrt(float64(float64(float64(float64(9+float64(2*a))+float64(18*b))+float64(a*a))+float64(10*a*b)) + float64(9*b*b))
	return value[T](float64(float64(float64(1+a)+float64(5*b))+root) / (4 - 4*b))
}

// RefractiveIndex returns a dimensionless index at t (K), rho (kg/m³), wavelength (µm).
// Checks t in 261.15..773.15, rho in 0..1060, wavelength in 0.2..1.1, in order.
// Errors are InvalidInputError, OutOfRangeError or NoValueError; bounds and results round to T.
func RefractiveIndex[T Float](t, rho, wavelength T) (T, error) {
	temp, err := check("t", t, 261.15, 773.15, false, "-12 <= t <= 500 C")
	if err != nil {
		return 0, err
	}
	r, err := check("rho", rho, 0, 1060, true, "0 <= rho <= 1060 kg/m^3")
	if err != nil {
		return 0, err
	}
	lam, err := check("wavelength", wavelength, 0.2, 1.1, false, "0.2 <= wavelength <= 1.1 um")
	if err != nil {
		return 0, err
	}
	tb, rb, lb := temp/273.15, r/1000, lam/0.589
	l2 := lb * lb
	sum := float64(0.244257733+float64(9.74634476e-3*rb)) + float64(-3.73234996e-3*tb)
	sum = float64(sum+float64(2.68678472e-4*l2*tb)) + 1.58920570e-3/l2
	sum += 2.45934259e-3 / (l2 - 0.2292020*0.2292020)
	sum = float64(sum+0.900704920/(l2-5.432937*5.432937)) + float64(-1.66626219e-2*rb*rb)
	x := rb * sum
	return value[T](math.Sqrt(float64(1+float64(2*x)) / (1 - x)))
}
