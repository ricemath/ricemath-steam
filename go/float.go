package steam

import "math"

// Conversions widen exactly or narrow to nearest, ties to even. math.Sqrt
// is correctly rounded like libm::sqrt; float32 results round after float64
// evaluation. Float has no other math methods. Future math wrappers may use
// algorithms other than libm and must meet the shared fixture tolerances.
func is32[T Float]() bool { return T(1+0x1p-24) == 1 }

func epsilon[T Float]() float64 {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func isFinite[T Float](v T) bool   { return !math.IsNaN(float64(v)) && !math.IsInf(float64(v), 0) }
func check[T Float](name string, input T, lo, hi float64, zeroOK bool, bounds string) (float64, error) {
	v := float64(input)
	bad, reason := v <= 0, "must be finite and greater than 0"
	if zeroOK {
		bad, reason = v < 0, "must be finite and at least 0"
	}
	if !isFinite(input) || bad {
		return 0, &InvalidInputError{Name: name, Reason: reason}
	}
	if v < float64(fromF64[T](lo)) || v > float64(fromF64[T](hi)) {
		return 0, &OutOfRangeError{Name: name, Reason: bounds}
	}
	return v, nil
}

func value[T Float](v float64) (T, error) {
	r := fromF64[T](v)
	if !isFinite(r) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return r, nil
}
