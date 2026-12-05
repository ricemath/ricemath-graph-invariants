package graphinvariants

import (
	"errors"
	"math/big"
	"testing"
)

// Given the generated cases, when replayed, then O, X and error variants agree.
func TestSpanningTreeCountReplay(t *testing.T) {
	r := replayCount(t, "spanning_tree_count", SpanningTreeCount)
	t.Logf("spanning_tree_count: %+v", r)
	if r.Rows != 51 || r.ErrorRows != 1 {
		t.Fatal(r)
	}
}

// Given standard families, when counted, then the independent closed forms hold.
func TestSpanningTreeCountClosedForms(t *testing.T) {
	for n := 1; n <= 28; n++ {
		g := graphValue(GraphComplete(n))
		want := new(big.Int).Exp(big.NewInt(int64(n)), big.NewInt(int64(max(0, n-2))), nil)
		checkTreeCount(t, &g, want)
	}
	for _, ab := range [][2]int{{1, 5}, {3, 4}, {5, 7}, {16, 16}} {
		a, b := ab[0], ab[1]
		g := graphValue(GraphCompleteBipartite(a, b))
		x := new(big.Int).Exp(big.NewInt(int64(a)), big.NewInt(int64(b-1)), nil)
		y := new(big.Int).Exp(big.NewInt(int64(b)), big.NewInt(int64(a-1)), nil)
		checkTreeCount(t, &g, new(big.Int).Mul(x, y))
	}
	for n := 3; n <= 32; n++ {
		g := graphValue(GraphCycle(n))
		checkTreeCount(t, &g, big.NewInt(int64(n)))
		g = graphValue(GraphPath(n))
		checkTreeCount(t, &g, big.NewInt(1))
	}
	g := graph("4:0-1,2-3")
	checkTreeCount(t, &g, big.NewInt(0))
	g = graphValue(GraphHypercube(5))
	// Q_d: product (2k)^binomial(d,k) / 2^d.
	want := big.NewInt(1)
	for k := 1; k <= 5; k++ {
		exponent := new(big.Int).Binomial(5, int64(k))
		want.Mul(want, new(big.Int).Exp(big.NewInt(int64(2*k)), exponent, nil))
	}
	want.Rsh(want, 5)
	checkTreeCount(t, &g, want)
	g = graphValue(GraphComplete(32))
	_, err := SpanningTreeCount(&g)
	var overflow *NoValueError
	if !errors.As(err, &overflow) {
		t.Fatal(err)
	}
}

func checkTreeCount(t *testing.T, g *Graph, want *big.Int) {
	t.Helper()
	got, err := SpanningTreeCount(g)
	if err != nil || got.Cmp(want) != 0 {
		t.Fatalf("n=%d m=%d: got %v, %v; want %v", g.Order(), g.Size(), got, err, want)
	}
}

// Given triangle-free graphs, when an edge is deleted and contracted, then counts add.
func TestSpanningTreeCountDeletionContraction(t *testing.T) {
	cube := graphValue(GraphHypercube(3))
	grid := graphValue(GraphGrid(3, 4))
	for _, g := range []Graph{GraphPetersen(), cube, grid} {
		edges := g.Edges()
		for i := 0; i < 5; i++ {
			edge, ok := edges.Next()
			if !ok {
				break
			}
			d, c := g.WithoutEdge(edge[0], edge[1]), g.Contract(edge[0], edge[1])
			a, ea := SpanningTreeCount(&d)
			b, eb := SpanningTreeCount(&c)
			if ea != nil || eb != nil {
				t.Fatal(ea, eb)
			}
			checkTreeCount(t, &g, new(big.Int).Add(a, b))
		}
	}
}

// Given modular arithmetic and small graphs, when evaluated, then boundary identities hold.
func TestSpanningTreeCountModularHelpersAndSmallCases(t *testing.T) {
	p := treePrimes[0]
	if treeMulMod(p-1, p-1, p) != 1 || treePowMod(3, p-1, p) != 1 || treeMulMod(treeInvMod(12345, p), 12345, p) != 1 {
		t.Fatal("modular helpers")
	}
	for _, tc := range []struct {
		encoded string
		want    int64
	}{{"0:", 0}, {"1:", 1}, {"2:", 0}} {
		g := graph(tc.encoded)
		checkTreeCount(t, &g, big.NewInt(tc.want))
	}
	g := graphValue(GraphCycle(7))
	checkTreeCount(t, &g, big.NewInt(7))
}
