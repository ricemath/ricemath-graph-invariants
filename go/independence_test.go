package graphinvariants

import (
	"errors"
	"math/big"
	"testing"
)

// Given generated tables, when independence and domination APIs run, then O/X values and errors match.
func TestIndependencePolynomialCliquePolynomialDominationPolynomialReplay(t *testing.T) {
	total := 0
	for _, tc := range []struct {
		name, file string
		rows       int
	}{
		{"independence_polynomial", "testdata/fixtures/exact.tsv", 41},
		{"clique_polynomial", "testdata/fixtures/exact.tsv", 41},
		{"independence_number", "testdata/fixtures/exact.tsv", 41},
		{"clique_number", "testdata/fixtures/exact.tsv", 41},
		{"domination_polynomial", "tests/data/domination.tsv", 29},
		{"domination_number", "tests/data/domination.tsv", 2},
		{"independent_domination_number", "tests/data/domination.tsv", 1},
		{"vertex_cover_number", "tests/data/domination.tsv", 1},
	} {
		r := replayExactFile(t, tc.file, tc.name, func(g *Graph, _ []int) ([]*big.Int, error) {
			switch tc.name {
			case "independence_polynomial":
				p := IndependencePolynomial(g)
				return poly(&p), nil
			case "clique_polynomial":
				p := CliquePolynomial(g)
				return poly(&p), nil
			case "independence_number":
				return one(big.NewInt(int64(IndependenceNumber(g)))), nil
			case "clique_number":
				return one(big.NewInt(int64(CliqueNumber(g)))), nil
			case "domination_polynomial":
				p, e := DominationPolynomial(g)
				return poly(&p), e
			case "domination_number":
				n, e := DominationNumber(g)
				return one(big.NewInt(int64(n))), e
			case "independent_domination_number":
				return one(big.NewInt(int64(IndependentDominationNumber(g)))), nil
			default:
				return one(big.NewInt(int64(VertexCoverNumber(g)))), nil
			}
		})
		t.Logf("%s: %+v", tc.name, r)
		requirePort(t, r.Rows == tc.rows, tc.name, r)
		total += r.Rows
	}
	requirePort(t, total == 197, total)
}

func independenceSamples() []Graph {
	out := []Graph{GraphPetersen(), graph("4:0-1,2-3"), graph("5:0-1,1-2,0-2,3-4")}
	for _, tc := range []struct {
		f func(int) (Graph, error)
		n int
	}{
		{GraphEmpty, 0}, {GraphEmpty, 1}, {GraphEmpty, 5}, {GraphComplete, 4}, {GraphPath, 8}, {GraphCycle, 9}, {GraphStar, 7}, {GraphWheel, 6}, {GraphHypercube, 3},
	} {
		g := graphValue(tc.f(tc.n))
		out = append(out, g)
	}
	b := graphValue(GraphCompleteBipartite(3, 4))
	grid := graphValue(GraphGrid(3, 3))
	return append(out, b, grid)
}

// Given complete and empty graphs, then polynomials are linear or binomial through order 32.
func TestIndependencePolynomialCliqueNumberCompleteAndEmpty(t *testing.T) {
	for n := 0; n <= 32; n++ {
		complete := graphValue(GraphComplete(n))
		empty := graphValue(GraphEmpty(n))
		for _, tc := range []struct {
			p        IntPoly
			binomial bool
		}{
			{IndependencePolynomial(&complete), false},
			{CliquePolynomial(&empty), false},
			{IndependencePolynomial(&empty), true},
			{CliquePolynomial(&complete), true},
		} {
			for k := 0; k <= 32; k++ {
				want := new(big.Int)
				if tc.binomial && k <= n {
					want.Binomial(int64(n), int64(k))
				} else if !tc.binomial {
					if k == 0 {
						want.SetInt64(1)
					}
					if k == 1 {
						want.SetInt64(int64(n))
					}
				}
				requirePort(t, tc.p.Coefficient(k).Cmp(want) == 0, n, k, tc.binomial)
			}
		}
		alpha := 0
		if n > 0 {
			alpha = 1
		}
		requirePort(t, IndependenceNumber(&complete) == alpha && CliqueNumber(&empty) == alpha, n)
		requirePort(t, IndependenceNumber(&empty) == n && CliqueNumber(&complete) == n, n)
	}
}

func TestIndependencePolynomialPathFibonacci(t *testing.T) {
	a, b := int64(1), int64(1)
	for n := 1; n <= 20; n++ {
		a, b = b, a+b
		g := graphValue(GraphPath(n))
		v, e := ptr(IndependencePolynomial(&g)).Evaluate(big.NewInt(1))
		requirePort(t, e == nil && v.Cmp(big.NewInt(b)) == 0, n, v, e)
	}
}

