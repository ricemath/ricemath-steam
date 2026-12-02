package steam

import "fmt"

// Region identifies an IF97 pressure-temperature region; it has no units. RegionOf applies the saturation and B23 boundaries; region 4 is a line, not a state region.
type Region int

// IF97 regions distinguish liquid, vapor, dense fluid, and high-temperature steam.
const (
	RegionOne   Region = 1 // RegionOne is liquid up to 623.15 K, at or above saturation pressure.
	RegionTwo   Region = 2 // RegionTwo is vapor below 1073.15 K, below saturation or B23 pressure.
	RegionThree Region = 3 // RegionThree is dense fluid above 623.15 K, at or above B23 pressure.
	RegionFive  Region = 5 // RegionFive is steam from 1073.15 K, limited to 50 MPa above that boundary.
)

// String returns the unitless region name, without errors.
func (r Region) String() string {
	if name, ok := map[Region]string{RegionOne: "One", RegionTwo: "Two", RegionThree: "Three", RegionFive: "Five"}[r]; ok {
		return name
	}
	return fmt.Sprintf("Region(%d)", int(r))
}

// RegionOf uses saturation and B23 boundaries: p in MPa, t in K. InvalidInputError checks p then t; OutOfRangeError rejects p>100, t outside 273.15..2273.15 K, or p>50 when t>1073.15 K.
func RegionOf[T Float](p T, t T) (Region, error) {
	pressure, err := check("p", p, 0, 100, false, "p <= 100 MPa")
	if err != nil {
		return 0, err
	}
	temp, err := check("t", t, 273.15, 2273.15, false, "273.15 K <= t <= 2273.15 K")
	if err != nil {
		return 0, err
	}
	if temp > 1073.15 && pressure > 50 {
		return 0, &OutOfRangeError{Name: "p", Reason: "p <= 50 MPa when t > 1073.15 K"}
	}
	if temp <= 623.15 {
		if pressure >= satPressure64(temp) {
			return RegionOne, nil
		}
		return RegionTwo, nil
	}
	if temp <= 863.15 && pressure >= b23Pressure(temp) {
		return RegionThree, nil
	}
	if temp < 1073.15 {
		return RegionTwo, nil
	}
	return RegionFive, nil
}

// StatePt evaluates the selected IF97 Gibbs equation at p (MPa), t (K). State gives output units. Errors match RegionOf, with OutOfRangeError on p for region 3 (density required), and NoValueError for nonfinite rounded results.
func StatePt[T Float](p T, t T) (State[T], error) {
	region, err := RegionOf(p, t)
	if err != nil {
		return State[T]{}, err
	}
	eval := map[Region]func(float64, float64) (State[T], error){RegionOne: region1Eval[T], RegionTwo: region2Eval[T], RegionFive: region5Eval[T]}[region]
	if eval == nil {
		return State[T]{}, &OutOfRangeError{Name: "p", Reason: "region 3 needs the density"}
	}
	return eval(float64(p), float64(t))
}

// SaturatedLiquid evaluates region 1 at p_sat(t), t in K; State gives units. Errors: InvalidInputError on t, OutOfRangeError outside 273.15..623.15 K, NoValueError.
func SaturatedLiquid[T Float](t T) (State[T], error) { return saturated(t, true) }

// SaturatedVapor evaluates region 2 at p_sat(t), t in K; State gives units. Errors: InvalidInputError on t, OutOfRangeError outside 273.15..623.15 K, NoValueError.
func SaturatedVapor[T Float](t T) (State[T], error) { return saturated(t, false) }

func saturated[T Float](t T, one bool) (State[T], error) {
	temp, err := check("t", t, 273.15, 623.15, false, "273.15 K <= t <= 623.15 K")
	if err != nil {
		return State[T]{}, err
	}
	return region2OrOne[T](satPressure64(temp), temp, one)
}

// StatePh inverts h(p,t) by bisection: p in MPa, h in kJ/kg; State gives units. Errors: InvalidInputError checks p then h; OutOfRangeError rejects p>100, two-phase/region 3 h or t outside 273.15..1073.15 K; NoValueError on nonfinite results.
func StatePh[T Float](p T, h T) (State[T], error) { return inverseState(p, h, "h") }

// StatePs inverts s(p,t) by bisection: p in MPa, s in kJ/(kg K); State gives units. Errors: InvalidInputError checks p then s; OutOfRangeError rejects p>100, two-phase/region 3 s or t outside 273.15..1073.15 K; NoValueError on nonfinite results.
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
	return map[string]float64{"h": st.H, "s": st.S}[name], err
}

