Mutants not caught before this row: 30; killed by this row: 0; listed as equivalent: 30.

# Mutants 9: trees, chromatic, independence, tutte, metric, graph

The input is the list from cargo-mutants 27.1.0 at commit dd7edb4fe3. Each line below was read in the
code of the head; the line numbers have not moved. No mutant shows a fault in the real code.

`tests/mutants_9_trees_chromatic.rs` checks `spanning_tree_count` against Cayley's formula
`n^(n-2)` for `K_2` to `K_28` and against `a^(b-1) b^(a-1)` for `K_{a,b}`, `1 <= a <= b <= 16`. These
counts are above the three Garner primes, so the tests exercise the residue reconstruction. The tests
also checked the mutant `src/trees.rs:134` col 36 by hand: it survives, for the reason given in the table.

## Equivalent mutants (30)

| Location | Mutation | Why no test can see it |
|---|---|---|
| src/chromatic.rs:137 col 53 (colourable) | `\|` to `^` | The colour classes are disjoint vertex sets, so their xor equals their union. |
| src/chromatic.rs:142 col 47 (colourable) | `&` to `^` | The expression only orders the choice of the next vertex; the search is exhaustive over colours, so the order changes time, not the result. |
| src/chromatic.rs:142 col 47 (colourable) | `&` to `\|` | Same as above: a saturation key used only by `max_by_key` for the vertex order. |
| src/chromatic.rs:142 col 64 (colourable) | `!=` to `==` | Same as above: a saturation key used only by `max_by_key` for the vertex order. |
| src/chromatic.rs:202 col 57 (line_graph) | `+` to `*` | `skip(i)` adds the pair `j == i`, and `Graph::with_edge` ignores `u == v`. |
| src/graph.rs:507 col 31 (Graph::without_vertex) | `\|` to `^` | `b & low_bits(v)` holds bits below `v` and `high << v` holds bits at or above `v`; they are disjoint. |
| src/graph.rs:552 col 41 (Graph::contract) | `\|` to `^` | A common neighbour of `a` and `b` dropped from `merged` is already a neighbour of `a`, and `b` is removed. |
| src/graph.rs:923 col 69 (Edges::next) | `+` to `*` | `low_bits(u)` keeps bit `u` in the mask, but `neighbors(u)` never holds bit `u` (`join` comes from `with_edge`, which rejects loops). |
| src/independence.rs:66 col 30 (independence_of) | `\|` to `^` | `bit(v)` is not in `g.neighbors(v)`, so xor equals or. |
| src/independence.rs:270 col 52 (domination_terms) | `^` to `\|` | `bit(v)` is not in `g.neighbors(v)`, so `bit(v) ^ N(v)` equals `bit(v) \| N(v)`. |
| src/independence.rs:368 col 25 (independent_dominating) | `\|` to `^` | `bit(v)` is not in `g.neighbors(v)`, so xor equals or. |
| src/independence.rs:370 col 20 (independent_dominating) | `&` to `^` | `available` is always a subset of `undominated` (a take removes `N[v]` from both, a skip removes `v` only from `available`). So the guard is true; when it is false, the `min` branch gives the same value. |
| src/independence.rs:370 col 20 (independent_dominating) | `&` to `\|` | Same subset fact: `undominated & bit(v)` is already non-zero for every `v` in `available`. |
| src/metric.rs:126 col 18 (distance_stats) | `>` to `<` | Distances are symmetric, so the sum over pairs `v < source` equals the sum over pairs `v > source`. |
| src/metric.rs:126 col 18 (distance_stats) | `>` to `>=` | The added pair `v == source` has distance 0. |
| src/metric.rs:365 col 80 (triangle_count) | `+` to `*` | `low_bits(v)` keeps bit `v`, but bit `v` is never in `neighbors(v)`, so the masked set is the same. |
| src/metric.rs:541 col 18 (weighted_distances) | `<=` to `>` | Pairs `v < u` give the same unordered sum, and the added pair `v == u` has `d = 0`, so every kind adds 0. |
| src/trees.rs:69 col 29 (det_mod) | `%` to `+` | `det` becomes `2p - det` (no u64 overflow, `p < 2^62`), and the next `mul_mod` reduces it modulo `p`. |
| src/trees.rs:75 col 48 (det_mod) | `+` to `*` | `skip(c)` also clears the pivot row `c`, but later columns search pivots only in rows `c + 1..k`, so row `c` is never read again. |
| src/trees.rs:134 col 36 (spanning_tree_count) | `%` to `+` | With precedence this is `((a2 + p2) - a1) + p2`, the same value modulo `p2`. It underflows only if `a1 > a2 + p2`, which needs a residue modulo `p1` in the top 30 of about `2^62` values, and no graph within the 32-vertex limit is known to give that. |
| src/trees.rs:134 col 42 (spanning_tree_count) | `%` to `+` | The value is below `3 p2`, and `mul_mod` reduces its first argument modulo `p2` in u128. |
| src/trees.rs:134 col 59 (spanning_tree_count) | `%` to `+` | `inv_mod` calls `pow_mod`, whose `mul_mod` steps reduce `p1 + p2` modulo `p2` before any use. |
| src/trees.rs:137 col 33 (spanning_tree_count) | `%` to `+` | `mul_mod` computes the product in u128 and reduces modulo `p3`; `p1 + p3 < 2^63` gives no overflow. |
| src/trees.rs:137 col 42 (spanning_tree_count) | `%` to `+` | Same as above for `p2 + p3`. |
| src/trees.rs:138 col 45 (spanning_tree_count) | `%` to `+` | The value is below `3 p3`, and `mul_mod` reduces it modulo `p3`. |
| src/tutte.rs:81 col 16 (Multi::without) | `<` to `<=` | When `idx == last`, `set(last, edge(last))` writes the slot with its own value, which `len = last` then drops. |
| src/tutte.rs:94 col 17 (Multi::contract_at) | `<` to `<=` | The extra pass renames the slot at index `len`, which is outside the multigraph and is never read; `edge` and `set` use `get`, so there is no panic. |
| src/tutte.rs:144 col 14 (is_bridge) | `>` to `>=` | At `sp == 0`, `pop` returns `None` and the loop breaks. |
| src/tutte.rs:316 col 14 (expand) | `<` to `<=` | At `k == power` the new term is `term * -0 / (k + 1) = 0`, and the loop ends without using it. |
| src/tutte.rs:363 col 64 (flow_polynomial) | `-` to `+` | `m + c + n` and `m + c - n` differ by `2n`, so the parity that sets `sign` is the same. |

