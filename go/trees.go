package graphinvariants

import (
	"math/big"
	"math/bits"
)

var treePrimes = [3]uint64{4611686018427387847, 4611686018427387817, 4611686018427387787}

func treeMulMod(a, b, p uint64) uint64 {
	hi, lo := bits.Mul64(a, b)
	_, r := bits.Div64(hi, lo, p)
	return r
}

func treePowMod(a, e, p uint64) uint64 {
	r := uint64(1) % p
	for e > 0 {
		if e&1 == 1 {
			r = treeMulMod(r, a, p)
		}
		a = treeMulMod(a, a, p)
		e >>= 1
	}
	return r
}

func treeInvMod(a, p uint64) uint64 { return treePowMod(a, p-2, p) }

func treeDetMod(g *Graph, p uint64) uint64 {
	k := max(0, g.Order()-1)
	var m [MaxVertices][MaxVertices]uint64
	for i := 0; i < k; i++ {
		for j := 0; j < k; j++ {
			if i == j {
				m[i][j] = uint64(g.Degree(i + 1))
			} else if g.HasEdge(i+1, j+1) {
				m[i][j] = p - 1
			}
		}
	}
	det := uint64(1)
	for c := 0; c < k; c++ {
		r := c
		for r < k && m[r][c] == 0 {
			r++
		}
		if r == k {
			return 0
		}
		if r != c {
			m[r], m[c] = m[c], m[r]
			det = (p - det) % p
		}
		pivot := m[c]
		det = treeMulMod(det, pivot[c], p)
		inv := treeInvMod(pivot[c], p)
		for row := c + 1; row < k; row++ {
			f := treeMulMod(m[row][c], inv, p)
			if f == 0 {
				continue
			}
			for j := c; j < k; j++ {
				m[row][j] = (m[row][j] + p - treeMulMod(f, pivot[j], p)) % p
			}
		}
	}
	return det
}

// SpanningTreeCount returns det of a reduced Laplacian, in spanning trees.
// Empty or disconnected graphs give zero, one vertex gives one. Three modular
// determinants and CRT recover the exact count; NoValueError means u128 overflow.
func SpanningTreeCount(g *Graph) (*big.Int, error) {
	if g.Order() == 0 {
		return new(big.Int), nil
	}
	p1, p2, p3 := treePrimes[0], treePrimes[1], treePrimes[2]
	a1, a2, a3 := treeDetMod(g, p1), treeDetMod(g, p2), treeDetMod(g, p3)
	t2 := treeMulMod((a2+p2-a1%p2)%p2, treeInvMod(p1%p2, p2), p2)
	c := checkedArithmetic{unsigned: true}
	x12 := c.add(new(big.Int).SetUint64(a1), c.mul(new(big.Int).SetUint64(p1), new(big.Int).SetUint64(t2)))
	xmod := new(big.Int).Mod(x12, new(big.Int).SetUint64(p3)).Uint64()
	pmod := treeMulMod(p1%p3, p2%p3, p3)
	t3 := treeMulMod((a3+p3-xmod)%p3, treeInvMod(pmod, p3), p3)
	p12 := c.mul(new(big.Int).SetUint64(p1), new(big.Int).SetUint64(p2))
	out := c.add(c.mul(p12, new(big.Int).SetUint64(t3)), x12)
	if c.err != nil {
		return nil, c.err
	}
	return out, nil
}
