package graphinvariants

import "math/bits"

// MaxVertices is the maximum order, in vertices, of a Graph.
const MaxVertices = 32

// Graph is a simple undirected graph on vertices 0..n; its zero value has no vertices.
// Bit v of adj[u] represents {u,v}; copies have independent fixed-size storage.
type Graph struct {
	n   int
	adj [MaxVertices]uint32
}

func lowBits(n int) uint32 { return ^uint32(0) >> max(0, MaxVertices-n) }
func bit(v int) uint32 {
	if v < 0 {
		return 0
	}
	return uint32(1) << v
}
func lowest(set uint32) int { return bits.TrailingZeros32(set) }

// GraphEmpty constructs n isolated vertices; InvalidInputError names n outside 0..32.
func GraphEmpty(n int) (Graph, error) {
	if n < 0 || n > MaxVertices {
		return Graph{}, &InvalidInputError{"n", "must be at most MAX_VERTICES"}
	}
	return Graph{n: n}, nil
}

// GraphFromEdges constructs n vertices with undirected endpoint pairs. Checks n,
// then edges in order: range, loop, repeat; InvalidInputError names n or edges.
func GraphFromEdges(n int, edges [][2]int) (Graph, error) {
	g, err := GraphEmpty(n)
	if err != nil {
		return Graph{}, err
	}
	for _, e := range edges {
		u, v := e[0], e[1]
		reason := ""
		switch {
		case u < 0 || v < 0 || u >= n || v >= n:
			reason = "a vertex is out of range"
		case u == v:
			reason = "a loop is not allowed"
		case g.HasEdge(u, v):
			reason = "an edge is repeated"
		}
		if reason != "" {
			return Graph{}, &InvalidInputError{"edges", reason}
		}
		g.join(u, v)
	}
	return g, nil
}
func (g *Graph) join(u, v int) { g.adj[u] |= bit(v); g.adj[v] |= bit(u) }

// Order returns n, in vertices, including isolated vertices; it cannot fail.
func (g Graph) Order() int { return g.n }

// Size returns half the degree sum, in edges; it cannot fail.
func (g Graph) Size() int {
	total := 0
	for _, a := range g.adj {
		total += bits.OnesCount32(a)
	}
	return total / 2
}

// HasEdge tests {u,v}; out-of-range labels return false without error.
func (g Graph) HasEdge(u, v int) bool { return g.Neighbors(u)&bit(v) != 0 }

// Neighbors returns the adjacency bitset of v, or zero out of range; no errors.
func (g Graph) Neighbors(v int) uint32 {
	if v < 0 || v >= MaxVertices {
		return 0
	}
	return g.adj[v]
}

// Degree counts incident edges, or zero out of range; no errors.
func (g Graph) Degree(v int) int { return bits.OnesCount32(g.Neighbors(v)) }

// VertexSet returns the low n bits set, representing vertices; no errors.
func (g Graph) VertexSet() uint32 { return lowBits(g.n) }

// Complement reverses adjacency of distinct vertices, retaining n; no errors.
func (g Graph) Complement() Graph {
	h := Graph{n: g.n}
	for v := 0; v < g.n; v++ {
		h.adj[v] = g.VertexSet() &^ g.Neighbors(v) &^ bit(v)
	}
	return h
}

// Edges iterates pairs u<v in lexicographic order; no errors. Its precision
// parameter is float64 by default because vertex labels are integers.
func (g Graph) Edges() Edges[float64] {
	return Edges[float64]{g: g, rest: g.Neighbors(0) &^ lowBits(1)}
}

// WithoutEdge removes {u,v} from a copy, ignoring absent edges; no errors.
func (g Graph) WithoutEdge(u, v int) Graph {
	if u >= 0 && u < MaxVertices {
		g.adj[u] &^= bit(v)
	}
	if v >= 0 && v < MaxVertices {
		g.adj[v] &^= bit(u)
	}
	return g
}

// WithEdge adds {u,v} to a copy; loops and invalid labels leave it unchanged.
func (g Graph) WithEdge(u, v int) Graph {
	if u >= 0 && v >= 0 && u != v && u < g.n && v < g.n {
		g.join(u, v)
	}
	return g
}

// WithoutVertex deletes v and shifts higher labels down one; invalid v is ignored.
func (g Graph) WithoutVertex(v int) Graph {
	if v < 0 || v >= g.n {
		return g
	}
	h := Graph{n: g.n - 1}
	slot := 0
	for w := 0; w < g.n; w++ {
		if w != v {
			b := g.Neighbors(w)
			h.adj[slot] = (b & lowBits(v)) | ((b >> (v + 1)) << v)
			slot++
		}
	}
	return h
}

// Contract merges higher endpoint into lower, then deletes it; invalid or equal
// labels leave the graph unchanged. Parallel edges coalesce; loops disappear.
func (g Graph) Contract(u, v int) Graph {
	a, b := min(u, v), max(u, v)
	if a < 0 || a == b || b >= g.n {
		return g
	}
	merged := (g.Neighbors(a) | g.Neighbors(b)) &^ bit(a) &^ bit(b)
	for w := 0; w < g.n; w++ {
		if merged&bit(w) != 0 {
			g.join(a, w)
		}
	}
	return g.WithoutVertex(b)
}

