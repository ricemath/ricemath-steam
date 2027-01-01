//go:build cgo && ricemath_capi

package steamcgo

import (
	"math"
	"os"
	"strings"
	"testing"
)

func bitsEqual(a, b float64) bool { return math.Float64bits(a) == math.Float64bits(b) }

// Scenario: good rows agree and the bad row is marked (bad row first and last).
func TestBulkGoodRowsAgreeAndBadRowIsMarked(t *testing.T) {
	temps := []float64{-1, 300, 400, 450, 500, 700}
	r, err := Bulk("saturation_pressure", temps)
	if err != nil {
		t.Fatal(err)
	}
	for i, x := range temps {
		want, perr := SaturationPressure(x)
		if perr != nil {
			if r.Status[i] == 0 || !math.IsNaN(r.Outputs[0][i]) {
				t.Fatalf("row %d: bad row not marked: %d %v", i, r.Status[i], r.Outputs[0][i])
			}
			continue
		}
		if r.Status[i] != 0 || !bitsEqual(r.Outputs[0][i], want) {
			t.Fatalf("row %d: %v (%d), plain %v", i, r.Outputs[0][i], r.Status[i], want)
		}
	}
	if r.Status[0] != 1 || r.Status[5] != 2 {
		t.Fatalf("codes %v, want 1 first and 2 last", r.Status)
	}
}

// Scenario: one Go library call for 1000 rows.
func TestBulkOneCallForThousandRows(t *testing.T) {
	temps := make([]float64, 1000)
	for i := range temps {
		temps[i] = 280 + 0.3*float64(i)
	}
	before := BulkCalls()
	r, err := Bulk("saturation_pressure", temps)
	if err != nil {
		t.Fatal(err)
	}
	if got := BulkCalls() - before; got != 1 {
		t.Fatalf("%d calls into the C library, want 1", got)
	}
	want, _ := SaturationPressure(temps[777])
	if len(r.Status) != 1000 || !bitsEqual(r.Outputs[0][777], want) {
		t.Fatal("row 777 differs from the plain call")
	}
}

// Scenario: a constant input applies to each row.
func TestBulkConstantInput(t *testing.T) {
	rho := []float64{900, 950, 1000}
	r, err := Bulk("viscosity", rho, []float64{400})
	if err != nil {
		t.Fatal(err)
	}
	for i, x := range rho {
		want, _ := Viscosity(x, 400)
		if !bitsEqual(r.Outputs[0][i], want) {
			t.Fatalf("row %d differs from the plain call", i)
		}
	}
	s, err := Bulk("viscosity", []float64{1000}, []float64{400, 500})
	want, _ := Viscosity(1000, 500)
	if err != nil || !bitsEqual(s.Outputs[0][1], want) {
		t.Fatal("constant first input differs from the plain call")
	}
}

// Scenario: edge lengths follow the C rule.
func TestBulkEdgeLengths(t *testing.T) {
	e, err := Bulk("saturation_pressure", []float64{})
	if err != nil || len(e.Status) != 0 || len(e.Outputs[0]) != 0 {
		t.Fatalf("empty column: %v %v", e, err)
	}
	one, err := Bulk("saturation_pressure", []float64{300})
	want, _ := SaturationPressure(300)
	if err != nil || len(one.Status) != 1 || !bitsEqual(one.Outputs[0][0], want) {
		t.Fatalf("one row: %v %v", one, err)
	}
	st, err := Bulk("saturated_liquid", []float64{300, 400})
	liquid, _ := SaturatedLiquid(400)
	if err != nil || len(st.Outputs) != 10 || !bitsEqual(st.Outputs[1][1], liquid.T) {
		t.Fatalf("state columns: %v", err)
	}
	if _, err := Bulk("viscosity", []float64{900, 950, 1000}, []float64{400, 500}); err == nil {
		t.Fatal("lengths 3 and 2 must be refused")
	}
	if _, err := Bulk("viscosity", []float64{}, []float64{400, 500}); err == nil {
		t.Fatal("lengths 0 and 2 must be refused")
	}
	if _, err := Bulk("no_such_function", []float64{1}); err == nil {
		t.Fatal("an unknown name must be refused")
	}
	if _, err := Bulk("viscosity", []float64{1}); err == nil {
		t.Fatal("a wrong number of columns must be refused")
	}
}

// Given the registry, when counted through C, then every registered id is included.
func TestFunctionCount(t *testing.T) {
	registry, err := os.ReadFile("../../src/bulk.rs")
	if err != nil {
		t.Fatal(err)
	}
	want := strings.Count(string(registry), "        id: ")
	if got := FunctionCount(); got != want {
		t.Fatalf("count %d, want %d", got, want)
	}
}
