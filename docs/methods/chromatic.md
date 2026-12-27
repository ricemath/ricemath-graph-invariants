# Methods of the module chromatic

Each section says what the code does. See docs/bibliography/README.md.

## chromatic_polynomial

What it calculates: the polynomial `P(G, k)` whose value at a whole number `k >= 0` is the number of proper colourings of `G` with `k` colours (a colour for each vertex so that joined vertices differ). It has integer coefficients.

Equation: `P(G, x) = P(G - e, x) - P(G / e, x)` for an edge `e`, with `P(empty graph on n vertices, x) = x^n` and `P(K_n, x) = x (x-1) ... (x-n+1)`.

Steps the code does: if the graph has no edge, it returns `x^n`. If the graph is complete, it returns the falling product (built one factor `(x - step)` at a time). Otherwise it takes the first edge `[u, v]`, calls itself on `G` without that edge and on `G` with `u` and `v` merged (`contract`), and subtracts the second polynomial from the first. There is no iteration or stop rule other than the two base cases; each call has fewer edges or fewer vertices.

Derivation: Let `k` be a whole number and `e = uv` an edge of `G`. A proper colouring of `G - e` either gives `u` and `v` different colours, which is a proper colouring of `G`, or the same colour. The colourings of `G - e` with `u` and `v` in one colour are in one-to-one match with the proper colourings of `G / e` (the merged vertex gets that colour; merged parallel edges are one edge, which does not change which colourings are proper). So `P(G - e, k) = P(G, k) + P(G / e, k)`, which gives `P(G, k) = P(G - e, k) - P(G / e, k)` for every whole `k >= 0`. For a graph without an edge, each of the `n` vertices takes any of the `k` colours: `k^n`. For `K_n`, the vertices in order take `k`, `k-1`, ..., `k-n+1` colours, since each differs from all the earlier ones. A polynomial that agrees with these on all whole `k >= 0` is the same polynomial, and the code builds the same polynomial by the same recursion.

Range and errors: the order is at most 32. The function does not fail. The running time can grow fast with the number of edges.

## chromatic_number

What it calculates: the least `k` such that `G` has a proper colouring with `k` colours.

Definition: the chromatic number is the least number of colours of a proper colouring. The empty graph with no vertex gives 0.

Steps the code does: for `k = 0, 1, 2, ...` up to the order `n`, it runs a backtracking search `colourable(g, k, ...)` and returns the first `k` for which it succeeds (the order `n` if none does, which cannot happen because `n` colours always suffice). The search keeps the colour classes as bit sets. It picks the uncoloured vertex with most colour classes next to it (ties: the larger degree), tries each class that has no neighbour of it, and only one new empty class (`used + 1`), then recurses; it undoes the choice if the recursion fails. Using only one new class is a symmetry cut: the classes are interchangeable, so the search skips equal cases. The search is exhaustive apart from that cut, so it finds a colouring with `k` colours if one exists.

Range and errors: the order is at most 32. The function does not fail. The running time can be exponential.

## line_graph

What it calculates: the line graph `L(G)`: one vertex for each edge of `G`, two joined when the edges share an end point.

Definition: vertex `i` of `L(G)` is edge number `i` in the order of `edges()`. Vertices `i < j` are joined when the two edges have a common end vertex.

Steps the code does: for each pair of edges `i < j` it compares the four end points and adds the edge `ij` when any end point is shared.

Range and errors: if `G` has more than 32 edges, `Error::InvalidInput` (name `g`).

## chromatic_index

What it calculates: the least number of colours for the edges so that edges with a common end point differ.

Definition: an edge colouring of `G` is a proper vertex colouring of `L(G)` (edges that share an end point are joined in `L(G)`). So the chromatic index is `chromatic_number(line_graph(G))`.

Steps the code does: it calls `line_graph` and then `chromatic_number`.

Range and errors: the same error as `line_graph` (more than 32 edges gives `Error::InvalidInput`). A graph with no edge gives 0.

## acyclic_orientation_count

What it calculates: the number of acyclic orientations of `G` (a direction for each edge so that no directed cycle exists).

Equation: the count is `|P(G, -1)|`, where `P` is the chromatic polynomial.

Steps the code does: it builds `chromatic_polynomial(G)`, evaluates it at `-1` with checked `i128` arithmetic (Horner's rule), takes the absolute value and converts it to `u128`.


Range and errors: an overflow gives `Error::NoValue`.

Derivation: let `a(G)` be the number of acyclic orientations. No edge: `a = 1`. A loop: it is a directed cycle in any orientation, `a = 0`. For an edge `e` that is not a loop: each acyclic orientation of `G - e` extends to `e` in one or two ways that stay acyclic. Both directions of `e = uv` are acyclic exactly when `G - e` has no directed path `u` to `v` and none `v` to `u`; such an orientation is an acyclic orientation of `G/e` (a directed cycle through the merged vertex would give a directed path between `u` and `v`) and conversely. So `a(G) = a(G - e) + a(G/e)`. The chromatic polynomial has `P(G, x) = P(G - e, x) - P(G/e, x)`, `P = x^n` with no edge and `P = 0` with a loop. Put `b(G) = (-1)^n P(G, -1)`: with no edge `b = 1`; with a loop `b = 0`; and `b(G) = (-1)^n (P(G - e, -1) - P(G/e, -1)) = b(G - e) + b(G/e)` since `G/e` has `n - 1` vertices. The recursion and the start values equal those of `a`, so `a(G) = (-1)^n P(G, -1) = |P(G, -1)|` (the sign `(-1)^n` is the sign of `P(G, -1)`, as `P(G, -1) = (-1)^n b(G)` with `b >= 0`). The code evaluates `|P(G, -1)|`.

## proper_colouring_count

What it calculates: the number of proper colourings of `G` with `k` colours.

Definition: this is the value `P(G, k)` of the chromatic polynomial at the whole number `k` (see the derivation in `chromatic_polynomial`, where `P(G, k)` is defined as this count).

Steps the code does: it evaluates `chromatic_polynomial(G)` at `k` with checked `i128` arithmetic and converts to `u128`.

Range and errors: an overflow, or a negative value, gives `Error::NoValue`.