// Given representative graphs, then coefficients, degrees and complement identities hold.
func TestCliquePolynomialCoefficientsComplementAndPetersen(t *testing.T) {
	for _, g := range independenceSamples() {
		p, q := IndependencePolynomial(&g), CliquePolynomial(&g)
		c := g.Complement()
		complement := IndependencePolynomial(&c)
		requirePort(t, sameExact(poly(&q), poly(&complement)), g)
		requirePort(t, IndependenceNumber(&g) == p.Degree() && CliqueNumber(&g) == q.Degree(), g)
		for _, r := range []IntPoly{p, q} {
			requirePort(t, r.Coefficient(0).Cmp(big.NewInt(1)) == 0 && r.Coefficient(1).Cmp(big.NewInt(int64(g.n))) == 0, g)
		}
		requirePort(t, q.Coefficient(2).Cmp(big.NewInt(int64(g.Size()))) == 0, g)
		requirePort(t, p.Coefficient(2).Cmp(big.NewInt(int64(g.n*(g.n-1)/2-g.Size()))) == 0, g)
	}
	g := GraphPetersen()
	requirePort(t, IndependenceNumber(&g) == 4 && CliqueNumber(&g) == 2, g)
}

// Given graph families and domination limits, then minimum sizes, parity and typed errors agree.
func TestDominationNumberDominationPolynomialFamilyIdentities(t *testing.T) {
	for n := 0; n <= 10; n++ {
		complete := graphValue(GraphComplete(n))
		empty := graphValue(GraphEmpty(n))
		path := graphValue(GraphPath(n))
		p, e := DominationPolynomial(&complete)
		requirePort(t, e == nil, e)
		for x := int64(1); x <= 3; x++ {
			want := new(big.Int).Exp(big.NewInt(1+x), big.NewInt(int64(n)), nil)
			if n > 0 {
				want.Sub(want, big.NewInt(1))
			}
			got, err := p.Evaluate(big.NewInt(x))
			requirePort(t, err == nil && got.Cmp(want) == 0, n, x, got, err)
		}
		p, e = DominationPolynomial(&empty)
		v, err := p.Evaluate(big.NewInt(1))
		requirePort(t, e == nil && err == nil && p.Degree() == n && p.Coefficient(n).Cmp(big.NewInt(1)) == 0 && v.Cmp(big.NewInt(1)) == 0, n)
		requirePort(t, IndependentDominationNumber(&empty) == n, n)
		for _, g := range []Graph{path, complete, empty} {
			gamma, ge := DominationNumber(&g)
			i, alpha := IndependentDominationNumber(&g), IndependenceNumber(&g)
			requirePort(t, ge == nil && gamma <= i && i <= alpha && VertexCoverNumber(&g)+alpha == n, n, ge)
			dp, ge := DominationPolynomial(&g)
			count, err := dp.Evaluate(big.NewInt(1))
			requirePort(t, ge == nil && err == nil && count.Bit(0) == 1, n, ge, err)
		}
		gamma, e := DominationNumber(&path)
		requirePort(t, e == nil && gamma == (n+2)/3, n, gamma, e)
		if n >= 3 {
			cycle := graphValue(GraphCycle(n))
			gamma, e = DominationNumber(&cycle)
			requirePort(t, e == nil && gamma == (n+2)/3, n, gamma, e)
		}
	}
}

func TestDominationNumberLimitsAndErrors(t *testing.T) {
	g := graphValue(GraphComplete(MaxDominationVertices))
	gamma, e := DominationNumber(&g)
	requirePort(t, e == nil && gamma == 1, gamma, e)
	for _, build := range []func(int) (Graph, error){GraphEmpty, GraphComplete} {
		for _, n := range []int{MaxDominationVertices + 1, 32} {
			large := graphValue(build(n))
			_, le := DominationPolynomial(&large)
			var invalid *InvalidInputError
			requirePort(t, errors.As(le, &invalid) && invalid.Name == "g", le)
			_, le = DominationNumber(&large)
			requirePort(t, errors.As(le, &invalid) && invalid.Name == "g", le)
			requirePort(t, IndependentDominationNumber(&large) == IndependenceNumber(&large), n)
		}
	}
	g = GraphPetersen()
	gamma, e = DominationNumber(&g)
	requirePort(t, e == nil && gamma == 3, gamma, e)
}
