package steam

import "errors"

// Sentinels identify the three error categories through errors.Is.
var (
	ErrInvalidInput = errors.New("invalid input")
	ErrOutOfRange   = errors.New("out of range")
	ErrNoValue      = errors.New("no value")
)

// InvalidInputError identifies an invalid argument.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// OutOfRangeError identifies an argument outside the equation range.
type OutOfRangeError struct{ Name, Reason string }

func (e *OutOfRangeError) Error() string { return "out of range " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrOutOfRange.
func (e *OutOfRangeError) Is(target error) bool { return target == ErrOutOfRange }

// NoValueError describes why no finite result exists.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }
