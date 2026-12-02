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

func TestSaturationReplayF64(t *testing.T) {
	region4Replay[float64](t, [2]replayReport{{Rows: 24, Errors: 7, TRows: 3}, {Rows: 22, Errors: 7, TRows: 3}})
}

func TestSaturationReplayF32(t *testing.T) {
	region4Replay[float32](t, [2]replayReport{{Rows: 24, Errors: 7, TRows: 3}, {Rows: 22, Errors: 7, TRows: 2}})
}

func TestSaturationRoundTripAndInputChecks(t *testing.T) {
	var outside *OutOfRangeError
	var invalid *InvalidInputError
	for _, temp := range []float64{273.16, 373.15, 550, 645} {
		p, _ := SaturationPressure(temp)
		back, err := SaturationTemperature(p)
		expect(t, err == nil && math.Abs(back-temp) <= 1e-11*temp, temp, back, err)
	}
	_, err := SaturationPressure(650.0)
	expect(t, errors.As(err, &outside) && outside.Name == "t", err)
	_, err = SaturationTemperature(float32(-1))
	expect(t, errors.As(err, &invalid) && invalid.Name == "p", err)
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
