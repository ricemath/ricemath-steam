package steam

import "strings"

// Native port of src/by_name.rs: one call by property name. Values are IAPWS-IF97 values in the
// units of State (K, MPa, kJ/kg, kJ/(kg K), m³/kg, kg/m³); Viscosity is Pa s, ThermalConductivity
// W/(m K), SurfaceTension N/m, Quality and Prandtl are dimensionless.

// Property names a property for StateFrom, PropertyOf and PropertyText.
type Property int

// The properties.
const (
	PropTemperature Property = iota
	PropPressure
	PropEnthalpy
	PropEntropy
	PropVolume
	PropDensity
	PropInternalEnergy
	PropCp
	PropCv
	PropSpeedOfSound
	PropQuality
	PropViscosity
	PropThermalConductivity
	PropSurfaceTension
	PropPrandtlNumber
)

const propNames = "temperature, pressure, enthalpy, entropy, volume, density, internal_energy, cp, cv, speed_of_sound, quality, viscosity, thermal_conductivity, surface_tension, prandtl; letters T, P, H, S, D, U, Q, C, O, A, V, L, I"

func propParse(name, which string) (Property, error) {
	table := []struct {
		p     Property
		names []string
	}{
		{PropTemperature, []string{"temperature", "t"}},
		{PropPressure, []string{"pressure", "p"}},
		{PropEnthalpy, []string{"enthalpy", "h"}},
		{PropEntropy, []string{"entropy", "s"}},
		{PropVolume, []string{"volume"}},
		{PropDensity, []string{"density", "d"}},
		{PropInternalEnergy, []string{"internal_energy", "internalenergy", "u"}},
		{PropCp, []string{"cp", "c"}},
		{PropCv, []string{"cv", "o"}},
		{PropSpeedOfSound, []string{"speed_of_sound", "speedofsound", "a"}},
		{PropQuality, []string{"quality", "q"}},
		{PropViscosity, []string{"viscosity", "v"}},
		{PropThermalConductivity, []string{"thermal_conductivity", "conductivity", "l"}},
		{PropSurfaceTension, []string{"surface_tension", "surfacetension", "i"}},
		{PropPrandtlNumber, []string{"prandtl", "prandtl_number"}},
	}
	for _, row := range table {
		for _, n := range row.names {
			if strings.EqualFold(name, n) {
				return row.p, nil
			}
		}
	}
	return 0, &InvalidInputError{Name: which, Reason: propNames}
}

var propPairs = [][2]Property{
	{PropPressure, PropTemperature}, {PropPressure, PropEnthalpy}, {PropPressure, PropEntropy},
	{PropPressure, PropQuality}, {PropTemperature, PropQuality}, {PropTemperature, PropEntropy},
	{PropTemperature, PropVolume}, {PropTemperature, PropDensity}, {PropPressure, PropVolume},
	{PropEnthalpy, PropEntropy},
}

// StateFrom returns the state for two input properties in either order. Supported pairs: (P, T),
// (P, H), (P, S), (P, Q), (T, Q), (T, S), (T, V), (T, D), (P, V), (H, S). Any other pair is an
// InvalidInputError named "input".
func StateFrom[T Float](input1 Property, value1 T, input2 Property, value2 T) (State[T], error) {
	a, va, b, vb := input1, value1, input2, value2
	found := false
	for _, pr := range propPairs {
		if pr[0] == input1 && pr[1] == input2 {
			found = true
		}
	}
	if !found {
		for _, pr := range propPairs {
			if pr[0] == input2 && pr[1] == input1 {
				a, va, b, vb = input2, value2, input1, value1
				found = true
			}
		}
	}
	if !found {
		return State[T]{}, &InvalidInputError{Name: "input", Reason: "pair not supported"}
	}
	switch [2]Property{a, b} {
	case propPairs[0]:
		return StatePt(va, vb)
	case propPairs[1]:
		return StatePh(va, vb)
	case propPairs[2]:
		return StatePs(va, vb)
	case propPairs[3]:
		return StatePx(va, vb)
	case propPairs[4]:
		return StateTx(va, vb)
	case propPairs[5]:
		return StateTs(va, vb)
	case propPairs[6]:
		return StateTv(va, vb)
	case propPairs[7]:
		return StateTrho(va, vb)
	case propPairs[8]:
		return StatePv(va, vb)
	}
	return StateHs(va, vb)
}

