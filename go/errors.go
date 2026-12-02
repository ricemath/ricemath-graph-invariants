package graphinvariants

import "errors"

// ErrInvalidInput identifies an invalid argument.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies a result that does not exist or cannot be represented.
var ErrNoValue = errors.New("no value")

// InvalidInputError gives the argument name and the reason it is invalid.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError gives the reason a valid input has no result.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }
