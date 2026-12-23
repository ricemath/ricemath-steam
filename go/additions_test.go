package steam

import (
	"math"
	"os"
	"strings"
	"testing"

	"ricemath.com/steam/internal/fixture"
)

// Given generated reference rows, when the additions run, then their values and named errors match Rust's bounds.
func TestAdditionsReferenceFiles(t *testing.T) {
	for _, name := range []string{"conductivity_critical.tsv", "region2_metastable.tsv", "region2_metastable_f32.tsv"} {
		if _, err := os.Stat("../tests/data/" + name); os.IsNotExist(err) && os.Getenv("RICEMATH_REPO_TESTS") == "" {
			t.Skip("reference files belong to the repository")
		}
		table, err := fixture.Read("../tests/data/" + name)
		if err != nil {
			t.Fatal(err)
		}
		for _, row := range table.Rows {
			a, b := number(t, row[1]), number(t, row[2])
			var got float64
			switch row[0] {
			case "thermal_conductivity":
				got, err = ThermalConductivity(a, b)
			case "thermal_conductivity_rho_t":
				got, err = ThermalConductivityRhoT(a, b)
			default:
				_, field, _ := strings.Cut(row[0], ".")
				if strings.Contains(name, "f32") {
					var s State[float32]
					s, err = Region2Metastable(float32(a), float32(b))
					if err == nil {
						got = stateField(s, field)
					}
				} else {
					var s State[float64]
					s, err = Region2Metastable(a, b)
					if err == nil {
						got = stateField(s, field)
					}
				}
			}
			if row[3] != "-" {
				expect(t, errorMatches(row[3], err), row, err)
				continue
			}
			expect(t, err == nil, row, err)
			want := number(t, row[4])
			bound := number(t, row[5]) * math.Abs(want)
			if table.Col("k") >= 0 {
				eps := math.Nextafter(1, 2) - 1
				if strings.Contains(name, "f32") {
					eps = float64(math.Nextafter32(1, 2) - 1)
				}
				bound = number(t, row[5]) * number(t, row[6]) * eps
			}
			expect(t, math.Abs(got-want) <= bound, row, got, bound)
		}
	}
}

// Given release verification points and invalid inputs, when the optical functions run, then Rust's tolerances and errors hold.
func TestAdditionsOpticalAndErrors(t *testing.T) {
	d, err := DielectricConstant(300., 55.31735*18.015268)
	expect(t, err == nil && math.Abs(d-77.74735) <= 3e-5, d, err)
	r, err := RefractiveIndex(273.15, 999.84, 0.589)
	expect(t, err == nil && math.Abs(r-1.334344) <= 2e-5, r, err)
	_, err = DielectricConstant(237., 0.)
	expect(t, errorMatches("OutOfRange:t", err), err)
	_, err = RefractiveIndex(300., 1., math.NaN())
	expect(t, errorMatches("InvalidInput:wavelength", err), err)
	for _, f := range []func(float64, float64) (float64, error){ThermalConductivity[float64], ThermalConductivityRhoT[float64], DielectricConstant[float64]} {
		_, err = f(math.NaN(), 300)
		expect(t, err != nil, err)
	}
	a, err := DielectricConstant(float32(300), float32(997))
	b, err64 := DielectricConstant(300., 997.)
	expect(t, err == nil && err64 == nil && a == float32(b), a, b)
	c, err := RefractiveIndex(float32(300), float32(997), float32(0.589))
	e, err64 := RefractiveIndex(300., 997., float64(float32(0.589)))
	expect(t, err == nil && err64 == nil && c == float32(e), c, e)
}
