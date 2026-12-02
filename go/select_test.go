package steam

import (
	"math"
	"os"
	"strings"
	"testing"
)

// Given generated tables, when all ten selectors run, then values and error names agree for both types.
func TestRegionStatePhStatePsQualityPhQualityPsThermalCoefficients(t *testing.T) {
	t.Run("f64", selectReplay[float64])
	t.Run("f32", selectReplay[float32])
}

func selectReplay[T Float](t *testing.T) {
	t.Logf("region_of: %+v", replay2(t, "region_of", func(p, temp T) (T, error) { r, err := RegionOf(p, temp); return T(r), err }))
	t.Logf("state_pt: %+v", replay2(t, "state_pt", StatePt[T]))
	t.Logf("saturated_liquid: %+v", replay1(t, "saturated_liquid", SaturatedLiquid[T]))
	t.Logf("saturated_vapor: %+v", replay1(t, "saturated_vapor", SaturatedVapor[T]))
	for _, key := range []string{"state_ph", "thermal_coefficients", "wet_steam"} {
		suffix := ".tsv"
		if is32[T]() {
			suffix = "_f32.tsv"
		}
		data, err := os.ReadFile("../tests/data/" + key + suffix)
		if err != nil {
			t.Fatal(err)
		}
		last := make(map[string][2]float64)
		var report replayReport
		for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
			if strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function") {
				continue
			}
			c := strings.Split(line, "\t")
			cases := [][]string{c}
			if key == "wet_steam" {
				cases = wetRows(c)
			}
			for _, row := range cases {
				report.Rows++
				got, err := selectCase[T](t, row)
				if row[3] != "-" {
					report.Errors++
					if !errorMatches(row[3], err) {
						t.Errorf("%v: %v", row[:4], err)
					}
					continue
				}
				if err != nil {
					t.Fatal(err)
				}
				for i, v := range got {
					j := 4 + 3*i
					bound := number(t, row[j+1]) * number(t, row[j+2]) * epsilon[T]()
					if !(math.Abs(v-number(t, row[j])) <= bound) || (key == "state_ph" && !monotonic(row, v, bound, last)) {
						t.Errorf("%s %v: component %d got %g bound %g", key, row[:3], i, v, bound)
					}
				}
			}
		}
		t.Logf("%s: %+v", key, report)
		count := map[string]int{"state_ph": 642, "thermal_coefficients": 42, "wet_steam": 184}[key]
		if key == "thermal_coefficients" && is32[T]() {
			count = 39
		}
		if report.Rows != count {
			t.Fatalf("%s: rows %d, want %d", key, report.Rows, count)
		}
	}
}

func selectCase[T Float](t *testing.T, c []string) ([]float64, error) {
	p, y := T(number(t, c[1])), T(number(t, c[2]))
	name, field, _ := strings.Cut(c[0], ".")
	if field == "" {
		field = "t"
	}
	cases := map[string]func() ([]float64, error){
		"state_ph": func() ([]float64, error) { z, e := StatePh(p, y); return []float64{stateField(z, field)}, e },
		"state_ps": func() ([]float64, error) { z, e := StatePs(p, y); return []float64{stateField(z, field)}, e },
		"thermal_coefficients_pt": func() ([]float64, error) {
			z, e := ThermalCoefficientsPt(p, y)
			return []float64{float64(z[0]), float64(z[1]), float64(z[2])}, e
		},
		"quality_ph": func() ([]float64, error) { z, e := QualityPh(p, y); return []float64{float64(z)}, e },
		"quality_ps": func() ([]float64, error) { z, e := QualityPs(p, y); return []float64{float64(z)}, e },
		"wet_properties_px": func() ([]float64, error) {
			z, e := WetPropertiesPx(p, y)
			return []float64{float64(z[int(number(t, field))])}, e
		},
	}
	return cases[name]()
}

// wetRows adapts packed cases to the existing oracle/scale/k column convention.
func wetRows(row []string) [][]string {
	var out [][]string
	for _, text := range strings.Split(row[1], ";") {
		c := strings.Split(text, ",")
		if len(c) == 3 {
			out = append(out, []string{row[0] + ".0", c[0], c[1], c[2]})
			continue
		}
		for i := 2; i < len(c); i += 4 {
			arg, field := c[i], ""
			if row[0] == "wet_properties_px" {
				arg, field = c[1], string(rune('0'+(i-2)/4))
			}
			out = append(out, []string{row[0] + "." + field, c[0], arg, "-", c[i+1], c[i+3], c[i+2]})
		}
	}
	return out
}
