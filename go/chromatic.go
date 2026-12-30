package graphinvariants

import "math/big"

// ChromaticPolynomial returns P(G,k), ascending unitless coefficients, by deletion-contraction.
// The null graph gives 1. Coefficients fit i128; there are no errors. Cost is exponential.
func ChromaticPolynomial(g *Graph) IntPoly {
	n := g.n
	var p IntPoly
	if g.Size() == 0 {
		p.coeffs[n].SetInt64(1)
		return p
	}
	if g.Size() == n*(n-1)/2 {
		p.coeffs[0].SetInt64(1)
		for step := 0; step < n; step++ {
			var next IntPoly
			for k := 0; k <= step+1; k++ {
				if k > 0 {
					next.coeffs[k].Set(&p.coeffs[k-1])
				}
				next.coeffs[k].Sub(&next.coeffs[k], new(big.Int).Mul(&p.coeffs[k], big.NewInt(int64(step))))
			}
			p = next
		}
		return p
	}
	it := g.Edges()
	e, _ := it.Next()
	d, c := g.WithoutEdge(e[0], e[1]), g.Contract(e[0], e[1])
	a, b := ChromaticPolynomial(&d), ChromaticPolynomial(&c)
	for k := 0; k <= n; k++ {
		p.coeffs[k].Sub(&a.coeffs[k], &b.coeffs[k])
	}
	return p
}

// ChromaticNumber returns min{k>=0:P(G,k)>0}, in colors; the null graph gives zero.
// Saturation-ordered backtracking removes color symmetry. No errors; exponential worst case.
func ChromaticNumber(g *Graph) int {
	for k := 0; k <= g.n; k++ {
		var classes [MaxVertices]uint32
		if colourable(g, k, &classes, 0) {
			return k
		}
	}
	return g.n
}

func colourable(g *Graph, k int, classes *[MaxVertices]uint32, used int) bool {
	var occupied uint32
	for _, c := range classes {
		occupied |= c
	}
	v, saturation, degree := -1, -1, -1
	for w := 0; w < g.n; w++ {
		if occupied&bit(w) != 0 {
			continue
		}
		s := 0
		for _, c := range classes {
			if c&g.Neighbors(w) != 0 {
				s++
			}
		}
		d := g.Degree(w)
		if s > saturation || (s == saturation && d >= degree) {
			v, saturation, degree = w, s, d
		}
	}
	if v < 0 {
		return true
	}
	for c := 0; c < min(k, used+1); c++ {
		if classes[c]&g.Neighbors(v) != 0 {
			continue
		}
		classes[c] |= bit(v)
		if colourable(g, k, classes, max(used, c+1)) {
			return true
		}
		classes[c] &^= bit(v)
	}
	return false
}

// LineGraph returns L(G): one vertex per edge, adjacent iff the edges share an end.
// Vertex labels follow Edges order (unitless). InvalidInputError names g above 32 edges.
func LineGraph(g *Graph) (Graph, error) {
	if g.Size() > MaxVertices {
		return Graph{}, &InvalidInputError{Name: "g", Reason: "the line graph exceeds MAX_VERTICES"}
	}
	out := Graph{n: g.Size()}
	var edges [MaxVertices][2]int
	it := g.Edges()
	for i := 0; i < out.n; i++ {
		edges[i], _ = it.Next()
	}
	for i, e := range edges[:out.n] {
		for j := i + 1; j < out.n; j++ {
			f := edges[j]
			if e[0] == f[0] || e[0] == f[1] || e[1] == f[0] || e[1] == f[1] {
				out.join(i, j)
			}
		}
	}
	return out, nil
}

// ChromaticIndex returns chi(L(G)), in edge colors; no edges gives zero.
// InvalidInputError names g above 32 edges. Exact search has exponential worst-case cost.
func ChromaticIndex(g *Graph) (int, error) {
	line, err := LineGraph(g)
	if err != nil {
		return 0, err
	}
	return ChromaticNumber(&line), nil
}

// AcyclicOrientationCount returns |P(G,-1)|, a unitless u128 count.
// NoValueError reports signed evaluation or absolute-value overflow; exponential cost.
func AcyclicOrientationCount(g *Graph) (*big.Int, error) {
	p := ChromaticPolynomial(g)
	v, err := p.Evaluate(big.NewInt(-1))
	if err != nil {
		return nil, err
	}
	v.Abs(v)
	if !fitsSigned(v) {
		return nil, overflowError()
	}
	return v, nil
}

// ProperColouringCount returns P(G,k), a unitless count using k labeled colors.
// NoValueError reports signed i128 Horner overflow or a negative result; exponential cost.
func ProperColouringCount(g *Graph, k uint32) (*big.Int, error) {
	p := ChromaticPolynomial(g)
	v, err := p.Evaluate(new(big.Int).SetUint64(uint64(k)))
	if err != nil {
		return nil, err
	}
	if v.Sign() < 0 {
		return nil, overflowError()
	}
	return v, nil
}
