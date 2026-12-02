package graphinvariants

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-graph-invariants-rust/go/internal/fixture"
)

func graphOK(t *testing.T, g Graph, err error) Graph {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return g
}

func graphMake(t *testing.T, build func(int) (Graph, error), n int) Graph {
	t.Helper()
	g, err := build(n)
	return graphOK(t, g, err)
}

func TestGraphBits(t *testing.T) {
	graphCheck(t, !(lowBits(0) != 0 || lowBits(3) != 7 || lowBits(32) != math.MaxUint32 || bit(31) != 1<<31 || bit(32) != 0 || lowest(8) != 3 || lowest(0) != 32), "bit helpers")
}

func TestGraphConstructorsCheckTheirInputs(t *testing.T) {
	graphMake(t, GraphEmpty, MaxVertices)
	for _, tc := range []struct {
		build        func() (Graph, error)
		name, reason string
	}{
		{func() (Graph, error) { return GraphFromEdges(33, [][2]int{{40, 40}}) }, "n", "must be at most MAX_VERTICES"},
		{func() (Graph, error) { return GraphFromEdges(3, [][2]int{{3, 3}}) }, "edges", "a vertex is out of range"},
		{func() (Graph, error) { return GraphFromEdges(3, [][2]int{{1, 1}}) }, "edges", "a loop is not allowed"},
		{func() (Graph, error) { return GraphFromEdges(3, [][2]int{{0, 1}, {1, 0}}) }, "edges", "an edge is repeated"},
		{func() (Graph, error) { return GraphCycle(2) }, "n", "a cycle needs at least 3 vertices"},
		{func() (Graph, error) { return GraphStar(0) }, "n", "a star needs at least 1 vertex"},
		{func() (Graph, error) { return GraphWheel(3) }, "n", "a wheel needs at least 4 vertices"},
		{func() (Graph, error) { return GraphHypercube(6) }, "d", "must be at most 5"},
		{func() (Graph, error) { return GraphGrid(5, 7) }, "r", "r * c must be at most MAX_VERTICES"},
		{func() (Graph, error) { return GraphCompleteBipartite(20, 13) }, "a", "a + b must be at most MAX_VERTICES"},
		{func() (Graph, error) { return GraphGrid(int(^uint(0)>>1), 2) }, "r", "r * c must be at most MAX_VERTICES"},
		{func() (Graph, error) { return GraphEmpty(-1) }, "n", "must be at most MAX_VERTICES"},
	} {
		_, err := tc.build()
		var got *InvalidInputError
		if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &got) || got.Name != tc.name || got.Reason != tc.reason {
			t.Fatalf("%s: %v", tc.name, err)
		}
	}
}

func TestGraphFamiliesHaveTheirSizes(t *testing.T) {
	bip, err := GraphCompleteBipartite(3, 4)
	bip = graphOK(t, bip, err)
	grid, err := GraphGrid(3, 4)
	grid = graphOK(t, grid, err)
	for _, tc := range []struct {
		g    Graph
		n, m int
	}{
		{graphMake(t, GraphPath, 6), 6, 5},
		{graphMake(t, GraphCycle, 5), 5, 5},
		{graphMake(t, GraphComplete, 32), 32, 496},
		{bip, 7, 12},
		{graphMake(t, GraphStar, 6), 6, 5},
		{graphMake(t, GraphWheel, 6), 6, 10},
		{graphMake(t, GraphHypercube, 5), 32, 80},
		{grid, 12, 17},
		{GraphPetersen(), 10, 15},
		{graphMake(t, GraphPath, 0), 0, 0},
	} {
		count := 0
		it := tc.g.Edges()
		for e, ok := it.Next(); ok; e, ok = it.Next() {
			count++
			graphCheck(t, !(e[0] >= e[1] || !tc.g.HasEdge(e[1], e[0])), "edge symmetry")
		}
		if tc.g.Order() != tc.n || tc.g.Size() != tc.m || count != tc.m {
			t.Fatalf("family: %v", tc)
		}
		for v := 0; v < tc.n; v++ {
			graphCheck(t, !(tc.g.Neighbors(v)&bit(v) != 0), "loop")
		}
	}
	for v := 0; v < 10; v++ {
		graphCheck(t, !(GraphPetersen().Degree(v) != 3), "Petersen degree")
	}
	graphCheck(t, !(!graphMake(t, GraphCycle, 4).HasEdge(0, 3) || !graphMake(t, GraphWheel, 5).HasEdge(1, 4)), "closing edges")
}

