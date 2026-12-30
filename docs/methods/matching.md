# Methods of the module matching

Each section says what the code does. See docs/bibliography/README.md.

## matching_polynomial

What it calculates: the polynomial `mu(G, x) = sum_k (-1)^k m_k x^(n-2k)`, where `n` is the order and `m_k` is the number of matchings of `k` edges (sets of `k` edges with no common end point). It has integer coefficients, is monic of degree `n`, and the graph with no vertex gives 1.

Equation: `mu(S) = x mu(S - v) - sum over u in N(v) & S of mu(S - v - u)`, `mu(empty set) = 1`, where `S` is a vertex set, `v` is its lowest vertex and `mu(S)` is the polynomial of the graph induced on `S`.

Steps the code does: `polynomial_on(g, set)` returns 1 for the empty set. Otherwise it takes `v`, the lowest vertex of `set`, and calls itself on `set - v`; it stores that result shifted up by one degree (multiplied by `x`). For each neighbour `u` of `v` inside `set - v` it calls itself on `set - v - u` and subtracts that result, degree by degree. The depth of the recursion is at most `n`, and the cost grows exponentially.

Derivation: Let `m_k(S)` be the number of matchings of `k` edges in the graph induced on `S`, and `mu(S) = sum_k (-1)^k m_k(S) x^(|S|-2k)`. Fix the lowest vertex `v` of `S`. A matching of `k` edges either leaves `v` uncovered or covers it by one edge `vu` with `u` in `N(v) & S`. The first kind is a matching of `k` edges of `S - v`, and it has `|S| - 2k = (|S| - 1 - 2k) + 1` as its exponent, so these terms sum to `x mu(S - v)`. The second kind is the edge `vu` plus a matching of `k - 1` edges of `S - v - u`, and its term is `(-1)^k x^(|S|-2k) = -(-1)^(k-1) x^((|S|-2)-2(k-1))`; so these terms sum to `- sum_u mu(S - v - u)`. Each matching is in exactly one of these classes (by whether it covers `v` and by the other end of the edge at `v`), so the recurrence holds. For the empty set the only matching has 0 edges, so `mu = x^0 = 1`.

Range and errors: the order is at most 32 (a `Graph` holds at most 32 vertices). The function does not fail. A coefficient is below `32! < 2^118` in absolute value, so `i128` does not overflow.

## perfect_matching_count

What it calculates: the number of perfect matchings of `G` (sets of edges that cover each vertex exactly once): 0 for an odd order, 1 for the graph with no vertex.

Equation: `pm(S) = sum over u in N(v) & S of pm(S - v - u)`, `pm(empty set) = 1`, `v` the lowest vertex of `S`.

Steps the code does: if the order is odd it returns 0. Otherwise `perfect_on(g, set)` returns 1 for the empty set, and else it adds `perfect_on(g, set - v - u)` for each neighbour `u` of the lowest vertex `v` inside `set - v`. A vertex set with no neighbour of `v` gives the sum 0.

Derivation: In a perfect matching of the graph induced on `S`, the vertex `v` is covered by exactly one edge `vu`, with `u` in `N(v) & S`. Removing `v` and `u` leaves a perfect matching of `S - v - u`, and each perfect matching of `S - v - u` with the edge `vu` gives one of `S`. This gives one-to-one match between the perfect matchings of `S` with `vu` in them and the perfect matchings of `S - v - u`. The sets for different `u` are disjoint, so the counts add. For the empty set there is one matching, the empty one. An odd set has no perfect matching because each edge covers two vertices.

Range and errors: the order is at most 32. The function does not fail. The count is below `32! < 2^118`, so `u128` does not overflow.

## matching_number

What it calculates: the largest number of edges in a matching of `G` (the matching number `nu(G)`).

Equation: `nu(S) = max( nu(S - v), max over u in N(v) & S of 1 + nu(S - v - u) )`, `nu(empty set) = 0`, `v` the lowest vertex of `S`.

Steps the code does: `nu_on(g, set)` returns 0 for the empty set. It takes `bound = |set| / 2` (rounded down), the greatest possible value. It tries each neighbour `u` of `v` in `set - v`, keeps the largest `1 + nu_on(set - v - u)`, and stops the loop as soon as the value reaches `bound`. If the value is still below `bound`, it also tries `nu_on(set - v)` (`v` unmatched) and keeps the larger value.

