package steam

import (
	"math"
	"testing"
)

func TestState(t *testing.T) {
	// Synthetic ideal-gas derivatives give independently simplified identities.
	s, err := fromGibbs[float64](2, 400, 2, 3, gibbs{1, 0.5, -0.25, 2, -1, 0})
	if err != nil {
		t.Fatal(err)
	}
	rt := gasConstant * 400
	want := State[float64]{P: 2, T: 400, Rho: 2000 / rt, V: rt / 2000, U: rt * 5, H: rt * 6, S: gasConstant * 5, Cp: gasConstant * 9, Cv: gasConstant * 8, W: math.Sqrt(1000 * rt * 9 / 8)}
	for _, field := range []string{"p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"} {
		a, b := stateField(s, field), stateField(want, field)
		if math.Abs(a-b) > 4*epsilon[float64]()*math.Abs(b) {
			t.Errorf("%s: %g != %g", field, a, b)
		}
	}
	s32, err := fromGibbs[float32](2, 400, 2, 3, gibbs{1, 0.5, -0.25, 2, -1, 0})
	if err != nil || s32.H != float32(s.H) {
		t.Fatalf("float32 state: %+v %v", s32, err)
	}
	_, err = fromGibbs[float64](2, 400, 2, 3, gibbs{})
	if !errorMatches("NoValue", err) {
		t.Fatalf("nonfinite state: %v", err)
	}
}

func TestStateFloatChecks(t *testing.T) {
	if !is32[float32]() || is32[float64]() || epsilon[float32]() != math.Ldexp(1, -23) || epsilon[float64]() != math.Ldexp(1, -52) {
		t.Fatal("float constants")
	}
	if fromF64[float32](0.1) != float32(0.1) {
		t.Fatal("conversion")
	}
	if _, err := check("t", float32(273.15), 273.15, 300, false, "r"); err != nil {
		t.Fatal(err)
	}
	if _, err := check("rho", 0.0, 0, 10, true, "r"); err != nil {
		t.Fatal(err)
	}
	_, err := check("rho", -1.0, 0, 10, true, "r")
	if !errorMatches("InvalidInput:rho", err) || err.Error() != "invalid input rho: must be finite and at least 0" {
		t.Fatal(err)
	}
	for _, v := range []float64{1e300, math.NaN(), math.Inf(1)} {
		if _, err := value[float32](v); !errorMatches("NoValue", err) {
			t.Fatal(err)
		}
	}
}
