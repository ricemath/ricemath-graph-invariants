package graphinvariants

import "math/big"

type integerMatrix [MaxVertices][MaxVertices]big.Int

// graphMatrix builds A, D-A, D+A, distances, or J-I-2A, respectively.
func graphMatrix(g *Graph, kind int) (*integerMatrix, error) {
	m := new(integerMatrix)
	if kind == 3 {
		return distanceMatrix(g)
	}
	for i := 0; i < g.n; i++ {
		for j := 0; j < g.n; j++ {
			var v int64
			if g.HasEdge(i, j) {
				v = 1
			}
			switch kind {
			case 1:
				if i == j {
					v = int64(g.Degree(i))
				} else {
					v = -v
				}
			case 2:
				if i == j {
					v = int64(g.Degree(i))
				}
			case 4:
				if i != j {
					v = 1 - 2*v
				}
			}
			m[i][j].SetInt64(v)
		}
	}
	return m, nil
}

func distanceMatrix(g *Graph) (*integerMatrix, error) {
	m := new(integerMatrix)
	for s := 0; s < g.n; s++ {
		frontier := bit(s)
		seen := frontier
		var depth int64
		for frontier != 0 {
			var next uint32
			for frontier != 0 {
				v := lowest(frontier)
				frontier &= frontier - 1
				m[s][v].SetInt64(depth)
				next |= g.Neighbors(v)
			}
			frontier = next &^ seen
			seen |= frontier
			depth++
		}
		if seen != g.VertexSet() {
			return nil, &NoValueError{Reason: "the graph is not connected"}
		}
	}
	return m, nil
}

func matrixDot(c *checkedArithmetic, a, b *integerMatrix, i, j, n int) *big.Int {
	sum := new(big.Int)
	var term big.Int
	for k := 0; k < n; k++ {
		// Zero terms cannot alter a checked sum; retain ascending order for all nonzero terms.
		if a[i][k].Sign() == 0 || b[k][j].Sign() == 0 {
			continue
		}
		term.Mul(&a[i][k], &b[k][j])
		c.check(&term)
		if c.err != nil {
			return new(big.Int)
		}
		sum.Add(sum, &term)
		c.check(sum)
		if c.err != nil {
			return new(big.Int)
		}
	}
	return sum
}

func matrixProduct(c *checkedArithmetic, a, b *integerMatrix, n int) *integerMatrix {
	out := new(integerMatrix)
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			out[i][j].Set(matrixDot(c, a, b, i, j, n))
			if c.err != nil {
				return out
			}
		}
	}
	return out
}

func characteristic(g *Graph, kind int) (IntPoly, error) {
	m, err := graphMatrix(g, kind)
	if err != nil {
		return IntPoly{}, err
	}
	n := g.n
	var p IntPoly
	p.coeffs[n].SetInt64(1)
	mk := new(integerMatrix)
	c := checkedArithmetic{}
	for k := 1; k <= n; k++ {
		prod := matrixProduct(&c, m, mk, n)
		if c.err != nil {
			return IntPoly{}, c.err
		}
		for i := 0; i < n; i++ {
			prod[i][i].Set(c.add(&prod[i][i], &p.coeffs[n+1-k]))
		}
		if c.err != nil {
			return IntPoly{}, c.err
		}
		mk = prod
		trace := new(big.Int)
		for i := 0; i < n; i++ {
			trace = c.add(trace, matrixDot(&c, m, mk, i, i, n))
			if c.err != nil {
				return IntPoly{}, c.err
			}
		}
		q, rem := new(big.Int), new(big.Int)
		q.QuoRem(trace, big.NewInt(int64(k)), rem)
		if rem.Sign() != 0 {
			return IntPoly{}, overflowError()
		}
		p.coeffs[n-k].Set(c.check(q.Neg(q)))
		if c.err != nil {
			return IntPoly{}, c.err
		}
	}
	return p, nil
}

// CharacteristicPolynomial returns det(xI-A), unitless ascending i128 coefficients, monic of degree g.Order().
// No vertices gives 1. NoValueError reports any checked Faddeev-LeVerrier intermediate overflow.
func CharacteristicPolynomial(g *Graph) (IntPoly, error) { return characteristic(g, 0) }

// LaplacianCharacteristicPolynomial returns det(xI-(D-A)), unitless ascending i128 coefficients.
// No vertices gives 1. NoValueError reports any intermediate overflow, including K32.
func LaplacianCharacteristicPolynomial(g *Graph) (IntPoly, error) { return characteristic(g, 1) }

// SignlessLaplacianCharacteristicPolynomial returns det(xI-(D+A)), unitless ascending i128 coefficients.
// No vertices gives 1. NoValueError reports any checked recurrence intermediate overflow.
func SignlessLaplacianCharacteristicPolynomial(g *Graph) (IntPoly, error) {
	return characteristic(g, 2)
}

// DistanceCharacteristicPolynomial returns det(xI-M), M shortest distances in edges, ascending i128 coefficients.
// No vertices gives 1. NoValueError reports a disconnected graph or any checked recurrence overflow.
func DistanceCharacteristicPolynomial(g *Graph) (IntPoly, error) { return characteristic(g, 3) }

// SeidelCharacteristicPolynomial returns det(xI-(J-I-2A)), unitless ascending i128 coefficients.
// No vertices gives 1. NoValueError reports any checked recurrence intermediate overflow.
func SeidelCharacteristicPolynomial(g *Graph) (IntPoly, error) { return characteristic(g, 4) }

func checkWalkLength(k int) error {
	if k < 0 || k > 128 {
		return &InvalidInputError{Name: "k", Reason: "walk length must be at most 128"}
	}
	return nil
}

func walkVector(c *checkedArithmetic, g *Graph, k int, start *[MaxVertices]big.Int) [MaxVertices]big.Int {
	v := *start
	for range k {
		var next [MaxVertices]big.Int
		for i := 0; i < g.n; i++ {
			neighbors := g.Neighbors(i)
			for neighbors != 0 {
				next[i].Set(c.add(&next[i], &v[lowest(neighbors)]))
				if c.err != nil {
					return next
				}
				neighbors &= neighbors - 1
			}
		}
		v = next
	}
	return v
}

// WalkCount returns sum of entries of A^k, a dimensionless u128 count of ordered walks; k=0 gives order.
// InvalidInputError names k outside 0..128, checked first even for no vertices; NoValueError reports u128 overflow.
func WalkCount(g *Graph, k int) (*big.Int, error) {
	if err := checkWalkLength(k); err != nil {
		return nil, err
	}
	c := checkedArithmetic{unsigned: true}
	var v [MaxVertices]big.Int
	for i := range v {
		v[i].SetInt64(1)
	}
	v = walkVector(&c, g, k, &v)
	sum := new(big.Int)
	for i := 0; i < g.n; i++ {
		sum = c.add(sum, &v[i])
	}
	if c.err != nil {
		return nil, c.err
	}
	return sum, nil
}

// ClosedWalkCount returns trace(A^k), a dimensionless u128 count of walks returning to their origin.
// InvalidInputError names k outside 0..128, checked first; NoValueError reports any u128 vector or total overflow.
func ClosedWalkCount(g *Graph, k int) (*big.Int, error) {
	if err := checkWalkLength(k); err != nil {
		return nil, err
	}
	c := checkedArithmetic{unsigned: true}
	total := new(big.Int)
	for source := 0; source < g.n; source++ {
		var v [MaxVertices]big.Int
		v[source].SetInt64(1)
		v = walkVector(&c, g, k, &v)
		total = c.add(total, &v[source])
		if c.err != nil {
			return nil, c.err
		}
	}
	return total, nil
}
