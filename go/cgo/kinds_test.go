//go:build cgo

package graphinvariantscgo

import (
	"errors"
	"reflect"
	"testing"

	pure "github.com/ricemath/ricemath-graph-invariants-rust/go"
)

// injectedCall runs call with a test-only C stand-in that writes reason into the
// caller-owned detail (reason at byte 80; statusError reads no detail code) and returns code.
func injectedCall(code int32, reason string) (int, error) {
	run := reflect.ValueOf(call[int, int])
	stand := reflect.MakeFunc(run.Type().In(0), func(args []reflect.Value) []reflect.Value {
		detail := (*[208]byte)(args[1].UnsafePointer())
		clear(detail[:])
		copy(detail[80:207], reason)
		return []reflect.Value{reflect.ValueOf(code).Convert(run.Type().In(0).Out(0))}
	})
	convert := func(v *int) (int, error) { return *v, nil }
	out := run.Call([]reflect.Value{stand, reflect.ValueOf(convert), reflect.ValueOf("g")})
	err, _ := out[1].Interface().(error) //nolint:errcheck // a nil interface yields no error
	return int(out[0].Int()), err
}

func TestInjectedKinds(t *testing.T) {
	cases := []struct {
		code int32
		want string
	}{
		{4, "panic (status 4): : injected"},
		{4 + 256, "panic (status 260): g: injected"},
		{5, "unknown_error (status 5): : injected"},
		{5 + 256, "unknown_error (status 261): g: injected"},
		{100, "unknown (status 100): : injected"},
		{100 + 256, "unknown (status 356): g: injected"},
	}
	for _, c := range cases {
		value, err := injectedCall(c.code, "injected")
		if err == nil || err.Error() != c.want || value != 0 {
			t.Fatalf("code %d: got %d, %v; want %q", c.code, value, err, c.want)
		}
		var invalid *pure.InvalidInputError
		var none *pure.NoValueError
		if errors.As(err, &invalid) || errors.As(err, &none) {
			t.Fatalf("code %d mapped to a core error type: %T", c.code, err)
		}
	}
	if value, err := injectedCall(0, ""); err != nil || value != 0 {
		t.Fatalf("code 0: got %d, %v", value, err)
	}
}
