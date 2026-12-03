package graphinvariants

import (
	"math"
	"testing"
)

// Given symmetric matrices, when Jacobi runs, then sorted eigenvalues and slice checks match Rust.
func TestEigenTwoByTwoAndDiagonal(t *testing.T) {
	var a square[float64]
	a[0][0] = 2
	a[1][1] = 2
	a[0][1] = 1
	a[1][0] = 1
	out := []float64{0, 0, 7}
	n, e := symmetricEigenvalues(&a, 2, out)
	requirePort(t, e == nil && n == 2 && closeValue(out[0], 1, 4) && closeValue(out[1], 3, 4) && closeValue(out[2], 7, 0), out, e)
	var d square[float32]
	d[0][0] = 3
	d[1][1] = -1
	d[2][2] = 2
	f := make([]float32, 3)
	n, e = symmetricEigenvalues(&d, 3, f)
	requirePort(t, e == nil && n == 3, f, e)
	for i, v := range []float32{-1, 2, 3} {
		requirePort(t, math.Float32bits(f[i]) == math.Float32bits(v), f)
	}
}

func TestEigenShortOutputAndEmptyMatrix(t *testing.T) {
	var a square[float64]
	a[0][0] = 1
	_, e := symmetricEigenvalues(&a, 1, nil)
	requirePort(t, errorOK("InvalidInput:out", e), e)
	n, e := symmetricEigenvalues(&a, 0, nil)
	requirePort(t, e == nil && n == 0, n, e)
}

func TestEigenTinyOffDiagonalEntry(t *testing.T) {
	var a square[float32]
	a[0][0] = 1
	a[1][1] = 2
	a[0][1] = 1e-38
	a[1][0] = 1e-38
	f := make([]float32, 2)
	n, e := symmetricEigenvalues(&a, 2, f)
	requirePort(t, e == nil && n == 2 && math.Float32bits(f[0]) == math.Float32bits(1) && math.Float32bits(f[1]) == math.Float32bits(2), f, e)
	rotate(&a, 2, 0, 1)
	requirePort(t, closeValue(a[0][0], 1, 0) && closeValue(a[1][1], 2, 0), a)
}
