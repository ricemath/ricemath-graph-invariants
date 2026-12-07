package graphinvariants

import (
	"math/big"
	"math/bits"
)

// MatchingPolynomial returns mu(G,x)=sum (-1)^k m[k] x^(n-2k), in unitless i128 counts.
// m[k] counts k-edge matchings; no vertices gives 1. No errors; exponential recursion.
func MatchingPolynomial(g *Graph) IntPoly { return matchingPolynomialOn(g, g.VertexSet()) }

func matchingPolynomialOn(g *Graph, set uint32) IntPoly {
	var out IntPoly
	if set == 0 {
		out.coeffs[0].SetInt64(1)
		return out
	}
	v := lowest(set)
	rest := set &^ bit(v)
	single := matchingPolynomialOn(g, rest)
	for k := 0; k <= single.Degree() && k < MaxVertices; k++ {
		out.coeffs[k+1].Set(&single.coeffs[k])
	}
	for neighbors := g.Neighbors(v) & rest; neighbors != 0; {
		u := lowest(neighbors)
		neighbors &^= bit(u)
		paired := matchingPolynomialOn(g, rest&^bit(u))
		for k := 0; k <= paired.Degree(); k++ {
			out.coeffs[k].Sub(&out.coeffs[k], &paired.coeffs[k])
		}
	}
	return out
}

// PerfectMatchingCount returns m[n/2] for even n, zero for odd n, as a unitless u128 count.
// No vertices gives 1. No errors; every graph's count fits u128. Exponential time.
func PerfectMatchingCount(g *Graph) *big.Int {
	if g.n%2 != 0 {
		return new(big.Int)
	}
	return perfectMatchingOn(g, g.VertexSet())
}

func perfectMatchingOn(g *Graph, set uint32) *big.Int {
	if set == 0 {
		return big.NewInt(1)
	}
	v := lowest(set)
	rest := set &^ bit(v)
	count := new(big.Int)
	for neighbors := g.Neighbors(v) & rest; neighbors != 0; {
		u := lowest(neighbors)
		neighbors &^= bit(u)
		count.Add(count, perfectMatchingOn(g, rest&^bit(u)))
	}
	return count
}

// MatchingNumber returns max{k:m[k]>0}, the maximum matching size in edges.
// No vertices gives zero; no errors. Bounded vertex recursion takes exponential time.
func MatchingNumber(g *Graph) int { return matchingNumberOn(g, g.VertexSet()) }

func matchingNumberOn(g *Graph, set uint32) int {
	if set == 0 {
		return 0
	}
	v := lowest(set)
	rest := set &^ bit(v)
	bound := bits.OnesCount32(set) / 2
	best := 0
	for neighbors := g.Neighbors(v) & rest; neighbors != 0 && best < bound; {
		u := lowest(neighbors)
		neighbors &^= bit(u)
		best = max(best, 1+matchingNumberOn(g, rest&^bit(u)))
	}
	if best < bound {
		best = max(best, matchingNumberOn(g, rest))
	}
	return best
}

// MaximumMatching writes a maximum matching as [u,v] pairs with u<v and returns its edge count.
// Entries after the returned count remain unchanged. InvalidInputError names out if it
// holds fewer than n/2 pairs, before any writes. Exponential time; no vertices gives zero.
func MaximumMatching(g *Graph, out [][2]int) (int, error) {
	if len(out) < g.n/2 {
		return 0, &InvalidInputError{Name: "out", Reason: "must hold at least order / 2 pairs"}
	}
	set := g.VertexSet()
	target := matchingNumberOn(g, set)
	count := 0
	for target > 0 {
		v := lowest(set)
		rest := set &^ bit(v)
		if matchingNumberOn(g, rest) == target {
			set = rest
			continue
		}
		for neighbors := g.Neighbors(v) & rest; neighbors != 0; {
			u := lowest(neighbors)
			neighbors &^= bit(u)
			if 1+matchingNumberOn(g, rest&^bit(u)) == target {
				out[count] = [2]int{v, u}
				count++
				target--
				set = rest &^ bit(u)
				break
			}
		}
	}
	return count, nil
}

// HosoyaIndex returns sum m[k]=sum |mu(G,x)[k]|, a unitless u128 count including the empty matching.
// No vertices gives 1; no errors. Every graph's count fits u128; exponential time.
func HosoyaIndex(g *Graph) *big.Int {
	p := MatchingPolynomial(g)
	sum := new(big.Int)
	for i := range p.coeffs {
		sum.Add(sum, new(big.Int).Abs(&p.coeffs[i]))
	}
	return sum
}

// EdgeCoverNumber returns n-MatchingNumber(G), the least edge count covering all vertices.
// No vertices gives zero. NoValueError reports any isolated vertex, before matching search.
func EdgeCoverNumber(g *Graph) (int, error) {
	for v := 0; v < g.n; v++ {
		if g.Degree(v) == 0 {
			return 0, &NoValueError{Reason: "a graph with an isolated vertex has no edge cover"}
		}
	}
	return g.n - MatchingNumber(g), nil
}
