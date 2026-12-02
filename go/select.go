package steam

import "fmt"

// Region identifies an IF97 pressure-temperature region; it has no units.
// RegionOf applies the saturation and B23 boundaries; region 4 is a line, not a state region.
type Region int

const (
	// RegionOne is liquid up to 623.15 K, at or above saturation pressure.
	RegionOne Region = 1
	// RegionTwo is vapor below 1073.15 K, below saturation or B23 pressure.
	RegionTwo Region = 2
	// RegionThree is dense fluid above 623.15 K, at or above B23 pressure.
	RegionThree Region = 3
	// RegionFive is steam from 1073.15 K, limited to 50 MPa above that boundary.
	RegionFive Region = 5
)

// String returns the unitless region name, without errors.
func (r Region) String() string {
	switch r {
	case RegionOne:
		return "One"
	case RegionTwo:
		return "Two"
	case RegionThree:
		return "Three"
	case RegionFive:
		return "Five"
	default:
		return fmt.Sprintf("Region(%d)", int(r))
	}
}

func checkedPt[T Float](p, t T) (float64, float64, error) {
	pressure, err := check("p", p, 0, 100, false, "p <= 100 MPa")
	if err != nil {
		return 0, 0, err
	}
	temp, err := check("t", t, 273.15, 2273.15, false, "273.15 K <= t <= 2273.15 K")
	if err != nil {
		return 0, 0, err
	}
	if temp > 1073.15 && pressure > 50 {
		return 0, 0, &OutOfRangeError{Name: "p", Reason: "p <= 50 MPa when t > 1073.15 K"}
	}
	return pressure, temp, nil
}

func regionAt(p, t float64) Region {
	if t <= 623.15 {
		if p >= satPressure64(t) {
			return RegionOne
		}
		return RegionTwo
	}
	if t <= 863.15 && p >= b23Pressure(t) {
		return RegionThree
	}
	if t < 1073.15 {
		return RegionTwo
	}
	return RegionFive
}

// RegionOf selects the IF97 region using saturation and B23 pressures (MPa) at t (K).
// Checks p then t: InvalidInputError for nonfinite/nonpositive inputs; OutOfRangeError
// for p > 100, t outside 273.15..2273.15, or p > 50 when t > 1073.15.
// Comparisons use float64 inputs; saturation equality selects RegionOne.
func RegionOf[T Float](p T, t T) (Region, error) {
	pressure, temp, err := checkedPt(p, t)
	if err != nil {
		return 0, err
	}
	return regionAt(pressure, temp), nil
}

// StatePt evaluates the selected IF97 Gibbs equation at p (MPa), t (K).
// State gives output units. Errors match RegionOf, with OutOfRangeError on p
// for region 3 (density required), and NoValueError for nonfinite rounded results.
func StatePt[T Float](p T, t T) (State[T], error) {
	pressure, temp, err := checkedPt(p, t)
	if err != nil {
		return State[T]{}, err
	}
	switch regionAt(pressure, temp) {
	case RegionOne:
		return region1Eval[T](pressure, temp)
	case RegionTwo:
		return region2Eval[T](pressure, temp)
	case RegionFive:
		return region5Eval[T](pressure, temp)
	case RegionThree:
	}
	return State[T]{}, &OutOfRangeError{Name: "p", Reason: "region 3 needs the density"}
}

// SaturatedLiquid evaluates region 1 at the unrounded saturation pressure of t (K).
// State gives output units. InvalidInputError names nonfinite/nonpositive t;
// OutOfRangeError names t outside 273.15..623.15 K; NoValueError denotes nonfinite results.
func SaturatedLiquid[T Float](t T) (State[T], error) {
	temp, err := check("t", t, 273.15, 623.15, false, "273.15 K <= t <= 623.15 K")
	if err != nil {
		return State[T]{}, err
	}
	return region1Eval[T](satPressure64(temp), temp)
}

// SaturatedVapor evaluates region 2 at the unrounded saturation pressure of t (K).
// State gives output units. InvalidInputError names nonfinite/nonpositive t;
// OutOfRangeError names t outside 273.15..623.15 K; NoValueError denotes nonfinite results.
func SaturatedVapor[T Float](t T) (State[T], error) {
	temp, err := check("t", t, 273.15, 623.15, false, "273.15 K <= t <= 623.15 K")
	if err != nil {
		return State[T]{}, err
	}
	return region2Eval[T](satPressure64(temp), temp)
}

// StatePh bisects the region 1 or 2 enthalpy equation at p (MPa), h (kJ/kg),
// to adjacent float64 temperatures, returning the lower end; State gives output units.
// InvalidInputError checks p then nonfinite h. OutOfRangeError names p above 100
// or h in two-phase/region 3 states or outside 273.15..1073.15 K.
// NoValueError denotes a nonfinite state field. Negative finite h is permitted.
func StatePh[T Float](p T, h T) (State[T], error) { return inverseState(p, h, "h") }

