package graphinvariants

import (
	"math/big"
	"math/bits"
)

type tutteMulti struct {
	edges  [MaxTutteEdges][2]int
	length int
}

func (g *tutteMulti) without(i int) tutteMulti {
	out := *g
	out.length--
	out.edges[i] = out.edges[out.length]
	return out
}

func (g *tutteMulti) contract(i int) tutteMulti {
	keep, gone := g.edges[i][0], g.edges[i][1]
	out := g.without(i)
	for j := 0; j < out.length; j++ {
		for k := range out.edges[j] {
			if out.edges[j][k] == gone {
				out.edges[j][k] = keep
			}
		}
	}
	return out
}

func (g *tutteMulti) bridge(i int) bool {
	u, v := g.edges[i][0], g.edges[i][1]
	if u == v {
		return false
	}
	seen, frontier := bit(u), bit(u)
	for frontier != 0 {
		x := lowest(frontier)
		frontier &= frontier - 1
		for j := 0; j < g.length; j++ {
			if j == i {
				continue
			}
			a, b := g.edges[j][0], g.edges[j][1]
			y := -1
			if a != b {
				if a == x {
					y = b
				} else if b == x {
					y = a
				}
			}
			if y >= 0 && seen&bit(y) == 0 {
				seen |= bit(y)
				frontier |= bit(y)
			}
		}
	}
	return seen&bit(v) == 0
}

func (g *tutteMulti) reduce() (bridges, loops int) {
	for {
		for i := 0; i < g.length; {
			if g.edges[i][0] == g.edges[i][1] {
				*g = g.without(i)
				loops++
			} else {
				i++
			}
		}
		found := -1
		for i := 0; i < g.length; i++ {
			if g.bridge(i) {
				found = i
				break
			}
		}
		if found < 0 {
			return bridges, loops
		}
		*g = g.contract(found)
		bridges++
	}
}

func tutteAdd(p *TuttePoly, i, j int, c uint64) error {
	if i > MaxTutteEdges || j > MaxTutteEdges {
		return overflowError()
	}
	value, carry := bits.Add64(p.coeffs[i][j], c, 0)
	if carry != 0 {
		return overflowError()
	}
	p.coeffs[i][j] = value
	if c != 0 {
		p.dx = max(p.dx, i)
		p.dy = max(p.dy, j)
	}
	return nil
}

// tutteShiftSum adds both branches before shifting by the removed bridges and loops.
func tutteShiftSum(a, b *TuttePoly, dx, dy int) (TuttePoly, error) {
	var sum, out TuttePoly
	for _, p := range []*TuttePoly{a, b} {
		for i := 0; i <= p.dx; i++ {
			for j := 0; j <= p.dy; j++ {
				if c := p.coeffs[i][j]; c != 0 {
					if e := tutteAdd(&sum, i, j, c); e != nil {
						return out, e
					}
				}
			}
		}
	}
	for i := 0; i <= sum.dx; i++ {
		for j := 0; j <= sum.dy; j++ {
			if c := sum.coeffs[i][j]; c != 0 {
				if e := tutteAdd(&out, i+dx, j+dy, c); e != nil {
					return TuttePoly{}, e
				}
			}
		}
	}
	return out, nil
}

func tutteDeletionContraction(src *tutteMulti) (TuttePoly, error) {
	g := *src
	bridges, loops := g.reduce()
	if g.length == 0 {
		var out TuttePoly
		e := tutteAdd(&out, bridges, loops, 1)
		return out, e
	}
	deletedGraph := g.without(0)
	deleted, e := tutteDeletionContraction(&deletedGraph)
	if e != nil {
		return TuttePoly{}, e
	}
	contractedGraph := g.contract(0)
	contracted, e := tutteDeletionContraction(&contractedGraph)
	if e != nil {
		return TuttePoly{}, e
	}
	return tutteShiftSum(&deleted, &contracted, bridges, loops)
}

// TuttePolynomial returns T(x,y)=sum t[i,j] x^i y^j, in unitless counts.
// It uses exponential deletion-contraction; edgeless graphs give one.
// InvalidInputError names g above 24 edges; NoValueError means exponent or u64 overflow.
func TuttePolynomial(g *Graph) (TuttePoly, error) {
	if g.Size() > MaxTutteEdges {
		return TuttePoly{}, &InvalidInputError{Name: "g", Reason: "must have at most MAX_TUTTE_EDGES edges"}
	}
	var multi tutteMulti
	edges := g.Edges()
	for {
		edge, ok := edges.Next()
		if !ok {
			break
		}
		multi.edges[multi.length] = edge
		multi.length++
	}
	return tutteDeletionContraction(&multi)
}

func tutteExpand(out *IntPoly, offset, power int, scale *big.Int) error {
	c := checkedArithmetic{}
	term := new(big.Int).Set(scale)
	for k := 0; k <= power; k++ {
		value := c.add(&out.coeffs[offset+k], term)
		if c.err != nil {
			return c.err
		}
		out.coeffs[offset+k].Set(value)
		if k < power {
			term = c.mul(term, big.NewInt(-int64(power-k)))
			if c.err != nil {
				return c.err
			}
			term.Quo(term, big.NewInt(int64(k+1)))
		}
	}
	return nil
}

// FlowPolynomial returns F(x)=(-1)^(m-n+c) T(0,1-x), in nowhere-zero flows.
// It uses exponential Tutte recursion and checked i128 binomial expansion.
// InvalidInputError names g above 24 edges; NoValueError means i128 overflow.
func FlowPolynomial(g *Graph) (IntPoly, error) {
	t, e := TuttePolynomial(g)
	if e != nil {
		return IntPoly{}, e
	}
	nullity := g.Size() + ComponentCount(g) - g.Order()
	sign := int64(1)
	if nullity%2 != 0 {
		sign = -1
	}
	var out IntPoly
	for j := 0; j <= t.dy; j++ {
		scale := new(big.Int).Mul(big.NewInt(sign), new(big.Int).SetUint64(t.Coefficient(0, j)))
		if e := tutteExpand(&out, 0, j, scale); e != nil {
			return IntPoly{}, e
		}
	}
	return out, nil
}

// ReliabilityPolynomial returns sum_j (sum_i t[i,j]) p^(n-1)(1-p)^(m-n+1-j),
// the unitless all-terminal connection probability. Disconnected graphs give zero;
// order at most one gives one, after the Tutte edge check. Exponential recursion.
// InvalidInputError names g above 24 edges; NoValueError means i128 overflow.
func ReliabilityPolynomial(g *Graph) (IntPoly, error) {
	t, e := TuttePolynomial(g)
	if e != nil {
		return IntPoly{}, e
	}
	var out IntPoly
	if g.Order() <= 1 {
		out.coeffs[0].SetInt64(1)
	} else if ComponentCount(g) == 1 {
		rank := g.Order() - 1
		nullity := g.Size() - rank
		c := checkedArithmetic{}
		for j := 0; j <= t.dy; j++ {
			sum := new(big.Int)
			for i := 0; i <= t.dx; i++ {
				sum = c.add(sum, new(big.Int).SetUint64(t.Coefficient(i, j)))
			}
			if c.err != nil {
				return IntPoly{}, c.err
			}
			if e := tutteExpand(&out, rank, nullity-j, sum); e != nil {
				return IntPoly{}, e
			}
		}
	}
	return out, nil
}