func TestGraphEditsAndComplementAndAccessors(t *testing.T) {
	p := graphMake(t, GraphPath, 4)
	c := graphMake(t, GraphCycle, 4)
	k := graphMake(t, GraphComplete, 32)
	for _, tc := range []struct{ got, want Graph }{
		{p.WithEdge(0, 3), c},
		{p.WithoutVertex(0), graphMake(t, GraphPath, 3)},
		{p.WithoutVertex(9), p},
		{c.Contract(0, 1), graphMake(t, GraphComplete, 3)},
		{graphMake(t, GraphComplete, 4).Contract(3, 2), graphMake(t, GraphComplete, 3)},
		{k.WithoutVertex(31), graphMake(t, GraphComplete, 31)},
		{k.WithoutVertex(0), graphMake(t, GraphComplete, 31)},
		{p.WithEdge(0, 0), p},
		{p.WithEdge(-1, 2), p},
		{p.WithEdge(0, 32), p},
		{p.Contract(0, 0), p},
		{p.Contract(0, 40), p},
		{p.WithoutEdge(0, 40), p},
		{p.Complement().Complement(), p},
	} {
		graphCheck(t, !(tc.got != tc.want), "graph edit")
	}
	g, err := GraphFromEdges(4, [][2]int{{0, 1}, {2, 3}})
	g = graphOK(t, g, err)
	graphCheck(t, !(p.WithoutEdge(1, 2).Size() != 2 || g.Complement().Size() != 4 || g.VertexSet() != 15 || g.Neighbors(40) != 0 || g.Degree(40) != 0 || g.HasEdge(0, 40) || k.Complement().Size() != 0), "accessors")
	it := graphMake(t, GraphComplete, 3).Edges()
	for _, want := range [][2]int{{0, 1}, {0, 2}, {1, 2}} {
		got, ok := it.Next()
		graphCheck(t, !(!ok || got != want), "iteration order")
	}
	for i := 0; i < 2; i++ {
		_, ok := it.Next()
		graphCheck(t, !ok, "exhaustion")
	}
}

func TestGraphFixtureReplay(t *testing.T) {
	for _, file := range []string{"exact.tsv", "values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read("../tests/fixtures/" + file)
		if err != nil {
			t.Fatal(err)
		}
		count := 0
		for _, row := range table.Rows {
			text := row[table.Col("graph")]
			if text == "-" {
				continue
			}
			parts := strings.SplitN(text, ":", 2)
			n := graphInt(t, parts[0])
			edges := [][2]int{}
			if parts[1] != "" {
				for _, pair := range strings.Split(parts[1], ",") {
					uv := strings.Split(pair, "-")
					u, v := graphInt(t, uv[0]), graphInt(t, uv[1])
					edges = append(edges, [2]int{u, v})
				}
			}
			g, err := GraphFromEdges(n, edges)
			g = graphOK(t, g, err)
			got := [][2]int{}
			it := g.Edges()
			for e, ok := it.Next(); ok; e, ok = it.Next() {
				got = append(got, e)
			}
			if g.Order() != n || g.Size() != len(edges) || !reflect.DeepEqual(got, edges) || g.Complement().Complement() != g {
				t.Fatalf("%s: %s", file, text)
			}
			count++
		}
		t.Logf("%s graph replay: %d rows checked", file, count)
	}
}

func TestGraphFloatHelpers(t *testing.T) {
	type single float32
	graphCheck(t, !(!is32[single]() || is32[float64]() || math.Float64bits(float64(epsilon[float32]())) != math.Float64bits(math.Ldexp(1, -23)) || math.Float64bits(epsilon[float64]()) != math.Float64bits(math.Ldexp(1, -52))), "precision")
	graphCheck(t, !(math.Float64bits(float64(sqrt(float32(9)))) != math.Float64bits(3) || math.Float64bits(sqrt(2.0)) != math.Float64bits(math.Sqrt2) || math.Float64bits(abs(math.Copysign(0, -1))) != 0), "float wrappers")
	graphCheck(t, !(math.Float64bits(float64(fromF64[float32](0.5))) != math.Float64bits(0.5) || math.Float64bits(fromUsize[float64](^uint(0))) != math.Float64bits(float64(math.MaxUint32)) || math.Float64bits(toF64(fromU32[float32](7))) != math.Float64bits(7)), "conversions")
	graphCheck(t, !(!isFinite(1.0) || isFinite(math.NaN()) || isFinite(math.Inf(1)) || isFinite(math.Inf(-1))), "finite")
	graphCheck(t, !(checkOut(make([]float32, 4), 3) != nil || checkOut([]float64{}, 0) != nil), "valid output")
	var invalid *InvalidInputError
	graphCheck(t, !(!errors.As(checkOut(make([]float64, 2), 3), &invalid) || invalid.Name != "out" || invalid.Reason != "must hold at least one value per vertex"), "short output")
}

func graphCheck(t *testing.T, ok bool, message string) {
	t.Helper()
	if !ok {
		t.Fatal(message)
	}
}

func graphInt(t *testing.T, text string) int {
	t.Helper()
	v, err := strconv.Atoi(text)
	if err != nil {
		t.Fatal(err)
	}
	return v
}
