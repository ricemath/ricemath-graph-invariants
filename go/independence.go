package graphinvariants

import (
	"math/big"
	"math/bits"
)

// MaxDominationVertices is the largest accepted domination polynomial order, 24 vertices.
const MaxDominationVertices = 24

func independentPolynomialOn(g *Graph, set uint32) IntPoly {
	var out IntPoly
	if set == 0 {
		out.coeffs[0].SetInt64(1)
		return out
	}
	v := lowest(set)
	rest := set &^ bit(v)
	far := set &^ (bit(v) | g.Neighbors(v))
	a := independentPolynomialOn(g, rest)
	b := a
	if far != rest {
		b = independentPolynomialOn(g, far)
	}
	for k := 0; k <= min(MaxVertices, max(a.Degree(), b.Degree()+1)); k++ {
		out.coeffs[k].Set(&a.coeffs[k])
		if k > 0 {
			out.coeffs[k].Add(&out.coeffs[k], &b.coeffs[k-1])
		}
	}
	return out
}

// IndependencePolynomial returns I(G,x)=sum i[k] x^k, counting independent vertex sets.
// Coefficients are unitless i128 counts; I(empty,x)=1. No errors; exponential time.
func IndependencePolynomial(g *Graph) IntPoly { return independentPolynomialOn(g, g.VertexSet()) }

// CliquePolynomial returns sum c[k] x^k, counting cliques by vertex count.
// Unitless i128 coefficients equal I(complement(G),x). No errors; exponential time.
func CliquePolynomial(g *Graph) IntPoly { c := g.Complement(); return IndependencePolynomial(&c) }

// IndependenceNumber returns degree(I(G,x)), the largest independent set size in vertices.
// No vertices gives zero; no errors. Computing the polynomial takes exponential time.
func IndependenceNumber(g *Graph) int {
	p := IndependencePolynomial(g)
	return p.Degree()
}

// CliqueNumber returns degree(C(G,x)), the largest clique size in vertices.
// No vertices gives zero; no errors. Computing the polynomial takes exponential time.
func CliqueNumber(g *Graph) int {
	p := CliquePolynomial(g)
	return p.Degree()
}

func dominationTerms(g *Graph, remaining, covered uint32, sign int64, terms *[MaxDominationVertices + 1]big.Int, c *checkedArithmetic) {
	if remaining == 0 {
		free := g.n - bits.OnesCount32(covered)
		terms[free].Set(c.add(&terms[free], big.NewInt(sign)))
	} else if covered != g.VertexSet() {
		v := lowest(remaining)
		rest := remaining &^ bit(v)
		dominationTerms(g, rest, covered, sign, terms, c)
		if c.err != nil {
			return
		}
		dominationTerms(g, rest, covered|bit(v)|g.Neighbors(v), -sign, terms, c)
	}
}

// DominationPolynomial returns D(G,x)=sum_{N[S]=V} x^|S|, in unitless i128 counts.
// No vertices gives 1. InvalidInputError names g above 24 vertices, before computation;
// NoValueError reports checked i128 overflow. Inclusion-exclusion costs O(2^n+n^2).
func DominationPolynomial(g *Graph) (IntPoly, error) {
	var out IntPoly
	if g.n > MaxDominationVertices {
		return out, &InvalidInputError{Name: "g", Reason: "order exceeds MAX_DOMINATION_VERTICES"}
	}
	var terms [MaxDominationVertices + 1]big.Int
	c := checkedArithmetic{}
	dominationTerms(g, g.VertexSet(), 0, 1, &terms, &c)
	if c.err != nil {
		return IntPoly{}, c.err
	}
	for m := 0; m <= g.n; m++ {
		choose := big.NewInt(1)
		for k := 0; k <= m; k++ {
			value := c.mul(&terms[m], choose)
			out.coeffs[k].Set(c.add(&out.coeffs[k], value))
			choose = c.mul(choose, big.NewInt(int64(m-k)))
			if c.err != nil {
				return IntPoly{}, c.err
			}
			choose.Quo(choose, big.NewInt(int64(k+1)))
		}
	}
	return out, nil
}

// DominationNumber returns min{k:D(G,x)[k]>0}, in vertices; no vertices gives zero.
// InvalidInputError names g above 24 vertices; NoValueError reports i128 overflow.
func DominationNumber(g *Graph) (int, error) {
	p, e := DominationPolynomial(g)
	if e != nil {
		return 0, e
	}
	for k := range p.coeffs {
		if p.coeffs[k].Sign() > 0 {
			return k, nil
		}
	}
	return 0, nil
}

func independentDominatingOn(g *Graph, available, undominated uint32) int {
	if undominated == 0 {
		return 0
	}
	if available == 0 {
		return g.n + 1
	}
	v := lowest(available)
	rest := available &^ bit(v)
	closed := bit(v) | g.Neighbors(v)
	take := 1 + independentDominatingOn(g, available&^closed, undominated&^closed)
	if undominated&bit(v) != 0 && g.Neighbors(v)&rest == 0 {
		return take
	}
	return min(take, independentDominatingOn(g, rest, undominated))
}

// IndependentDominationNumber returns min{|S|:S independent and N[S]=V}, in vertices.
// No vertices gives zero; no errors. Vertex recursion costs O(2^n) time and O(n) stack.
func IndependentDominationNumber(g *Graph) int {
	return independentDominatingOn(g, g.VertexSet(), g.VertexSet())
}

// VertexCoverNumber returns n-alpha(G), the least vertex count meeting every edge.
// No vertices gives zero; no errors. Computing alpha has exponential cost.
func VertexCoverNumber(g *Graph) int { return g.n - IndependenceNumber(g) }
