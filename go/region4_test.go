package steam

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-steam-rust/go/internal/fixture"
)

// dataRows reads the rows of a table of tests/data for the type (name_f32 for float32).
func dataRows[T Float](t *testing.T, name string) [][]string {
	t.Helper()
	if is32[T]() {
		name += "_f32"
	}
	table, err := fixture.Read("../tests/data/" + name + ".tsv")
	expect(t, err == nil, "fixture", name, err)
	return table.Rows
}

func region4Replay[T Float](t *testing.T, want [2]replayReport) {
	t.Helper()
	got := [2]replayReport{replay1(t, "saturation_pressure", SaturationPressure[T]), replay1(t, "saturation_temperature", SaturationTemperature[T])}
	for i := range got {
		t.Logf("saturation replay %d: %+v", i, got[i])
		got[i].Worst = 0
		expect(t, got[i] == want[i], "counts", i, got[i], want[i])
	}
}

func TestSaturationPressureTemperatureReplayF64(t *testing.T) {
	region4Replay[float64](t, [2]replayReport{{Rows: 24, Errors: 7, TRows: 3}, {Rows: 22, Errors: 7, TRows: 3}})
}

func TestSaturationPressureTemperatureReplayF32(t *testing.T) {
	region4Replay[float32](t, [2]replayReport{{Rows: 24, Errors: 7, TRows: 3}, {Rows: 22, Errors: 7, TRows: 2}})
}

func TestSaturationPressureTemperatureRoundTrip(t *testing.T) {
	for _, temp := range []float64{273.16, 300, 373.15, 450, 550, 620, 645} {
		p, err := SaturationPressure(temp)
		expect(t, err == nil, temp, err)
		back, err := SaturationTemperature(p)
		expect(t, err == nil && math.Abs(back-temp) <= 1e-11*temp, temp, back, err)
	}
}

func TestSaturationPressureCriticalPoint(t *testing.T) {
	p, err := SaturationPressure(647.096)
	expect(t, err == nil && math.Abs(p-22.064) < 1e-4, p, err)
	temp, err := SaturationTemperature(22.064)
	expect(t, err == nil && math.Abs(temp-647.096) < 1e-3, temp, err)
}

func TestSaturationPressureInputChecks(t *testing.T) {
	var outside *OutOfRangeError
	var invalid *InvalidInputError
	_, err := SaturationPressure(650.0)
	expect(t, errors.As(err, &outside) && outside.Name == "t", err)
	_, err = SaturationTemperature(float32(-1))
	expect(t, errors.As(err, &invalid) && invalid.Name == "p", err)
	_, err = SaturationTemperature(23.0)
	expect(t, errors.As(err, &outside) && outside.Name == "p", err)
	_, err = SaturationPressure(math.NaN())
	expect(t, errors.Is(err, ErrInvalidInput), err)
}

// slopeReplay follows the Rust replay: the three functions run in float64, the
// bound is k*eps*max(|o|,1) with the epsilon of the table type.
func slopeReplay[T Float](t *testing.T) replayReport {
	t.Helper()
	funcs := map[string]func(float64) (float64, error){
		"saturation_pressure_slope":    SaturationPressureSlope[float64],
		"saturation_temperature_slope": SaturationTemperatureSlope[float64],
		"vaporization_enthalpy":        VaporizationEnthalpy[float64],
	}
	var rep replayReport
	for _, r := range dataRows[T](t, "saturation_slope") {
		f, ok := funcs[r[0]]
		expect(t, ok, "unknown key", r[0])
		got, err := f(number(t, r[1]))
		rep.Rows++
		if r[3] != "-" {
			rep.Errors++
			expect(t, errorMatches(r[3], err), r, err)
			continue
		}
		want := number(t, r[4])
		bound := number(t, r[6]) * epsilon[T]() * math.Max(math.Abs(want), 1)
		expect(t, err == nil && math.Abs(got-want) <= bound, r, got, err)
	}
	return rep
}

func TestSaturationPressureSlopeReplayData(t *testing.T) {
	for _, rep := range []replayReport{slopeReplay[float64](t), slopeReplay[float32](t)} {
		t.Logf("slope replay: %+v", rep)
		expect(t, rep.Rows == 83 && rep.Errors > 0, rep)
	}
}

func TestSaturationPressureSlopeRelationsAndErrors(t *testing.T) {
	previousDp, previousH := 0.0, math.Inf(1)
	for _, temp := range []float64{280, 300, 373.15, 450, 500, 550, 600, 623.15} {
		dp, err1 := SaturationPressureSlope(temp)
		p, err2 := SaturationPressure(temp)
		inv, err3 := SaturationTemperatureSlope(p)
		h, err4 := VaporizationEnthalpy(temp)
		expect(t, err1 == nil && err2 == nil && err3 == nil && err4 == nil, temp, err1, err2, err3, err4)
		expect(t, math.Abs(dp*inv-1) < 1e-10, temp, dp, inv)
		expect(t, dp > previousDp && h < previousH, temp, dp, h)
		previousDp, previousH = dp, h
		vapor, err1 := Region2(p, temp)
		liquid, err2 := Region1(p, temp)
		expect(t, err1 == nil && err2 == nil, err1, err2)
		ratio := h / (temp * (dp * (vapor.V - liquid.V)))
		expect(t, ratio > 100, temp, ratio)
	}
	_, err := SaturationPressureSlope(250.0)
	expect(t, errors.Is(err, ErrOutOfRange), err)
	_, err = SaturationTemperatureSlope(30.0)
	expect(t, errors.Is(err, ErrOutOfRange), err)
	_, err = VaporizationEnthalpy(650.0)
	expect(t, errors.Is(err, ErrOutOfRange), err)
	_, err = SaturationTemperature(0.1)
	expect(t, err == nil, err)
}