func region2OrOne[T Float](p, t float64, one bool) (State[T], error) {
	return map[bool]func(float64, float64) (State[T], error){true: region1Eval[T], false: region2Eval[T]}[one](p, t)
}

func inverseBracket(p, x float64, name string) (float64, float64, bool, error) {
	liquidEnd, vaporStart, err := inverseLimits(p)
	if err != nil {
		return 0, 0, false, err
	}
	for _, phase := range []struct {
		lo, hi, endpoint float64
		one              bool
	}{{273.15, liquidEnd, liquidEnd, true}, {vaporStart, 1073.15, vaporStart, false}} {
		if phase.one && liquidEnd < 273.15 {
			continue
		}
		endpoint, e := inverseProperty(p, phase.endpoint, phase.one, name)
		if e != nil {
			return 0, 0, false, e
		}
		if (phase.one && x <= endpoint) || (!phase.one && x >= endpoint) {
			return phase.lo, phase.hi, phase.one, nil
		}
	}
	reason := map[bool]string{true: "region 3", false: "two-phase"}[p > satPressure64(623.15)]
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
	for i, t := range []float64{lo, hi} {
		v, e := inverseProperty(pressure, t, one, name)
		if e != nil {
			return State[T]{}, e
		}
		if (i == 0 && x < v) || (i == 1 && x > v) {
			return State[T]{}, &OutOfRangeError{Name: name, Reason: "273.15 K <= t <= 1073.15 K"}
		}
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

// ThermalCoefficientsPt returns alpha=(1-tau*g_pitau/g_pi)/t (1/K), kappa=-(pi*g_pipi/g_pi)/p (1/MPa), mu=1000*v*(t*alpha-1)/cp (K/MPa). Inputs p (MPa), t (K) have RegionOf errors, checked in that order. OutOfRangeError names p for region 3, t for region 5; NoValueError denotes nonfinite results.
func ThermalCoefficientsPt[T Float](p T, t T) ([3]T, error) {
	region, err := RegionOf(p, t)
	if err != nil {
		return [3]T{}, err
	}
	var pi, tau float64
	var g gibbs
	pressure, temp := float64(p), float64(t)
	switch region {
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
	return selectValues[T, [3]T]([]float64{alpha, kappa, mu})
}

func selectValues[T Float, A interface{ [3]T | [4]T }](raw []float64) (A, error) {
	var out A
	for i, x := range raw {
		v, err := value[T](x)
		if err != nil {
			return *new(A), err
		}
		out[i] = v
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
	name := map[bool]string{false: "h", true: "s"}[entropy]
	x, err := wetArgument(name, y)
	if err != nil {
		return 0, err
	}
	a, b, err := wetPhases(pressure)
	if err != nil {
		return 0, err
	}
	ends := map[bool][2]float64{false: {a.H, b.H}, true: {a.S, b.S}}[entropy]
	lo, hi := ends[0], ends[1]
	if x < float64(T(lo)) || x > float64(T(hi)) {
		return 0, &OutOfRangeError{Name: name, Reason: "between saturated liquid and vapor"}
	}
	return value[T](min(1, max(0, (x-lo)/(hi-lo))))
}

// QualityPh returns clamp((h-h_liquid)/(h_vapor-h_liquid),0,1), unitless. p: MPa, h: kJ/kg. InvalidInputError checks p then h; OutOfRangeError names p outside saturation at 273.15..623.15 K or h outside the dome (bounds round to T).
func QualityPh[T Float](p T, h T) (T, error) { return wetQuality(p, h, false) }

// QualityPs returns clamp((s-s_liquid)/(s_vapor-s_liquid),0,1), unitless. p: MPa, s: kJ/(kg K). InvalidInputError checks p then s; OutOfRangeError names p outside saturation at 273.15..623.15 K or s outside the dome (bounds round to T).
func QualityPs[T Float](p T, s T) (T, error) { return wetQuality(p, s, true) }

// WetPropertiesPx returns [v,u,h,s]=liquid+x*(vapor-liquid), with x=1 exact. p: MPa, x: mass fraction; outputs: m³/kg, kJ/kg, kJ/kg, kJ/(kg K). InvalidInputError checks p then x; OutOfRangeError rejects p outside saturation at 273.15..623.15 K or x outside [0,1]; NoValueError denotes nonfinite results.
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
	mix := func(lo, hi float64) float64 {
		if quality >= 1 {
			return hi
		}
		return lo + float64(quality*(hi-lo))
	}
	return selectValues[T, [4]T]([]float64{mix(a.V, b.V), mix(a.U, b.U), mix(a.H, b.H), mix(a.S, b.S)})
}
