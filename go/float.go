package graphinvariants

// abs is exact, and sqrt uses Go's correctly rounded math.Sqrt: finite f32
// roots also round correctly after conversion back to T. These match libm's
// value bits. Go uses its own algorithms rather than calling libm, evaluating
// float32 inputs in float64; NaN payloads need not match. Integer and float
// conversions follow the Rust trait, including saturation of usize to u32.
import "math"

func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }
func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func fromU32[T Float](v uint32) T  { return fromF64[T](float64(v)) }
func fromUsize[T Float](v uint) T {
	if v > math.MaxUint32 {
		return fromU32[T](math.MaxUint32)
	}
	return fromU32[T](uint32(v))
}
func toF64[T Float](v T) float64 { return float64(v) }
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func isFinite[T Float](x T) bool { return !math.IsInf(float64(x), 0) && !math.IsNaN(float64(x)) }
func checkOut[T any](out []T, n int) error {
	if len(out) < n {
		return &InvalidInputError{Name: "out", Reason: "must hold at least one value per vertex"}
	}
	return nil
}
