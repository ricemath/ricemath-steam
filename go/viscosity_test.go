package steam

import (
	"io/fs"
	"math"
	"regexp"
	"strings"
	"testing"
)

func viscosityReplay[T Float](t *testing.T, printed int) {
	t.Helper()
	r := replay2(t, "viscosity", Viscosity[T])
	t.Logf("Viscosity: %+v", r)
	expect(t, r.Rows == 95 && r.Errors == 11 && r.TRows == printed, r)
}

func TestViscosityReplayF64(t *testing.T) { viscosityReplay[float64](t, 11) }
func TestViscosityReplayF32(t *testing.T) { viscosityReplay[float32](t, 0) }

func viscosityDiluteGas[T Float](t *testing.T) {
	t.Helper()
	var previous T
	for _, temp := range []float64{300, 400, 500, 600, 700, 800, 900, 1000, 1100} {
		mu, err := Viscosity(T(0), T(temp))
		expect(t, err == nil && mu > previous, temp, mu, err)
		previous = mu
	}
}

func TestViscosityDiluteGasIncreasesWithTemperature(t *testing.T) {
	viscosityDiluteGas[float64](t)
	viscosityDiluteGas[float32](t)
}

func viscosityGrid[T Float](t *testing.T) {
	t.Helper()
	for _, rho := range []float64{0, 1, 500, 1000} {
		for _, temp := range []float64{300, 600, 900} {
			mu, err := Viscosity(T(rho), T(temp))
			expect(t, err == nil && mu > 0 && isFinite(mu), rho, temp, mu, err)
		}
	}
}

func TestViscosityGridIsPositiveAndFinite(t *testing.T) {
	viscosityGrid[float64](t)
	viscosityGrid[float32](t)
}

func viscosityInputs[T Float](t *testing.T) {
	t.Helper()
	for _, rho := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -1} {
		_, err := Viscosity(T(rho), T(math.NaN()))
		expect(t, errorMatches("InvalidInput:rho", err), rho, err)
	}
	for _, temp := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -1, math.Copysign(0, -1), 0} {
		_, err := Viscosity(T(0), T(temp))
		expect(t, errorMatches("InvalidInput:t", err), temp, err)
	}
	for _, temp := range []float64{1, 273, 1200} {
		_, err := Viscosity(T(0), T(temp))
		expect(t, errorMatches("OutOfRange:t", err), temp, err)
	}
	for _, rho := range []float64{0, math.Copysign(0, -1)} {
		for _, temp := range []float64{273.15, 300, 1173.15} {
			_, err := Viscosity(T(rho), T(temp))
			expect(t, err == nil, rho, temp, err)
		}
	}
}

func TestViscosityInputChecksAndRoundedBounds(t *testing.T) {
	viscosityInputs[float64](t)
	viscosityInputs[float32](t)
	_, err := Viscosity(math.MaxFloat64, 300.0)
	expect(t, errorMatches("NoValue", err), err)
	for _, temp := range []float64{math.Nextafter(273.15, math.Inf(-1)), math.Nextafter(1173.15, math.Inf(1))} {
		_, err := Viscosity(0.0, temp)
		expect(t, errorMatches("OutOfRange:t", err), temp, err)
	}
	for _, temp := range []float32{
		math.Nextafter32(273.15, float32(math.Inf(-1))),
		math.Nextafter32(1173.15, float32(math.Inf(1))),
	} {
		_, err := Viscosity(float32(0), temp)
		expect(t, errorMatches("OutOfRange:t", err), temp, err)
	}
}

