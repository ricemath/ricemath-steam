package steam

import (
	"math"
	"strings"
	"testing"

	"ricemath.com/steam/internal/fixture"
)

// uncertainStateRows calls the state functions of the reference rows; found is false for other names.
func uncertainStateRows(name string, x, z []float64) (out []Propagated[float64], found bool) {
	state := func(s UncertainState[float64], err error) ([]Propagated[float64], bool) {
		if err != nil {
			return []Propagated[float64]{{Err: err}}, true
		}
		f := s.Fields()
		return f[:], true
	}
	switch name {
	case "region1":
		return state(Region1Propagate(x, z, nil))
	case "region2":
		return state(Region2Propagate(x, z, nil))
	case "region5":
		return state(Region5Propagate(x, z, nil))
	case "region3":
		return state(Region3Propagate(x, z, nil))
	case "region3_pt":
		return state(Region3PtPropagate(x, z, nil))
	case "saturated_liquid_region3":
		return state(SaturatedLiquidRegion3Propagate(x, z[:1], nil))
	case "saturated_vapor_region3":
		return state(SaturatedVaporRegion3Propagate(x, z[:1], nil))
	case "region2_metastable":
		return state(Region2MetastablePropagate(x, z, nil))
	case "region5_ph":
		return state(Region5PhPropagate(x, z, nil))
	case "region5_ps":
		return state(Region5PsPropagate(x, z, nil))
	}
	return uncertainStateRows2(name, x, z)
}

// rowsOf is the outputs of a call, or one failed output when the call failed.
func rowsOf(r []Propagated[float64], err error) []Propagated[float64] {
	if err != nil {
		return []Propagated[float64]{{Err: err}}
	}
	return r
}

// uncertainStateRows2 calls the state functions of the second half of the missing list.
func uncertainStateRows2(name string, x, z []float64) (out []Propagated[float64], found bool) {
	state := func(s UncertainState[float64], err error) ([]Propagated[float64], bool) {
		if err != nil {
			return []Propagated[float64]{{Err: err}}, true
		}
		f := s.Fields()
		return f[:], true
	}
	switch name {
	case "state_pt":
		return state(StatePtPropagate(x, z, nil))
	case "state_ph":
		return state(StatePhPropagate(x, z, nil))
	case "state_ps":
		return state(StatePsPropagate(x, z, nil))
	case "saturated_liquid":
		return state(SaturatedLiquidPropagate(x, z, nil))
	case "saturated_vapor":
		return state(SaturatedVaporPropagate(x, z, nil))
	case "thermal_coefficients_pt":
		r, err := ThermalCoefficientsPtPropagate(x, z, nil)
		return rowsOf(r[:], err), true
	case "wet_properties_px":
		r, err := WetPropertiesPxPropagate(x, z, nil)
		return rowsOf(r[:], err), true
	case "quality_ph":
		r, err := QualityPhPropagate(x, z, nil)
		return rowsOf([]Propagated[float64]{r}, err), true
	case "quality_ps":
		r, err := QualityPsPropagate(x, z, nil)
		return rowsOf([]Propagated[float64]{r}, err), true
	}
	return nil, false
}

// uncertainReference calls the Go function of one row of tests/data/uncertain_reference.tsv.
// The rows of the select, region3 and region2_metastable functions have no Go function: ok is false.
func uncertainReference(name string, x []float64) (out []Propagated[float64], ok bool) {
	z := make([]float64, len(x))
	one := func(p Propagated[float64], err error) ([]Propagated[float64], bool) {
		if err != nil {
			return []Propagated[float64]{{Err: err}}, true
		}
		return []Propagated[float64]{p}, true
	}
	if got, found := uncertainStateRows(name, x, z); found {
		return got, true
	}
	switch name {
	case "saturation_pressure":
		return one(SaturationPressurePropagate(x, z, nil))
	case "saturation_pressure_slope":
		return one(SaturationPressureSlopePropagate(x, z, nil))
	case "saturation_temperature":
		return one(SaturationTemperaturePropagate(x, z, nil))
	case "saturation_temperature_slope":
		return one(SaturationTemperatureSlopePropagate(x, z, nil))
	case "vaporization_enthalpy":
		return one(VaporizationEnthalpyPropagate(x, z, nil))
	case "surface_tension":
		return one(SurfaceTensionPropagate(x, z, nil))
	case "viscosity":
		return one(ViscosityPropagate(x, z, nil))
	case "dielectric_constant":
		return one(DielectricConstantPropagate(x, z, nil))
	case "refractive_index":
		return one(RefractiveIndexPropagate(x, z, nil))
	case "conductivity_background":
		return one(ThermalConductivityBackgroundPropagate(x, z, nil))
	}
	return nil, false
}

// refNear is relative 1e-9 with a floor of 1e-14 of the row scale, as in the Rust replay.
func refNear(a, b, scale float64) bool {
	return math.Abs(a-b) <= 1e-9*math.Max(math.Abs(a), math.Abs(b))+1e-14*(1+math.Abs(scale))
}

func TestUncertainReferenceReplay(t *testing.T) {
	data := repoFile(t, "tests/data/uncertain_reference.tsv")
	rows, skipped := 0, 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		cells := strings.Split(line, "\t")
		x, err := fixture.Floats(cells[1], ",")
		if err != nil {
			t.Fatalf("%s: %v", line, err)
		}
		k := int(number(t, cells[2]))
		want := make([]float64, 0, len(cells)-3)
		for _, c := range cells[3:] {
			want = append(want, number(t, c))
		}
		got, ok := uncertainReference(cells[0], x)
		if !ok {
			skipped++
			continue
		}
		if got[k].Err != nil {
			t.Fatalf("%s: unavailable: %v", line, got[k].Err)
		}
		if !refNear(got[k].Output.Value, want[0], 0) {
			t.Errorf("%s: value %v", line, got[k].Output.Value)
		}
		if len(got[k].Gradient) != len(want)-1 {
			t.Fatalf("%s: gradient length %d", line, len(got[k].Gradient))
		}
		for i, g := range got[k].Gradient {
			if !refNear(g, want[1+i], got[k].Output.Value) {
				t.Errorf("%s: gradient %d is %v, want %v", line, i, g, want[1+i])
			}
		}
		rows++
	}
	if rows < 300 || skipped == 0 {
		t.Fatalf("replayed %d rows, skipped %d", rows, skipped)
	}
	t.Logf("replayed %d rows, skipped %d (no Go function)", rows, skipped)
}

func TestDocsGoUncertaintySectionFollowsPlainExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	plain := strings.Index(doc, "## Example")
	section := strings.Index(doc, "## Uncertainty")
	if plain < 0 || section < plain {
		t.Fatalf("section order: example %d, uncertainty %d", plain, section)
	}
	if strings.Contains(strings.ToLower(doc[:section]), "uncertain") {
		t.Errorf("the text before the uncertainty section mentions uncertainty")
	}
	for _, want := range []string{"plain calls above do not change", "steam.B23Pressure(", "steam.B23PressureU("} {
		if !strings.Contains(doc[section:], want) {
			t.Errorf("uncertainty section lacks %q", want)
		}
	}
}
