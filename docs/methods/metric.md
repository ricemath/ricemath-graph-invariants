# Methods of the module metric

Each section says what the code does. See docs/bibliography/README.md.

All the distances come from one helper, `distances(g, s)`: a breadth-first search by layers on vertex bit sets. It starts with `seen = {s}`, `frontier = {s}`, `depth = 0`. Each round it writes `depth` for the vertices of the frontier, takes the union of their neighbours, removes `seen` to get the next frontier, and adds 1 to `depth`. A vertex that is not reached keeps `usize::MAX`. There are at most 32 layers.

## component_count

What it calculates: the number of connected components (0 for the graph with no vertex).

Definition: a connected component is a largest set of vertices that are joined to each other by paths. Two vertices are in one component exactly when the distance between them is finite.

Steps the code does: while some vertex is not yet taken, it runs `distances` from the lowest such vertex, removes every vertex with a finite distance from the remaining set, and adds 1 to the count.

Range and errors: the order is at most 32. The function does not fail.

## diameter

What it calculates: the largest distance between two vertices (the largest eccentricity).

Definition: `diam(G) = max over u, v of d(u, v)` for a connected graph, `d` the length of a shortest path.

Steps the code does: `distance_stats` runs `distances` from each vertex, takes the largest finite distance for each source (its eccentricity), and returns the largest of these values. One vertex gives 0.

Range and errors: `Error::NoValue` for the graph with no vertex and for a graph that is not connected. The order is at most 32.

## radius

What it calculates: the smallest eccentricity of a vertex.

Definition: `rad(G) = min over v of ecc(v)`, `ecc(v) = max over u of d(v, u)`.

Steps the code does: the same pass as `diameter` (`distance_stats`); it returns the smallest eccentricity found.

Range and errors: `Error::NoValue` for the graph with no vertex and for a graph that is not connected. The order is at most 32.

## wiener_index

What it calculates: the sum of the distances over all unordered pairs of vertices.

Definition: `W(G) = sum over {u, v}, u != v, of d(u, v)` for a connected graph.

Steps the code does: the same pass as `diameter`; for each source it adds the distance to every vertex with a larger number, so each pair is counted once, using checked `u64` addition.

Range and errors: `Error::NoValue` for the graph with no vertex and for a graph that is not connected; `Error::NoValue` (the helper `overflow`) if the sum does not fit `u64` (it cannot for 32 vertices, since there are 496 pairs of distance at most 31). The order is at most 32.

## girth

What it calculates: the length of a shortest cycle.

Derivation: Let `g` be the girth. A cycle of length `g` contains an edge `uv`; the rest of the cycle is a path of `g - 1` edges from `u` to `v` in `G - uv`, so `1 + d_(G-uv)(u, v) <= g` for that edge. Conversely, for each edge `uv`, a shortest path from `u` to `v` in `G - uv` has no repeated vertex and, with the edge `uv`, forms a cycle of length `1 + d_(G-uv)(u, v)`, which is at least `g`. So `g` is the smallest value of `1 + d_(G-uv)(u, v)` over the edges `uv` for which the distance is finite.

Steps the code does: for each edge `[u, v]` it builds `g.without_edge(u, v)`, runs `distances` from `u`, and when `v` is reached it takes `d + 1` as a candidate; it returns the smallest candidate.

Range and errors: `Error::NoValue` for a graph with no cycle (a forest, the graph with no vertex included). The order is at most 32. The function never fails otherwise.

## triangle_count

What it calculates: the number of triangles (sets of three vertices that are all joined).

Derivation: A triangle with vertices `a < b < c` has the edge `[a, b]` (the edge iterator gives each edge once as `[u, v]` with `u < v`) and the third vertex `c` is a common neighbour of `a` and `b` that is larger than `b`. At the edge `[a, c]` the third vertex `b` is not larger than `c`, and at `[b, c]` the third vertex `a` is not larger than `c`. So each triangle is counted exactly once, at its two smallest vertices, and each counted pair `(edge, w)` is a triangle.

Steps the code does: for each edge `[u, v]` it counts the bits of `N(u) & N(v) & !low_bits(v + 1)` (common neighbours above `v`) and adds the counts.

Range and errors: the order is at most 32. The function does not fail.

## eccentricity

What it calculates: the largest distance from the vertex `v` to any vertex.

Definition: `ecc(v) = max over u of d(v, u)`.

Steps the code does: if `v >= order` it returns `Error::InvalidInput` (name `v`). It runs `distances` from `v` and takes the largest value over the vertices of the graph; `usize::MAX` means the graph is not connected.

Range and errors: `Error::InvalidInput` when `v` is not a vertex; `Error::NoValue` when a vertex cannot be reached from `v`. The order is at most 32.

## center

What it calculates: the set of vertices with the smallest eccentricity (the vertices whose eccentricity equals the radius), as a `u32` bit set.

Definition: `center(G) = { v : ecc(v) = rad(G) }`.

Steps the code does: `extremal_vertices(g, true)` computes `radius(g)`, then sets the bit of each vertex `v` with `eccentricity(g, v) == radius`.