func graphBuild(n int, edge func(int, int) bool) (Graph, error) {
	g, err := GraphEmpty(n)
	if err != nil {
		return Graph{}, err
	}
	for u := 0; u < n; u++ {
		for v := u + 1; v < n; v++ {
			if edge(u, v) {
				g.join(u, v)
			}
		}
	}
	return g, nil
}

// GraphPath constructs 0-1-...-(n-1), n vertices; invalid n gives InvalidInputError.
func GraphPath(n int) (Graph, error) { return graphBuild(n, func(u, v int) bool { return v == u+1 }) }

// GraphCycle closes the n-vertex path; InvalidInputError names n unless 3<=n<=32.
func GraphCycle(n int) (Graph, error) {
	if n < 3 {
		return Graph{}, &InvalidInputError{"n", "a cycle needs at least 3 vertices"}
	}
	return graphBuild(n, func(u, v int) bool { return v == u+1 || (u == 0 && v == n-1) })
}

// GraphComplete constructs K_n, n(n-1)/2 edges; invalid n gives InvalidInputError.
func GraphComplete(n int) (Graph, error) { return graphBuild(n, func(_, _ int) bool { return true }) }

// GraphCompleteBipartite constructs K_a,b with a*b edges and parts 0..a, a..a+b.
// InvalidInputError names a when either count is negative or their sum exceeds 32.
func GraphCompleteBipartite(a, b int) (Graph, error) {
	if a < 0 || b < 0 || a > MaxVertices || b > MaxVertices-a {
		return Graph{}, &InvalidInputError{"a", "a + b must be at most MAX_VERTICES"}
	}
	return graphBuild(a+b, func(u, v int) bool { return u < a && v >= a })
}

// GraphStar constructs K_1,n-1 with centre 0; InvalidInputError names n outside 1..32.
func GraphStar(n int) (Graph, error) {
	if n < 1 {
		return Graph{}, &InvalidInputError{"n", "a star needs at least 1 vertex"}
	}
	return graphBuild(n, func(u, _ int) bool { return u == 0 })
}

// GraphWheel constructs a hub 0 and rim 1..n-1, 2(n-1) edges; n must be 4..32.
// InvalidInputError names n when its vertex count is invalid.
func GraphWheel(n int) (Graph, error) {
	if n < 4 {
		return Graph{}, &InvalidInputError{"n", "a wheel needs at least 4 vertices"}
	}
	return graphBuild(n, func(u, v int) bool { return u == 0 || v == u+1 || (u == 1 && v == n-1) })
}

// GraphHypercube constructs Q_d on 2^d vertices with one-bit-different labels.
// InvalidInputError names d outside 0..5; d counts dimensions.
func GraphHypercube(d int) (Graph, error) {
	if d < 0 || d > 5 {
		return Graph{}, &InvalidInputError{"d", "must be at most 5"}
	}
	return graphBuild(1<<d, func(u, v int) bool { return bits.OnesCount(uint(u^v)) == 1 })
}

// GraphGrid constructs r*c vertices labelled i*c+j with orthogonal edges.
// InvalidInputError names r for negative counts or a product exceeding 32.
func GraphGrid(r, c int) (Graph, error) {
	if r < 0 || c < 0 || (c != 0 && r > MaxVertices/c) {
		return Graph{}, &InvalidInputError{"r", "r * c must be at most MAX_VERTICES"}
	}
	return graphBuild(r*c, func(u, v int) bool { return (v == u+1 && v%c != 0) || v == u+c })
}

// GraphPetersen constructs the ten-vertex, fifteen-edge graph: outer cycle 0..4,
// spokes i-(i+5), and inner pentagram (5+i)-(5+(i+2)%5); no errors.
func GraphPetersen() Graph {
	g := Graph{n: 10}
	for i := 0; i < 5; i++ {
		g.join(i, (i+1)%5)
		g.join(i, i+5)
		g.join(5+i, 5+(i+2)%5)
	}
	return g
}

// Edges is a snapshot iterator over integer endpoint pairs, independent of T's
// precision. The zero value is exhausted; Next reports exhaustion without error.
type Edges[T Float] struct {
	g    Graph
	u    int
	rest uint32
}

// Next returns the next pair u<v and true, or a zero pair and false at exhaustion.
func (e *Edges[T]) Next() ([2]int, bool) {
	for e.rest == 0 {
		if e.u >= e.g.n {
			return [2]int{}, false
		}
		e.u++
		if e.u >= e.g.n {
			return [2]int{}, false
		}
		e.rest = e.g.Neighbors(e.u) &^ lowBits(e.u+1)
	}
	v := lowest(e.rest)
	e.rest &= e.rest - 1
	return [2]int{e.u, v}, true
}
