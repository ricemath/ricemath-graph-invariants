package graphinvariants

import "math/big"

// MaxTutteEdges is the maximum edge count, and maximum degree in either variable, 24.
const MaxTutteEdges = 24

// IntPoly represents sum c[k] x^k with dimensionless signed 128-bit integer coefficients.
// Its degree is at most 32; its zero value is the zero polynomial.
// Constructors reject invalid coefficients; evaluation reports NoValueError on overflow.
// big.Int values returned to callers are independent copies.
type IntPoly struct{ coeffs [MaxVertices + 1]big.Int }

func fitsSigned(v *big.Int) bool {
	return v != nil && (v.BitLen() < 128 || (v.Sign() < 0 && v.BitLen() == 128 && v.TrailingZeroBits() == 127))
}
func overflowError() error { return &NoValueError{Reason: "integer arithmetic overflow"} }

// checkedArithmetic keeps the first overflow and checks each operation separately.
// big.Int supplies arithmetic only; every intermediate retains the Rust i128/u128 bound.
type checkedArithmetic struct {
	err      error
	unsigned bool
}

func (c *checkedArithmetic) check(v *big.Int) *big.Int {
	if c.err != nil {
		return new(big.Int)
	}
	valid := fitsSigned(v)
	if c.unsigned {
		valid = v.Sign() >= 0 && v.BitLen() <= 128
	}
	if !valid {
		c.err = overflowError()
		return new(big.Int)
	}
	return v
}
func (c *checkedArithmetic) add(a, b *big.Int) *big.Int { return c.check(new(big.Int).Add(a, b)) }
func (c *checkedArithmetic) mul(a, b *big.Int) *big.Int { return c.check(new(big.Int).Mul(a, b)) }

// IntPolyFromCoefficients constructs sum c[k] x^k in ascending powers (unitless).
// InvalidInputError names c for more than 33 entries, nil entries, or values outside i128.
// Empty input gives zero; trailing zeros do not increase degree. Input is copied.
func IntPolyFromCoefficients(c []*big.Int) (IntPoly, error) {
	var p IntPoly
	if len(c) > MaxVertices+1 {
		return p, &InvalidInputError{Name: "c", Reason: "has more than MAX_VERTICES + 1 values"}
	}
	for i, v := range c {
		if !fitsSigned(v) {
			return IntPoly{}, &InvalidInputError{Name: "c", Reason: "must contain signed 128-bit integers"}
		}
		p.coeffs[i].Set(v)
	}
	return p, nil
}

// Coefficients returns independent unitless coefficients c[0] through c[Degree()], including [0] for zero; no errors.
func (p *IntPoly) Coefficients() []*big.Int {
	out := make([]*big.Int, p.Degree()+1)
	for i := range out {
		out[i] = new(big.Int).Set(&p.coeffs[i])
	}
	return out
}

// Coefficient returns an independent unitless c[k], or zero outside 0..32; no errors.
func (p *IntPoly) Coefficient(k int) *big.Int {
	if k < 0 || k > MaxVertices {
		return new(big.Int)
	}
	return new(big.Int).Set(&p.coeffs[k])
}

// Degree returns the largest exponent with nonzero c[k] (unitless), zero for zero or constants; no errors.
func (p *IntPoly) Degree() int {
	for i := MaxVertices; i > 0; i-- {
		if p.coeffs[i].Sign() != 0 {
			return i
		}
	}
	return 0
}

// Evaluate computes sum c[k] x^k by checked signed 128-bit Horner steps (unitless).
// InvalidInputError names x if nil or outside i128; NoValueError reports any intermediate overflow, before cancellation.
func (p *IntPoly) Evaluate(x *big.Int) (*big.Int, error) {
	if !fitsSigned(x) {
		return nil, &InvalidInputError{Name: "x", Reason: "must be a signed 128-bit integer"}
	}
	c := checkedArithmetic{}
	acc := new(big.Int)
	for i := p.Degree(); i >= 0; i-- {
		acc = c.add(c.mul(acc, x), &p.coeffs[i])
		if c.err != nil {
			return nil, c.err
		}
	}
	return acc, nil
}

// TuttePoly represents T(x,y)=sum c[i][j] x^i y^j, with dimensionless u64 counts.
// Both degrees are at most 24; its zero value is zero. Evaluation uses checked i128 arithmetic.
type TuttePoly struct {
	coeffs [MaxTutteEdges + 1][MaxTutteEdges + 1]uint64
	dx, dy int
}

// TuttePolyFromCoefficients constructs T from row-major counts, y varying fastest (unitless).
// InvalidInputError names c if dx or dy is outside 0..24 or len(c)!=(dx+1)(dy+1).
func TuttePolyFromCoefficients(dx, dy int, c []uint64) (TuttePoly, error) {
	var p TuttePoly
	if dx < 0 || dy < 0 || dx > MaxTutteEdges || dy > MaxTutteEdges || len(c) != (dx+1)*(dy+1) {
		return p, &InvalidInputError{Name: "c", Reason: "does not match the degrees"}
	}
	for k, v := range c {
		i, j := k/(dy+1), k%(dy+1)
		p.coeffs[i][j] = v
		if v != 0 {
			p.dx = max(p.dx, i)
			p.dy = max(p.dy, j)
		}
	}
	return p, nil
}

// Coefficient returns the unitless count of x^i y^j, zero outside the degrees; no errors.
func (p *TuttePoly) Coefficient(i, j int) uint64 {
	if i < 0 || j < 0 || i > MaxTutteEdges || j > MaxTutteEdges {
		return 0
	}
	return p.coeffs[i][j]
}

// XDegree returns the largest x exponent with a nonzero count (unitless), zero for zero; no errors.
func (p *TuttePoly) XDegree() int { return p.dx }

// YDegree returns the largest y exponent with a nonzero count (unitless), zero for zero; no errors.
func (p *TuttePoly) YDegree() int { return p.dy }

// Evaluate computes sum c[i][j] x^i y^j, inner Horner in y, then x (unitless).
// InvalidInputError names x then y if nil or outside i128; NoValueError reports any intermediate i128 overflow.
func (p *TuttePoly) Evaluate(x, y *big.Int) (*big.Int, error) {
	for _, a := range []struct {
		name string
		v    *big.Int
	}{{"x", x}, {"y", y}} {
		if !fitsSigned(a.v) {
			return nil, &InvalidInputError{Name: a.name, Reason: "must be a signed 128-bit integer"}
		}
	}
	c := checkedArithmetic{}
	acc := new(big.Int)
	for i := p.dx; i >= 0; i-- {
		row := new(big.Int)
		for j := p.dy; j >= 0; j-- {
			row = c.add(c.mul(row, y), new(big.Int).SetUint64(p.coeffs[i][j]))
			if c.err != nil {
				return nil, c.err
			}
		}
		acc = c.add(c.mul(acc, x), row)
		if c.err != nil {
			return nil, c.err
		}
	}
	return acc, nil
}