// StatePs bisects the region 1 or 2 entropy equation at p (MPa), s (kJ/(kg K)),
// to adjacent float64 temperatures, returning the lower end; State gives output units.
// InvalidInputError checks p then nonfinite s. OutOfRangeError names p above 100
// or s in two-phase/region 3 states or outside 273.15..1073.15 K.
// NoValueError denotes a nonfinite state field. Negative finite s is permitted.
func StatePs[T Float](p T, s T) (State[T], error) { return inverseState(p, s, "s") }

func inverseLimits(p float64) (float64, float64, error) {
	if p > satPressure64(623.15) {
		t, err := B23Temperature(p)
		return 623.15, t, err
	}
	if p < satPressure64(273.15) {
		return 0, 273.15, nil
	}
	t, err := SaturationTemperature(p)
	return t, t, err
}

func inverseProperty(p, t float64, one bool, name string) (float64, error) {
	st, err := region2OrOne[float64](p, t, one)
	if name == "h" {
		return st.H, err
	}
	return st.S, err
}

func region2OrOne[T Float](p, t float64, one bool) (State[T], error) {
	if one {
		return region1Eval[T](p, t)
	}
	return region2Eval[T](p, t)
}

func inverseBracket(p, x float64, name string) (float64, float64, bool, error) {
	liquidEnd, vaporStart, err := inverseLimits(p)
	if err != nil {
		return 0, 0, false, err
	}
	if liquidEnd >= 273.15 {
		endpoint, e := inverseProperty(p, liquidEnd, true, name)
		if e != nil {
			return 0, 0, false, e
		}
		if x <= endpoint {
			return 273.15, liquidEnd, true, nil
		}
	}
	endpoint, err := inverseProperty(p, vaporStart, false, name)
	if err != nil {
		return 0, 0, false, err
	}
	if x >= endpoint {
		return vaporStart, 1073.15, false, nil
	}
	reason := "two-phase"
	if p > satPressure64(623.15) {
		reason = "region 3"
	}
	return 0, 0, false, &OutOfRangeError{Name: name, Reason: reason}
}

func inverseState[T Float](p, y T, name string) (State[T], error) {
	pressure, err := check("p", p, 0, 100, false, "p <= 100 MPa")
	if err != nil {
		return State[T]{}, err
	}
	x, err := wetArgument(name, y)
	if err != nil {
		return State[T]{}, err
	}
	lo, hi, one, err := inverseBracket(pressure, x, name)
	if err != nil {
		return State[T]{}, err
	}
	low, err := inverseProperty(pressure, lo, one, name)
	if err != nil {
		return State[T]{}, err
	}
	high, err := inverseProperty(pressure, hi, one, name)
	if err != nil {
		return State[T]{}, err
	}
	if x < low || x > high {
		return State[T]{}, &OutOfRangeError{Name: name, Reason: "273.15 K <= t <= 1073.15 K"}
	}
	for range 200 {
		mid := lo + float64((hi-lo)*0.5)
		if mid <= lo || mid >= hi {
			break
		}
		v, e := inverseProperty(pressure, mid, one, name)
		if e != nil {
			return State[T]{}, e
		}
		if v <= x {
			lo = mid
		} else {
			hi = mid
		}
	}
	return region2OrOne[T](pressure, lo, one)
}

// ThermalCoefficientsPt returns alpha=(1-tau*g_pitau/g_pi)/t (1/K),
// kappa=-(pi*g_pipi/g_pi)/p (1/MPa), mu=1000*v*(t*alpha-1)/cp (K/MPa).
// Inputs p (MPa), t (K) have RegionOf errors, checked in that order.
// OutOfRangeError names p for region 3, t for region 5; NoValueError denotes nonfinite results.
func ThermalCoefficientsPt[T Float](p T, t T) ([3]T, error) {
	pressure, temp, err := checkedPt(p, t)
	if err != nil {
		return [3]T{}, err
	}
	var pi, tau float64
	var g gibbs
	switch regionAt(pressure, temp) {
	case RegionOne:
		pi, tau, g = region1Gibbs(pressure, temp)
	case RegionTwo:
		pi, tau, g = region2Gibbs(pressure, temp)
	case RegionThree:
		return [3]T{}, &OutOfRangeError{Name: "p", Reason: "region 3 needs the density"}
	case RegionFive:
		return [3]T{}, &OutOfRangeError{Name: "t", Reason: "thermal coefficients require region 1 or 2"}
	}
	alpha := (1 - float64(tau*g[5])/g[1]) / temp
	kappa := -(pi * g[2] / g[1]) / pressure
	v := (gasConstant * temp) * (pi * g[1]) / (pressure * 1000)
	cp := -(gasConstant * ((tau * tau) * g[4]))
	mu := 1000 * v * (float64(temp*alpha) - 1) / cp
	var out [3]T
	for i, x := range [3]float64{alpha, kappa, mu} {
		out[i], err = value[T](x)
		if err != nil {
			return [3]T{}, err
		}
	}
	return out, nil
}

