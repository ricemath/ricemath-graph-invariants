package graphinvariants

import (
	"math/big"
	"testing"
)

var polynomialFunctions = map[string]func(*Graph) (IntPoly, error){
	"characteristic_polynomial":                    CharacteristicPolynomial,
	"laplacian_characteristic_polynomial":          LaplacianCharacteristicPolynomial,
	"signless_laplacian_characteristic_polynomial": SignlessLaplacianCharacteristicPolynomial,
	"distance_characteristic_polynomial":           DistanceCharacteristicPolynomial,
	"seidel_characteristic_polynomial":             SeidelCharacteristicPolynomial,
}

// Given generated fixtures, every O/X coefficient or named error must match.
func TestReplayCharacteristicPolynomial(t *testing.T) {
	for _, name := range []string{"characteristic_polynomial", "laplacian_characteristic_polynomial"} {
		r := replayPolynomial(t, name, polynomialFunctions[name])
		t.Logf("%s: %+v", name, r)
		wantErrors := 0
		if name == "laplacian_characteristic_polynomial" {
			wantErrors = 3
		}
		if r.Rows != 51 || r.ErrorRows != wantErrors {
			t.Fatal(r)
		}
	}
	for _, file := range []string{"charpoly_more.tsv", "charpoly_seidel.tsv"} {
		total := 0
		names := []string{"signless_laplacian_characteristic_polynomial", "distance_characteristic_polynomial"}
		if file == "charpoly_seidel.tsv" {
			names = []string{"seidel_characteristic_polynomial", "walk_count", "closed_walk_count"}
		}
		for _, name := range names {
			r := replayExactFile(t, "../tests/data/"+file, name, func(g *Graph, i []int) ([]*big.Int, error) {
				if f, ok := polynomialFunctions[name]; ok {
					p, err := f(g)
					if err == nil && g.n > 0 {
						trace := int64(0)
						if name == "signless_laplacian_characteristic_polynomial" {
							trace = -2 * int64(g.Size())
						}
						if p.Degree() != g.n || p.Coefficient(g.n-1).Int64() != trace {
							t.Fatalf("trace/degree: %s", name)
						}
					}
					return poly(p), err
				}
				f := WalkCount
				if name == "closed_walk_count" {
					f = ClosedWalkCount
				}
				v, err := f(g, i[0])
				return one(v), err
			})
			total += r.Rows
			t.Logf("%s %s: %+v", file, name, r)
		}
		want := 34
		if file == "charpoly_seidel.tsv" {
			want = 103
		}
		if total != want {
			t.Fatal(total, want)
		}
	}
}

// Given graph families, the edge and triangle coefficients follow trace identities.
func TestCharacteristicPolynomialAdjacencyEdgeAndTriangleCoefficients(t *testing.T) {
	wheel, _ := GraphWheel(7)
	grid, _ := GraphGrid(3, 3)
	for _, g := range []Graph{GraphPetersen(), wheel, grid} {
		p, err := CharacteristicPolynomial(&g)
		if err != nil {
			t.Fatal(err)
		}
		if p.Coefficient(g.n-2).Int64() != -int64(g.Size()) || p.Coefficient(g.n-3).Int64() != -2*triangles(g) {
			t.Fatal(p)
		}
	}
}

func triangles(g Graph) int64 {
	var n int64
	for u := 0; u < g.n; u++ {
		for v := u + 1; v < g.n; v++ {
			for w := v + 1; w < g.n; w++ {
				if g.HasEdge(u, v) && g.HasEdge(u, w) && g.HasEdge(v, w) {
					n++
				}
			}
		}
	}
	return n
}

// Given connected families, the coefficient of x is signed n times the independent tree count.
func TestLaplacianCharacteristicPolynomialConstantAndTreeCoefficient(t *testing.T) {
	p, _ := GraphPath(5)
	c, _ := GraphCycle(6)
	k, _ := GraphComplete(5)
	for i, g := range []Graph{p, c, k, GraphPetersen()} {
		trees := []int64{1, 6, 125, 2000}[i]
		want := int64(g.n) * trees
		if g.n%2 == 0 {
			want = -want
		}
		q, err := LaplacianCharacteristicPolynomial(&g)
		if err != nil || q.Coefficient(0).Sign() != 0 || q.Coefficient(1).Int64() != want {
			t.Fatal(q, err)
		}
	}
}

func mulPoly(a, b []*big.Int) []*big.Int {
	out := make([]*big.Int, len(a)+len(b)-1)
	for i := range out {
		out[i] = new(big.Int)
	}
	for i, x := range a {
		for j, y := range b {
			out[i+j].Add(out[i+j], new(big.Int).Mul(x, y))
		}
	}
	return out
}

func linearPower(c int64, n int) []*big.Int {
	p := bigs(1)
	for range n {
		p = mulPoly(p, bigs(c, 1))
	}
	return p
}

