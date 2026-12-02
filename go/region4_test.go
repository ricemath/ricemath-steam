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

func TestSaturationReplay(t *testing.T) {
	replay := func(a, b replayReport) {
		t.Logf("saturation replay: %+v %+v", a, b)
		expect(t, a.Rows == 24 && a.Errors == 7 && b.Rows == 22 && b.Errors == 7, a, b)
	}
	replay(replay1(t, "saturation_pressure", SaturationPressure[float64]), replay1(t, "saturation_temperature", SaturationTemperature[float64]))
	replay(replay1(t, "saturation_pressure", SaturationPressure[float32]), replay1(t, "saturation_temperature", SaturationTemperature[float32]))
}

func TestSaturationRoundTripAndInputChecks(t *testing.T) {
	var outside *OutOfRangeError
	p, _ := SaturationPressure(550.0)
	back, err := SaturationTemperature(p)
	expect(t, err == nil && math.Abs(back-550) <= 1e-8, back, err)
	_, err = SaturationPressure(650.0)
	expect(t, errors.As(err, &outside) && outside.Name == "t", err)
	_, err = SaturationPressure(math.NaN())
	expect(t, errors.Is(err, ErrInvalidInput), err)
}

// slopeReplay follows the Rust replay: bound k*eps*max(|o|,1), eps of the table type.
func slopeReplay[T Float](t *testing.T) replayReport {
	t.Helper()
	funcs := map[string]func(float64) (float64, error){"saturation_pressure_slope": SaturationPressureSlope[float64],
		"saturation_temperature_slope": SaturationTemperatureSlope[float64], "vaporization_enthalpy": VaporizationEnthalpy[float64]}
	var rep replayReport
	for _, r := range dataRows[T](t, "saturation_slope") {
		got, err := funcs[r[0]](number(t, r[1]))
		rep.Rows++
		if r[3] != "-" {
			rep.Errors++
			expect(t, errorMatches(r[3], err), r, err)
			continue
		}
		want := number(t, r[4])
		expect(t, err == nil && math.Abs(got-want) <= number(t, r[6])*epsilon[T]()*math.Max(math.Abs(want), 1), r, got, err)
	}
	return rep
}

func TestSaturationPressureSlopeReplayData(t *testing.T) {
	for _, rep := range []replayReport{slopeReplay[float64](t), slopeReplay[float32](t)} {
		t.Logf("slope replay: %+v", rep)
		expect(t, rep.Rows == 83 && rep.Errors > 0, rep)
	}
}