Derivation: A maximum matching of the graph induced on `S` either leaves `v` uncovered, which gives a matching of `S - v` of the same size, or covers `v` by an edge `vu`, which leaves a matching of `S - v - u` with one edge fewer. Conversely each matching of `S - v` is a matching of `S`, and each matching of `S - v - u` with the edge `vu` added is one of `S`. So `nu(S)` is the maximum over these cases, which is the equation. A matching has no more than `|S| / 2` edges, so a value that reaches `bound` cannot grow, and the code can skip the other cases without a change of the result.

Range and errors: the order is at most 32. The function does not fail. The running time can be exponential.

## maximum_matching

What it calculates: one maximum matching of `G`, written as pairs `[v, u]` into the slice `out`; it returns the number of pairs.

Steps the code does: if `out` has fewer than `order / 2` slots it returns `Error::InvalidInput` (name `out`). It computes `target = nu_on(g, all vertices)`. While `target > 0`: it takes the lowest vertex `v` of the remaining set. If `nu_on(set - v)` equals `target`, it removes `v` and goes on. Otherwise it finds the first neighbour `u` (lowest first) with `1 + nu_on(set - v - u) == target`, writes `[v, u]` into the next slot, lowers `target` by one and removes both vertices.

Derivation: Let `target = nu(S)`. If `nu(S - v) = target`, a maximum matching of `S - v` is a maximum matching of `S`, so `v` can be dropped. Otherwise `nu(S - v) < target`, so each maximum matching of `S` covers `v` (by the equation of `matching_number`), by an edge `vu` with `1 + nu(S - v - u) = target`; such a `u` exists. The edge is in some maximum matching of `S`, and the rest is a matching of size `target - 1` of `S - v - u`, which is the new `target` after the step. By induction the pairs written form a matching of `nu(G)` edges: they use disjoint vertices, because each step removes both end points.

Range and errors: the order is at most 32. `Error::InvalidInput` when `out` is too short. The pairs after the returned count are not written.

## hosoya_index

What it calculates: the number of matchings of `G` of any size, the empty matching included (`Z(G) = sum_k m_k`).

Definition: the Hosoya index is the total number of matchings, `Z(G) = sum_k m_k`, where `m_k` is the number of matchings of `k` edges. The graph with no edge gives 1.

Steps the code does: it takes the coefficients of `matching_polynomial(g)` and adds their absolute values. The coefficient of `x^(n-2k)` is `(-1)^k m_k`, so its absolute value is `m_k`; the sum is `Z(G)`.

Range and errors: the order is at most 32. The function does not fail. Each `m_k` is below `2^118` (the bound in the code of `matching_polynomial`) and there are at most 17 terms, so the sum is below `2^123` and fits `u128`.

## edge_cover_number

What it calculates: the least number of edges that cover every vertex (an edge cover). A graph with an isolated vertex has none.

Equation: `rho(G) = n - nu(G)` when `G` has no isolated vertex.

Steps the code does: if some vertex has degree 0 it returns `Error::NoValue`. Otherwise it returns `order - matching_number(g)`.

Derivation: Let `M` be a maximum matching, with `nu` edges. It covers `2 nu` vertices. The `n - 2 nu` other vertices each have an edge (no vertex is isolated); add one such edge for each of them. The `M` edges and these edges cover all vertices, and there are `nu + (n - 2 nu) = n - nu` of them, so `rho <= n - nu`. Conversely let `C` be a smallest edge cover with `c` edges. No edge of `C` can be removed, so each edge of `C` has an end point that no other edge of `C` covers. Then `C` has no path of three edges and no cycle (the middle edge of a path of three, or an edge of a cycle, could be removed). So the components of `(V, C)` are stars, and a graph that is a forest with all `n` vertices in its components has `n - c` components. One edge of each star makes a matching of `n - c` edges, so `nu >= n - c`, that is `c >= n - nu`. Hence `rho = n - nu`.

Range and errors: the order is at most 32. `Error::NoValue` for a graph with an isolated vertex (this includes the graph with one vertex, but the graph with no vertex gives 0).