func TestCharacteristicPolynomialComplete4ClosedForms(t *testing.T) {
	g, _ := GraphComplete(4)
	a, err := CharacteristicPolynomial(&g)
	if err != nil {
		t.Fatal(err)
	}
	l, err := LaplacianCharacteristicPolynomial(&g)
	if err != nil {
		t.Fatal(err)
	}
	requireInts(t, a.Coefficients(), mulPoly(linearPower(1, 3), bigs(-3, 1)))
	requireInts(t, l.Coefficients(), mulPoly(bigs(0, 1), linearPower(-4, 3)))
}

func TestCharacteristicPolynomialEmptyGraphIsOne(t *testing.T) {
	g, _ := GraphEmpty(0)
	for _, f := range polynomialFunctions {
		p, err := f(&g)
		if err != nil {
			t.Fatal(err)
		}
		requireInts(t, p.Coefficients(), bigs(1))
	}
}

func TestLaplacianCharacteristicPolynomialComplete32HasNoValue(t *testing.T) {
	g, _ := GraphComplete(32)
	_, err := LaplacianCharacteristicPolynomial(&g)
	if !errorOK("NoValue", err) {
		t.Fatal(err)
	}
}

func TestDistanceCharacteristicPolynomialCompleteEqualsAdjacency(t *testing.T) {
	for n := 0; n <= 12; n++ {
		g, _ := GraphComplete(n)
		a, ea := CharacteristicPolynomial(&g)
		d, ed := DistanceCharacteristicPolynomial(&g)
		if ea != nil || ed != nil {
			t.Fatal(ea, ed)
		}
		requireInts(t, a.Coefficients(), d.Coefficients())
	}
}

// Given families and complements, Seidel signs and walk traces satisfy independent identities.
func TestSeidelCharacteristicPolynomialRoutePIdentities(t *testing.T) {
	for n := 0; n <= 12; n++ {
		empty, _ := GraphEmpty(n)
		complete, _ := GraphComplete(n)
		path, _ := GraphPath(n)
		p, _ := SeidelCharacteristicPolynomial(&empty)
		a, _ := CharacteristicPolynomial(&complete)
		requireInts(t, p.Coefficients(), a.Coefficients())
		for _, g := range []Graph{empty, complete, path} {
			p, err := SeidelCharacteristicPolynomial(&g)
			if err != nil {
				t.Fatal(err)
			}
			comp := g.Complement()
			q, err := SeidelCharacteristicPolynomial(&comp)
			if err != nil {
				t.Fatal(err)
			}
			for j := 0; j <= n; j++ {
				v := p.Coefficient(j)
				if (n+j)%2 != 0 {
					v.Neg(v)
				}
				if q.Coefficient(j).Cmp(v) != 0 {
					t.Fatal(n, j)
				}
			}
			for _, c := range []struct {
				f    func(*Graph, int) (*big.Int, error)
				k    int
				want int64
			}{{WalkCount, 1, 2 * int64(g.Size())}, {ClosedWalkCount, 2, 2 * int64(g.Size())}, {ClosedWalkCount, 3, 6 * triangles(g)}} {
				v, err := c.f(&g, c.k)
				if err != nil || v.Int64() != c.want {
					t.Fatal(v, err, c.want)
				}
			}
		}
	}
	empty, _ := GraphEmpty(4)
	cycle, _ := GraphCycle(6)
	complete, _ := GraphComplete(5)
	for _, g := range []Graph{empty, cycle, complete} {
		for _, k := range []int{0, 1, 2, 3, 7} {
			want := new(big.Int).Exp(big.NewInt(int64(g.Degree(0))), big.NewInt(int64(k)), nil)
			want.Mul(want, big.NewInt(int64(g.n)))
			v, err := WalkCount(&g, k)
			if err != nil || v.Cmp(want) != 0 {
				t.Fatal(v, err, want)
			}
		}
	}
	edge, _ := GraphPath(2)
	for _, f := range []func(*Graph, int) (*big.Int, error){WalkCount, ClosedWalkCount} {
		v, err := f(&edge, 128)
		if err != nil || v.Int64() != 2 {
			t.Fatal(v, err)
		}
	}
}

func TestSignlessLaplacianCharacteristicPolynomialBipartite(t *testing.T) {
	p, _ := GraphPath(5)
	c, _ := GraphCycle(6)
	k, _ := GraphCompleteBipartite(3, 4)
	s, _ := GraphStar(7)
	q, _ := GraphHypercube(4)
	grid, _ := GraphGrid(3, 4)
	for _, g := range []Graph{p, c, k, s, q, grid} {
		a, ea := SignlessLaplacianCharacteristicPolynomial(&g)
		b, eb := LaplacianCharacteristicPolynomial(&g)
		if ea != nil || eb != nil {
			t.Fatal(ea, eb)
		}
		requireInts(t, a.Coefficients(), b.Coefficients())
	}
}