## TIMEOUT mutants (27): is there an iteration limit?

No code is changed for these. "No limit" means that the changed line can make the loop run forever.
The real code is correct in each case; the mutant removes the progress step.

| Location | Mutation | Limit |
|---|---|---|
| src/graph.rs:919 col 20 (Edges::next) | `+=` to `*=` | No limit: `u` stays at its value, and `while self.rest == 0` does not end for a vertex with no higher neighbour. |
| src/graph.rs:926 col 19 (Edges::next) | `&=` to `\|=` | No limit: `rest` never loses a bit, so the iterator never returns `None`. |
| src/graph.rs:926 col 32 (Edges::next) | `-` to `+` | No limit: `rest & (rest + 1)` keeps `rest` when bit 0 is clear. |
| src/graph.rs:926 col 32 (Edges::next) | `-` to `/` | No limit: `rest & (rest / 1)` is `rest`. |
| src/independence.rs:370 col 29 (independent_dominating) | `!=` to `==` | Limited: each call removes `v` from `available` (depth at most `n`), but the shortcut is lost, so it is `2^n` calls. |
| src/independence.rs:370 col 52 (independent_dominating) | `&` to `\|` | Limited: same depth bound; the shortcut almost never applies, so it is `2^n` calls. |
| src/metric.rs:47 col 22 (distances) | `&=` to `\|=` | No limit: `frontier` never clears in the inner loop. |
| src/metric.rs:47 col 34 (distances) | `-` to `+` | No limit: `frontier & (frontier + 1)` keeps `frontier` when bit 0 is clear. |
| src/metric.rs:47 col 34 (distances) | `-` to `/` | No limit: `frontier & frontier` is `frontier`. |
| src/metric.rs:53 col 25 (distances) | `&` to `^` | No limit: `!seen` has the bits above `n`, so `frontier` is never 0. |
| src/metric.rs:53 col 25 (distances) | `&` to `\|` | No limit: `!seen` has the bits above `n`, so `frontier` is never 0. |
| src/metric.rs:54 col 14 (distances) | `\|=` to `&=` | No limit: `seen` loses vertices, so they come back into the frontier. |
| src/metric.rs:101 col 18 (component_count) | `!=` to `==` | No limit: the reached vertices stay in `remaining`. |
| src/metric.rs:102 col 27 (component_count) | `&=` to `\|=` | No limit: `remaining` never loses a bit. |
| src/metric.rs:102 col 30 (component_count) | delete `!` | No limit: an isolated vertex leaves `remaining == bit(v)` for ever. |
| src/trees.rs:30 col 13 (pow_mod) | `>` to `==` | No limit: for `e == 0` (the zero-exponent unit test), `e >>= 1` keeps `e == 0`. |
| src/trees.rs:30 col 13 (pow_mod) | `>` to `>=` | No limit: `e >= 0` is always true for `u64`. |
| src/tutte.rs:99 col 15 (Multi::contract_at) | `+=` to `*=` | No limit: `i` stays 0. |
| src/tutte.rs:126 col 5 (pop) | body to `Some(0)` | No limit: `sp` never decreases, so `while sp > 0` in `is_bridge` does not end. |
| src/tutte.rs:126 col 5 (pop) | body to `Some(1)` | No limit: same as `Some(0)`. |
| src/tutte.rs:129 col 13 (pop) | `-=` to `/=` | No limit: `sp / 1` keeps `sp`. |
| src/tutte.rs:155 col 30 (is_bridge) | `\|=` to `&=` | No limit: `seen` never records a vertex, so vertices are pushed again for ever. |
| src/tutte.rs:160 col 15 (is_bridge) | `+=` to `*=` | No limit: `i` stays 0. |
| src/tutte.rs:167 col 5 (find_bridge) | body to `Some(0)` | No limit: `reduce` contracts for ever; at `len == 0`, `without` keeps `len == 0`. |
| src/tutte.rs:167 col 5 (find_bridge) | body to `Some(1)` | No limit: same as `Some(0)`. |
| src/tutte.rs:174 col 13 (strip_loops) | `<` to `==` | No limit: at `len == 0` with a stale loop in slot 0, `without` keeps `len == 0` and the loop count grows for ever. |
| src/tutte.rs:180 col 15 (strip_loops) | `+=` to `*=` | No limit: `i` stays 0 when edge 0 is not a loop. |
