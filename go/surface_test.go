package steam

import (
	"math"
	"testing"
)

func surfaceReplay[T Float](t *testing.T, printed int) {
	t.Helper()
	r := replay1(t, "surface_tension", SurfaceTension[T])
	t.Logf("SurfaceTension: %+v", r)
	expect(t, r.Rows == 19 && r.Errors == 7 && r.TRows == printed, r)
}

func TestSurfaceTensionReplayF64(t *testing.T) { surfaceReplay[float64](t, 2) }
func TestSurfaceTensionReplayF32(t *testing.T) { surfaceReplay[float32](t, 0) }

func TestSurfaceTensionCriticalTemperatureIsPositiveZero(t *testing.T) {
	v64, err := SurfaceTension(647.096)
	expect(t, err == nil && math.Float64bits(v64) == 0, v64, err)
	v32, err := SurfaceTension(float32(647.096))
	expect(t, err == nil && math.Float32bits(v32) == 0, v32, err)
}

func surfaceProperties[T Float](t *testing.T) {
	t.Helper()
	previous, err := SurfaceTension(T(273.15))
	expect(t, err == nil, err)
	for i := 1; i <= 374; i++ {
		temp := 273.15 + (647.0-273.15)*float64(i)/374.0
		sigma, stepErr := SurfaceTension(T(temp))
		expect(t, stepErr == nil && sigma > 0 && sigma < previous, temp, sigma, stepErr)
		previous = sigma
	}
	boiling, err := SurfaceTension(T(373.15))
	expect(t, err == nil && math.Abs(float64(boiling)-0.05891) <= 5e-6, boiling, err)
}

func TestSurfaceTensionDecreasingAndBoilingValueF64(t *testing.T) { surfaceProperties[float64](t) }
func TestSurfaceTensionDecreasingAndBoilingValueF32(t *testing.T) { surfaceProperties[float32](t) }

func surfaceInputs[T Float](t *testing.T) {
	t.Helper()
	for _, temp := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -1, math.Copysign(0, -1), 0} {
		_, err := SurfaceTension(T(temp))
		expect(t, errorMatches("InvalidInput:t", err), temp, err)
	}
	for _, temp := range []float64{1, 273, 647.1} {
		_, err := SurfaceTension(T(temp))
		expect(t, errorMatches("OutOfRange:t", err), temp, err)
	}
	for _, temp := range []float64{273.15, 647.096} {
		_, err := SurfaceTension(T(temp))
		expect(t, err == nil, temp, err)
	}
}

func TestSurfaceTensionInputChecksNameT(t *testing.T) {
	surfaceInputs[float64](t)
	surfaceInputs[float32](t)
	for _, temp := range []float64{
		math.Nextafter(273.15, math.Inf(-1)), math.Nextafter(647.096, math.Inf(1)),
		float64(math.Nextafter32(273.15, float32(math.Inf(-1)))),
		float64(math.Nextafter32(647.096, float32(math.Inf(1)))),
	} {
		_, err := SurfaceTension(temp)
		expect(t, errorMatches("OutOfRange:t", err), temp, err)
	}
	for _, temp := range []float32{
		math.Nextafter32(273.15, float32(math.Inf(-1))),
		math.Nextafter32(647.096, float32(math.Inf(1))),
	} {
		_, err := SurfaceTension(temp)
		expect(t, errorMatches("OutOfRange:t", err), temp, err)
	}
}
