package graphinvariants

import (
	"errors"
	"math"
	"slices"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/graph-invariants/internal/fixture"
)

func graphValue[T any](value T, err error) T {
	if err != nil {
		panic(err)
	}
	return value
}

func TestGraphConstructorsCheckTheirInputs(t *testing.T) {
	graphValue(GraphEmpty(MaxVertices))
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
		graphReject(t, "graph property", !errors.Is(err, ErrInvalidInput) || !errors.As(err, &got) || got.Name != tc.name || got.Reason != tc.reason)
	}
}

func TestGraphFamiliesHaveTheirSizes(t *testing.T) {
	graphs := []Graph{graphValue(GraphPath(6)), graphValue(GraphCycle(5)), graphValue(GraphComplete(32)), graphValue(GraphCompleteBipartite(3, 4)), graphValue(GraphStar(6)), graphValue(GraphWheel(6)), graphValue(GraphHypercube(5)), graphValue(GraphGrid(3, 4)), GraphPetersen(), graphValue(GraphPath(0))}
	orders, sizes := []int{6, 5, 32, 7, 6, 6, 32, 12, 10, 0}, []int{5, 5, 496, 12, 5, 10, 80, 17, 15, 0}
	for i, g := range graphs {
		n, m := orders[i], sizes[i]
		count := 0
		it := g.Edges()
		for e, ok := it.Next(); ok; e, ok = it.Next() {
			count++
			graphReject(t, "edge symmetry", e[0] >= e[1] || !g.HasEdge(e[1], e[0]))
		}
		graphReject(t, "graph property", g.Order() != n || g.Size() != m || count != m)
		for v := 0; v < n; v++ {
			graphReject(t, "loop", g.Neighbors(v)&bit(v) != 0)
		}
	}
	for v := 0; v < 10; v++ {
		graphReject(t, "Petersen degree", ptr(GraphPetersen()).Degree(v) != 3)
	}
	graphReject(t, "closing edges", !ptr(graphValue(GraphCycle(4))).HasEdge(0, 3) || !ptr(graphValue(GraphWheel(5))).HasEdge(1, 4))
}

func TestGraphEditsAndComplementAndAccessors(t *testing.T) {
	p, c, k := graphValue(GraphPath(4)), graphValue(GraphCycle(4)), graphValue(GraphComplete(32))
	graphReject(t, "graph edits",
		p.WithEdge(0, 3) != c, p.WithoutVertex(0) != graphValue(GraphPath(3)), p.WithoutVertex(9) != p,
		c.Contract(0, 1) != graphValue(GraphComplete(3)), ptr(graphValue(GraphComplete(4))).Contract(3, 2) != graphValue(GraphComplete(3)),
		k.WithoutVertex(31) != graphValue(GraphComplete(31)), k.WithoutVertex(0) != graphValue(GraphComplete(31)),
		p.WithEdge(0, 0) != p, p.WithEdge(-1, 2) != p, p.WithEdge(0, 32) != p, p.Contract(0, 0) != p, p.Contract(0, 40) != p, p.WithoutEdge(0, 40) != p, ptr(p.Complement()).Complement() != p)

	g := graphValue(GraphFromEdges(4, [][2]int{{0, 1}, {2, 3}}))
	graphReject(t, "accessors", ptr(p.WithoutEdge(1, 2)).Size() != 2 || ptr(g.Complement()).Size() != 4 || g.VertexSet() != 15 || g.Neighbors(40) != 0 || g.Degree(40) != 0 || g.HasEdge(0, 40) || ptr(k.Complement()).Size() != 0)
	it := ptr(graphValue(GraphComplete(3))).Edges()
	for _, want := range [][2]int{{0, 1}, {0, 2}, {1, 2}} {
		got, ok := it.Next()
		graphReject(t, "iteration order", !ok || got != want)
	}
	for i := 0; i < 2; i++ {
		_, ok := it.Next()
		graphReject(t, "exhaustion", ok)
	}
}

func TestGraphFixtureReplay(t *testing.T) {
	for _, file := range []string{"exact.tsv", "values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read("testdata/fixtures/" + file)
		graphReject(t, "fixture read", err != nil)
		count := 0
		for _, row := range table.Rows {
			text := row[table.Col("graph")]
			if text == "-" {
				continue
			}
			parts := strings.FieldsFunc(text, func(r rune) bool { return r == ':' || r == '-' || r == ',' })
			n := graphValue(strconv.Atoi(parts[0]))
			edges := [][2]int{}
			for i := 1; i < len(parts); i += 2 {
				edges = append(edges, [2]int{graphValue(strconv.Atoi(parts[i])), graphValue(strconv.Atoi(parts[i+1]))})
			}
			g := graphValue(GraphFromEdges(n, edges))
			got := [][2]int{}
			it := g.Edges()
			for e, ok := it.Next(); ok; e, ok = it.Next() {
				got = append(got, e)
			}
			graphReject(t, "graph property", g.Order() != n || g.Size() != len(edges) || !slices.Equal(got, edges) || ptr(g.Complement()).Complement() != g)
			count++
		}
		t.Logf("%s graph replay: %d rows checked", file, count)
	}
}

func TestGraphFloatHelpersAndBits(t *testing.T) {
	graphReject(t, "bit helpers", lowBits(0) != 0 || lowBits(3) != 7 || lowBits(32) != math.MaxUint32 || bit(31) != 1<<31 || bit(32) != 0 || lowest(8) != 3 || lowest(0) != 32)
	type single float32
	graphReject(t, "precision", !is32[single]() || is32[float64]() || math.Float64bits(float64(epsilon[float32]())) != math.Float64bits(math.Ldexp(1, -23)) || math.Float64bits(epsilon[float64]()) != math.Float64bits(math.Ldexp(1, -52)))
	graphReject(t, "float wrappers", math.Float64bits(float64(sqrt(float32(9)))) != math.Float64bits(3) || math.Float64bits(sqrt(2.0)) != math.Float64bits(math.Sqrt2) || math.Float64bits(abs(math.Copysign(0, -1))) != 0)
	graphReject(t, "conversions", math.Float64bits(float64(fromF64[float32](0.5))) != math.Float64bits(0.5) || math.Float64bits(fromUsize[float64](^uint(0))) != math.Float64bits(float64(math.MaxUint32)) || math.Float64bits(toF64(fromU32[float32](7))) != math.Float64bits(7))
	graphReject(t, "finite", !isFinite(1.0) || isFinite(math.NaN()) || isFinite(math.Inf(1)) || isFinite(math.Inf(-1)))
	graphReject(t, "valid output", checkOut(make([]float32, 4), 3) != nil || checkOut([]float64{}, 0) != nil)
	var invalid *InvalidInputError
	graphReject(t, "short output", !errors.As(checkOut(make([]float64, 2), 3), &invalid) || invalid.Name != "out" || invalid.Reason != "must hold at least one value per vertex")
}

func graphReject(t *testing.T, message string, failures ...bool) {
	t.Helper()
	for _, bad := range failures {
		if bad {
			t.Fatal(message)
		}
	}
}
func ptr[T any](v T) *T { return &v }