// pendingGo lists the full name of each Rust function of the uncertain numbers that Go does not
// have yet. The Go row for uncertain numbers empties it. The test fails for a Rust function that
// is missing in Go and not listed, and for a listed name that has a Go function or is not in Rust.
var pendingGo = map[string]bool{
	"b23_pressure_u": true, "b23_pressure_propagate": true,
	"b23_temperature_u": true, "b23_temperature_propagate": true,
	"surface_tension_u": true, "surface_tension_propagate": true,
	"viscosity_u": true, "viscosity_propagate": true,
	"region5_thermal_coefficients_u": true, "region5_thermal_coefficients_propagate": true,
	"state_pt_u": true, "state_pt_propagate": true,
	"state_ph_u": true, "state_ph_propagate": true, "state_ps_u": true, "state_ps_propagate": true,
	"saturated_liquid_u": true, "saturated_liquid_propagate": true,
	"saturated_vapor_u": true, "saturated_vapor_propagate": true,
	"thermal_coefficients_pt_u": true, "thermal_coefficients_pt_propagate": true,
	"region5_ph_u": true, "region5_ph_propagate": true,
	"region5_ps_u": true, "region5_ps_propagate": true,
	"quality_ph_u": true, "quality_ph_propagate": true, "quality_ps_u": true, "quality_ps_propagate": true,
	"wet_properties_px_u": true, "wet_properties_px_propagate": true,
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"thermal_conductivity": ThermalConductivity[float64], "thermal_conductivity_rho_t": ThermalConductivityRhoT[float64],
		"region2_metastable": Region2Metastable[float64], "dielectric_constant": DielectricConstant[float64], "refractive_index": RefractiveIndex[float64],
		"b23_pressure": B23Pressure[float64], "b23_temperature": B23Temperature[float64],
		"thermal_conductivity_background": ThermalConductivityBackground[float64],
		"region1":                         Region1[float64], "region2": Region2[float64], "region3": Region3[float64],
		"region3_pt": Region3Pt[float64], "saturated_liquid_region3": SaturatedLiquidRegion3[float64],
		"saturated_vapor_region3": SaturatedVaporRegion3[float64],
		"saturation_pressure":     SaturationPressure[float64], "saturation_temperature": SaturationTemperature[float64],
		"saturation_pressure_slope":    SaturationPressureSlope[float64],
		"saturation_temperature_slope": SaturationTemperatureSlope[float64],
		"vaporization_enthalpy":        VaporizationEnthalpy[float64],
		"region5":                      Region5[float64], "region5_ph": Region5Ph[float64], "region5_ps": Region5Ps[float64],
		"region5_thermal_coefficients": Region5ThermalCoefficients[float64],
		"region_of":                    RegionOf[float64], "state_pt": StatePt[float64],
		"saturated_liquid": SaturatedLiquid[float64], "saturated_vapor": SaturatedVapor[float64],
		"state_ph": StatePh[float64], "state_ps": StatePs[float64],
		"thermal_coefficients_pt": ThermalCoefficientsPt[float64],
		"quality_ph":              QualityPh[float64], "quality_ps": QualityPs[float64], "wet_properties_px": WetPropertiesPx[float64],
		"surface_tension": SurfaceTension[float64], "viscosity": Viscosity[float64],
	}
	declaration := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)\b`)
	seen := make(map[string]bool, len(ports))
	pending := make(map[string]bool, len(pendingGo))
	for _, module := range []string{"b23", "conductivity_critical", "region2_metastable", "dielectric", "refractive", "conductivity", "region1", "region2", "region3", "region4", "region5", "select", "steam_u", "steam_u/inverse", "steam_u/wet", "surface", "viscosity"} {
		source, err := fs.ReadFile(repoDir(t, "src"), module+".rs")
		expect(t, err == nil, module, err)
		production, _, _ := strings.Cut(string(source), "#[cfg(test)]")
		functions := declaration.FindAllStringSubmatch(production, -1)
		expect(t, len(functions) > 0, "no public functions in", module)
		for _, match := range functions {
			name := match[1]
			if pendingGo[name] {
				expect(t, ports[name] == nil, "pendingGo name has a Go function", name)
				pending[name] = true
				seen[name] = true
				continue
			}
			expect(t, !seen[name], "duplicate Rust function", name)
			seen[name] = true
			expect(t, ports[name] != nil, "missing Go function", name)
		}
	}
	expect(t, len(seen) == 35+len(pendingGo) && len(ports) == 35, len(seen), len(ports))
	for name := range ports {
		expect(t, seen[name], "Go function has no Rust function", name)
	}
	for name := range pendingGo {
		expect(t, pending[name], "pendingGo name is no longer in Rust", name)
	}
}