func wetPressure[T Float](p T) (float64, error) {
	return check("p", p, satPressure64(273.15), satPressure64(623.15), false, "saturation pressure at 273.15 K <= p <= saturation pressure at 623.15 K")
}

func wetPhases(p float64) (State[float64], State[float64], error) {
	var t float64
	if p < 0.000611213 {
		lo, hi := 273., 274.
		for range 50 {
			mid := lo + float64((hi-lo)*0.5)
			if satPressure64(mid) < p {
				lo = mid
			} else {
				hi = mid
			}
		}
		t = lo + float64((hi-lo)*0.5)
	} else {
		var err error
		t, err = SaturationTemperature(p)
		if err != nil {
			return State[float64]{}, State[float64]{}, err
		}
	}
	a, err := region1Eval[float64](p, t)
	if err != nil {
		return State[float64]{}, State[float64]{}, err
	}
	b, err := region2Eval[float64](p, t)
	return a, b, err
}

func wetArgument[T Float](name string, y T) (float64, error) {
	if !isFinite(y) {
		return 0, &InvalidInputError{Name: name, Reason: "must be finite"}
	}
	return float64(y), nil
}

func wetQuality[T Float](p, y T, entropy bool) (T, error) {
	pressure, err := wetPressure(p)
	if err != nil {
		return 0, err
	}
	name := "h"
	if entropy {
		name = "s"
	}
	x, err := wetArgument(name, y)
	if err != nil {
		return 0, err
	}
	a, b, err := wetPhases(pressure)
	if err != nil {
		return 0, err
	}
	lo, hi := a.H, b.H
	if entropy {
		lo, hi = a.S, b.S
	}
	if x < float64(T(lo)) || x > float64(T(hi)) {
		return 0, &OutOfRangeError{Name: name, Reason: "between saturated liquid and vapor"}
	}
	return value[T](min(1, max(0, (x-lo)/(hi-lo))))
}

// QualityPh returns vapor mass fraction (h-h_liquid)/(h_vapor-h_liquid), clamped to [0,1].
// Inputs are p (MPa), h (kJ/kg); saturation temperatures span 273.15..623.15 K.
// InvalidInputError checks pressure first, then nonfinite h; OutOfRangeError names
// p outside the saturation range or h outside the dome. Bounds round to T.
func QualityPh[T Float](p T, h T) (T, error) { return wetQuality(p, h, false) }

// QualityPs returns vapor mass fraction (s-s_liquid)/(s_vapor-s_liquid), clamped to [0,1].
// Inputs are p (MPa), s (kJ/(kg K)); saturation temperatures span 273.15..623.15 K.
// InvalidInputError checks pressure first, then nonfinite s; OutOfRangeError names
// p outside the saturation range or s outside the dome. Bounds round to T.
func QualityPs[T Float](p T, s T) (T, error) { return wetQuality(p, s, true) }

// WetPropertiesPx returns [v,u,h,s] as liquid+x*(vapor-liquid), with x=1 exact.
// Inputs: p (MPa), x (unitless vapor mass fraction); outputs: m³/kg, kJ/kg,
// kJ/kg, kJ/(kg K). Saturation temperatures span 273.15..623.15 K.
// InvalidInputError checks pressure first, then nonfinite x; OutOfRangeError names
// p outside saturation bounds or x outside [0,1]; NoValueError denotes nonfinite results.
func WetPropertiesPx[T Float](p T, x T) ([4]T, error) {
	pressure, err := wetPressure(p)
	if err != nil {
		return [4]T{}, err
	}
	quality, err := wetArgument("x", x)
	if err != nil {
		return [4]T{}, err
	}
	if quality < 0 || quality > 1 {
		return [4]T{}, &OutOfRangeError{Name: "x", Reason: "0 <= x <= 1"}
	}
	a, b, err := wetPhases(pressure)
	if err != nil {
		return [4]T{}, err
	}
	var out [4]T
	for i, pair := range [4][2]float64{{a.V, b.V}, {a.U, b.U}, {a.H, b.H}, {a.S, b.S}} {
		mixed := pair[1]
		if quality < 1 {
			mixed = pair[0] + float64(quality*(pair[1]-pair[0]))
		}
		out[i], err = value[T](mixed)
		if err != nil {
			return [4]T{}, err
		}
	}
	return out, nil
}