func propIs(a, b, x, y Property) bool { return a == x && b == y || a == y && b == x }

func propWet[T Float](in1, in2 Property, st State[T]) bool {
	if in1 == PropQuality || in2 == PropQuality {
		return true
	}
	x, err := QualityPh(st.P, st.H)
	return err == nil && x > 0 && x < 1
}

func propQuality[T Float](in1 Property, v1 T, in2 Property, v2 T, st State[T]) (float64, error) {
	if in1 == PropQuality {
		return float64(v1), nil
	}
	if in2 == PropQuality {
		return float64(v2), nil
	}
	var x T
	var err error
	switch {
	case propIs(in1, in2, PropPressure, PropEnthalpy):
		x, err = QualityPh(st.P, st.H)
	case propIs(in1, in2, PropPressure, PropEntropy):
		x, err = QualityPs(st.P, st.S)
	default:
		err = &NoValueError{Reason: "quality is not defined for this pair"}
	}
	if err != nil {
		return 0, err
	}
	if x > 0 && x < 1 {
		return float64(x), nil
	}
	return 0, &NoValueError{Reason: "the state is single-phase: no quality"}
}

// PropertyOf returns the property output for the state given by two inputs (see StateFrom), as
// float64. Quality of a single-phase state, and Viscosity, ThermalConductivity and Prandtl in the
// wet region, are NoValueError. Errors of the state function pass through.
func PropertyOf[T Float](output, input1 Property, value1 T, input2 Property, value2 T) (float64, error) {
	st, err := StateFrom(input1, value1, input2, value2)
	if err != nil {
		return 0, err
	}
	onePhase := func() error {
		if propWet(input1, input2, st) {
			return &NoValueError{Reason: "defined for one phase only: the state is in the wet region"}
		}
		return nil
	}
	mu := func() (float64, error) {
		if err := onePhase(); err != nil {
			return 0, err
		}
		m, err := Viscosity(st.Rho, st.T)
		return float64(m), err
	}
	lam := func() (float64, error) {
		if err := onePhase(); err != nil {
			return 0, err
		}
		l, err := ThermalConductivityRhoT(st.Rho, st.T)
		return float64(l), err
	}
	switch output {
	case PropTemperature:
		return float64(st.T), nil
	case PropPressure:
		return float64(st.P), nil
	case PropEnthalpy:
		return float64(st.H), nil
	case PropEntropy:
		return float64(st.S), nil
	case PropVolume:
		return float64(st.V), nil
	case PropDensity:
		return float64(st.Rho), nil
	case PropInternalEnergy:
		return float64(st.U), nil
	case PropCp:
		return float64(st.Cp), nil
	case PropCv:
		return float64(st.Cv), nil
	case PropSpeedOfSound:
		return float64(st.W), nil
	case PropQuality:
		return propQuality(input1, value1, input2, value2, st)
	case PropViscosity:
		return mu()
	case PropThermalConductivity:
		return lam()
	case PropSurfaceTension:
		s, err := SurfaceTension(st.T)
		return float64(s), err
	case PropPrandtlNumber:
		m, err := mu()
		if err != nil {
			return 0, err
		}
		l, err := lam()
		if err != nil {
			return 0, err
		}
		return float64(st.Cp) * 1000 * m / l, nil
	}
	return 0, &InvalidInputError{Name: "output", Reason: propNames}
}

// PropertyText is PropertyOf with names: case free full names (temperature, pressure, enthalpy,
// entropy, volume, density, internal_energy, cp, cv, speed_of_sound, quality, viscosity,
// thermal_conductivity, surface_tension, prandtl) or the letters T, P, H, S, D, U, Q, C, O, A, V,
// L, I. An unknown name is an InvalidInputError named "output", "input1" or "input2".
func PropertyText[T Float](output, input1 string, value1 T, input2 string, value2 T) (float64, error) {
	o, err := propParse(output, "output")
	if err != nil {
		return 0, err
	}
	i1, err := propParse(input1, "input1")
	if err != nil {
		return 0, err
	}
	i2, err := propParse(input2, "input2")
	if err != nil {
		return 0, err
	}
	return PropertyOf(o, i1, value1, i2, value2)
}
