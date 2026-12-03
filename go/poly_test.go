package graphinvariants

import (
	"errors"
	"math/big"
	"testing"
)

func bigs(v ...int64) []*big.Int {
	out := make([]*big.Int, len(v))
	for i, x := range v {
		out[i] = big.NewInt(x)
	}
	return out
}

func requireInts(t *testing.T, got, want []*big.Int) {
	t.Helper()
	if !sameExact(got, want) {
		t.Fatalf("got %v, want %v", got, want)
	}
}

// Given integer coefficients, Horner evaluation and normalization preserve exact values.
func TestIntPoly(t *testing.T) {
	p, err := IntPolyFromCoefficients(bigs(0, -2, 3, -1))
	if err != nil {
		t.Fatal(err)
	}
	requireInts(t, p.Coefficients(), bigs(0, -2, 3, -1))
	if p.Degree() != 3 || p.Coefficient(2).Int64() != 3 || p.Coefficient(40).Sign() != 0 {
		t.Fatal(p)
	}
	v, err := p.Evaluate(big.NewInt(3))
	if err != nil || v.Int64() != -6 {
		t.Fatal(v, err)
	}
	z, err := IntPolyFromCoefficients(bigs(0, 0))
	if err != nil || z.Degree() != 0 {
		t.Fatal(z, err)
	}
	requireInts(t, z.Coefficients(), bigs(0))
	c := make([]*big.Int, 33)
	for i := range c {
		c[i] = new(big.Int)
	}
	c[32].SetInt64(1)
	q, err := IntPolyFromCoefficients(c)
	if err != nil || q.Degree() != 32 {
		t.Fatal(q, err)
	}
	if _, err = q.Evaluate(big.NewInt(16)); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	if _, err = IntPolyFromCoefficients(make([]*big.Int, 34)); !errorOK("InvalidInput:c", err) {
		t.Fatal(err)
	}
	c[32].SetInt64(7)
	if q.Coefficient(32).Int64() != 1 {
		t.Fatal("constructor aliases input")
	}
	copied := q.Coefficients()
	copied[32].SetInt64(8)
	v = q.Coefficient(32)
	v.SetInt64(9)
	if q.Coefficient(32).Int64() != 1 {
		t.Fatal("accessor aliases storage")
	}
	var zero IntPoly
	requireInts(t, zero.Coefficients(), bigs(0))
}

func TestIntPolyIntermediateOverflow(t *testing.T) {
	limit := new(big.Int).Sub(new(big.Int).Lsh(big.NewInt(1), 127), big.NewInt(1))
	if _, err := IntPolyFromCoefficients([]*big.Int{new(big.Int).Add(limit, big.NewInt(1))}); !errorOK("InvalidInput:c", err) {
		t.Fatal(err)
	}
	p, _ := IntPolyFromCoefficients([]*big.Int{new(big.Int).Neg(limit), big.NewInt(2)})
	if _, err := p.Evaluate(limit); !errors.Is(err, ErrNoValue) {
		t.Fatal("intermediate multiplication must overflow", err)
	}
}

// Given triangle counts, nested Horner evaluation respects both variable degrees and i128 limits.
func TestTuttePoly(t *testing.T) {
	p, err := TuttePolyFromCoefficients(2, 1, []uint64{0, 1, 1, 0, 1, 0})
	if err != nil {
		t.Fatal(err)
	}
	if p.XDegree() != 2 || p.YDegree() != 1 || p.Coefficient(1, 0) != 1 || p.Coefficient(30, 0) != 0 {
		t.Fatal(p)
	}
	for _, c := range [][3]int64{{1, 1, 3}, {2, 2, 8}} {
		v, err := p.Evaluate(big.NewInt(c[0]), big.NewInt(c[1]))
		if err != nil || v.Int64() != c[2] {
			t.Fatal(v, err)
		}
	}
	u, err := TuttePolyFromCoefficients(1, 0, []uint64{0, 1})
	if err != nil || u.XDegree() != 1 {
		t.Fatal(u, err)
	}
	v, err := u.Evaluate(big.NewInt(5), big.NewInt(7))
	if err != nil || v.Int64() != 5 {
		t.Fatal(v, err)
	}
	for _, c := range []struct {
		dx, dy int
		c      []uint64
	}{{1, 1, []uint64{1}}, {25, 0, make([]uint64, 26)}, {0, 25, nil}, {-1, 0, nil}} {
		if _, err := TuttePolyFromCoefficients(c.dx, c.dy, c.c); !errorOK("InvalidInput:c", err) {
			t.Fatal(err)
		}
	}
	if _, err = p.Evaluate(new(big.Int).Lsh(big.NewInt(1), 126), big.NewInt(2)); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	var z TuttePoly
	if z.XDegree() != 0 || z.YDegree() != 0 {
		t.Fatal(z)
	}
}