Range and errors: `Error::NoValue` for the graph with no vertex and for a graph that is not connected. The order is at most 32.

## periphery

What it calculates: the set of vertices with the largest eccentricity (the vertices whose eccentricity equals the diameter), as a `u32` bit set.

Definition: `periphery(G) = { v : ecc(v) = diam(G) }`.

Steps the code does: `extremal_vertices(g, false)` computes `diameter(g)`, then sets the bit of each vertex whose eccentricity equals it.

Range and errors: `Error::NoValue` for the graph with no vertex and for a graph that is not connected. The order is at most 32.

## is_bipartite

What it calculates: whether the vertex set splits into two classes so that no edge has both end points in one class.

Derivation: Claim: `G` is bipartite exactly when it has no odd cycle. A bipartite graph has no odd cycle, because a cycle alternates between the two classes, so its length is even. Conversely let `G` have no odd cycle, and let `s` be a vertex. If an edge `uv` had `d(s, u) = d(s, v) = a`, the shortest path from `s` to `u`, the edge `uv` and the shortest path from `v` to `s` form a closed walk of odd length `2a + 1`; a closed walk of odd length contains an odd cycle (see `odd_girth`). So no such edge exists, and since the distances of the end points of an edge differ by at most 1, they differ by exactly 1. Then the parity of `d(s, x)` is a proper two-colouring of the component of `s`; do the same for each component.

Steps the code does: it returns true exactly when `odd_girth(g)` is an error, that is when the graph has no odd cycle.

Range and errors: the order is at most 32. The function does not fail; the graph with no vertex is bipartite.

## odd_girth

What it calculates: the length of a shortest odd cycle.

Derivation: Fact: a closed walk of odd length contains an odd cycle of at most that length (if a vertex repeats, split the walk there into two closed walks that are shorter; one of them has odd length; repeat until no vertex repeats). Let `c = 2h + 1` be the odd girth. Upper side: if a source `s` and an edge `uv` have `d(s, u) = d(s, v) = a`, then the shortest paths from `s` and the edge form a closed walk of length `2a + 1`, so `c <= 2a + 1`; hence every candidate that the code takes is at least `c`. Lower side: let `C` be a shortest odd cycle (length `2h + 1`) and `s` a vertex of `C`. If some vertex `x` of `C` has `d_G(s, x)` less than its distance along `C`, which is `min(p, q)` for the two arcs with `p + q = 2h + 1`, take a shortest path `P` of length `l < min(p, q)`; one of the closed walks `P` + arc `p` and `P` + arc `q` has odd length, and its length is at most `l + max(p, q) < p + q = c`, a contradiction with the odd girth. So distances from `s` along `C` are the distances of `G`. Let `u` and `v` be the two adjacent vertices of `C` at distance `h` from `s` along `C`; then `d(s, u) = d(s, v) = h`, and the code takes the candidate `2h + 1 = c`. The smallest candidate is `c`.

Steps the code does: for each source `s` it runs `distances`, and for each edge `[u, v]` with equal finite distances `a` from `s` it takes `2a + 1`; it returns the smallest candidate.

Range and errors: `Error::NoValue` for a graph with no odd cycle. The order is at most 32.

## hyper_wiener_index

What it calculates: the sum over unordered vertex pairs of `(d^2 + d) / 2`, with `d` the distance of the pair (the hyper-Wiener index).

Definition: `WW(G) = sum over {u, v}, u != v, of (d(u, v)^2 + d(u, v)) / 2` for a connected graph. Each term is a whole number, because `d^2 + d = d (d + 1)` is even.

Steps the code does: `weighted_distances(g, 0)` runs `distances` from each vertex, and for each pair `u < v` adds `(d * d + d) / 2` with checked `u64` operations.

Range and errors: `Error::NoValue` for the graph with no vertex and for a graph that is not connected; `Error::NoValue` (the helper `overflow`) if a checked operation fails. The order is at most 32.

## degree_distance

What it calculates: the sum over unordered vertex pairs of `(deg u + deg v) d(u, v)` (the degree distance).

Definition: `DD(G) = sum over {u, v}, u != v, of (deg(u) + deg(v)) d(u, v)` for a connected graph.

Steps the code does: `weighted_distances(g, 1)`: for each pair `u < v` it adds `(deg u + deg v) * d` with checked `u64` operations; the degrees are the bit counts of the neighbour sets.

Range and errors: `Error::NoValue` for the graph with no vertex and for a graph that is not connected; `Error::NoValue` (the helper `overflow`) if a checked operation fails. The order is at most 32.

## gutman_index

What it calculates: the sum over unordered vertex pairs of `deg(u) deg(v) d(u, v)` (the Gutman index).

Definition: `Gut(G) = sum over {u, v}, u != v, of deg(u) deg(v) d(u, v)` for a connected graph.

Steps the code does: `weighted_distances(g, 2)`: for each pair `u < v` it adds `deg u * deg v * d` with checked `u64` operations.

Range and errors: `Error::NoValue` for the graph with no vertex and for a graph that is not connected; `Error::NoValue` (the helper `overflow`) if a checked operation fails. The order is at most 32.
