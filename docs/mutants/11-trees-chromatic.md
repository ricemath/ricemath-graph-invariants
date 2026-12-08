Mutants not caught before this row: 30; killed by this row: 3; listed as equivalent: 27.

# Mutants 11: trees, chromatic, independence, tutte, metric, graph

The input is the list from cargo-mutants 27.1.0 at commit b482c8a0fe. The line numbers have not
moved. No mutant shows a fault in the real code.

## Killed (3)

The test is `colouring_of_the_five_cycle_follows_the_saturation_order` in the test module of
`src/chromatic.rs`. `chromatic_number` discards the colour classes, so only a test of the private
function `colourable` can see the vertex order.

| Location | Mutation |
|---|---|
| src/chromatic.rs:142 col 47 (colourable) | `&` to `^` |
| src/chromatic.rs:142 col 47 (colourable) | `&` to `\|` |
| src/chromatic.rs:142 col 64 (colourable) | `!=` to `==` |

## Equivalent mutants (27)

"No loop" below means that no `Graph` holds an edge from a vertex to itself: `neighbors(v)` never
has `bit(v)`.

| Location | Mutation | Why no test can see it |
|---|---|---|
| src/chromatic.rs:137 col 53 (colourable) | `\|` to `^` | The colour classes are disjoint vertex sets, so their xor equals their union. |
| src/chromatic.rs:202 col 57 (line_graph) | `+` to `*` | `skip(i)` only adds the pair `j == i`, and `with_edge` ignores an edge from a vertex to itself. |
| src/graph.rs:507 col 31 (Graph::without_vertex) | `\|` to `^` | The two sides hold bits below `v` and bits at or above `v`, so they are disjoint. |
| src/graph.rs:552 col 41 (Graph::contract) | `\|` to `^` | The xor drops only common neighbours, which are already joined to `a` in the copy `g`. |
| src/graph.rs:923 col 69 (Edges::next) | `+` to `*` | The mask then keeps bit `u`, which `neighbors(u)` never has (no loop). |
| src/independence.rs:66 col 30 (independence_of) | `\|` to `^` | `bit(v)` and `neighbors(v)` are disjoint (no loop). |
| src/independence.rs:270 col 52 (domination_terms) | `^` to `\|` | `bit(v)` and `neighbors(v)` are disjoint (no loop). |
| src/independence.rs:368 col 25 (independent_dominating) | `\|` to `^` | `bit(v)` and `neighbors(v)` are disjoint (no loop). |
| src/independence.rs:370 col 20 (independent_dominating) | `&` to `^` | `available` stays a subset of `undominated`, and when the changed guard is false the `min` gives the same value as `take`. |
| src/independence.rs:370 col 20 (independent_dominating) | `&` to `\|` | `available` stays a subset of `undominated`, so `bit(v)` is in `undominated` and the guard has the same value. |
| src/metric.rs:126 col 18 (distance_stats) | `>` to `<` | Distances are symmetric, so the pairs `v < source` have the same sum as the pairs `v > source`. |
| src/metric.rs:126 col 18 (distance_stats) | `>` to `>=` | The added pairs `v == source` have distance 0. |
| src/metric.rs:365 col 80 (triangle_count) | `+` to `*` | The mask then keeps bit `v`, which `neighbors(v)` never has (no loop). |
| src/metric.rs:541 col 18 (weighted_distances) | `<=` to `>` | The pairs `v < u` give the same unordered sum, and every `kind` adds 0 for `v == u` because `d` is 0. |
| src/trees.rs:69 col 29 (det_mod) | `%` to `+` | `det` becomes `2p - det`, which fits `u64`, and the next `mul_mod` reduces it modulo `p`. |
| src/trees.rs:75 col 48 (det_mod) | `+` to `*` | The pivot row `c` is also reduced, but no later column reads rows up to `c`. |
| src/trees.rs:134 col 36 (spanning_tree_count) | `%` to `+` | The value is the same modulo `p2` and underflows only if `a1 > a2 + p2`, which needs `a1` among the top 30 residues of `p1` (no such graph is known). |
| src/trees.rs:134 col 42 (spanning_tree_count) | `%` to `+` | The value stays below `3 p2`, which fits `u64`, and `mul_mod` reduces it modulo `p2`. |
| src/trees.rs:134 col 59 (spanning_tree_count) | `%` to `+` | `inv_mod` uses its argument only through `mul_mod`, which reduces `p1 + p2` modulo `p2`. |
| src/trees.rs:137 col 33 (spanning_tree_count) | `%` to `+` | `p1 + p3` fits `u64`, and `mul_mod` reduces it modulo `p3`. |
| src/trees.rs:137 col 42 (spanning_tree_count) | `%` to `+` | `p2 + p3` fits `u64`, and `mul_mod` reduces it modulo `p3`. |
| src/trees.rs:138 col 45 (spanning_tree_count) | `%` to `+` | The value stays below `3 p3`, which fits `u64`, and `mul_mod` reduces it modulo `p3`. |
| src/tutte.rs:81 col 16 (Multi::without) | `<` to `<=` | When `idx == last`, the added `set` writes a slot with its own value. |
| src/tutte.rs:94 col 17 (Multi::contract_at) | `<` to `<=` | The extra pass renames only the unused slot at index `len`, which no result depends on. |
| src/tutte.rs:144 col 14 (is_bridge) | `>` to `>=` | At `sp == 0`, `pop` returns `None` and the loop breaks. |
| src/tutte.rs:316 col 14 (expand) | `<` to `<=` | At `k == power` the added step makes a term of 0 that is never used. |
| src/tutte.rs:363 col 64 (flow_polynomial) | `-` to `+` | The two values differ by `2n`, and only the parity sets `sign`. |

## TIMEOUT mutants (27): is there an iteration limit?

No code is changed for these. "No limit" means that the changed line can make a loop run for ever.
The real loops are not at fault: each mutant removes their progress or their exit.

| Location | Mutation | Limit |
|---|---|---|
| src/graph.rs:919 col 20 (Edges::next) | `+=` to `*=` | No limit: `u` never grows. |
| src/graph.rs:926 col 19 (Edges::next) | `&=` to `\|=` | No limit: `rest` never loses a bit. |
| src/graph.rs:926 col 32 (Edges::next) | `-` to `+` | No limit: `rest & (rest + 1)` keeps `rest` when bit 0 is clear. |
| src/graph.rs:926 col 32 (Edges::next) | `-` to `/` | No limit: `rest & (rest / 1)` is `rest`. |
| src/independence.rs:370 col 29 (independent_dominating) | `!=` to `==` | Limited: each call removes `v` from `available`, so the depth is at most `n` (exponential time). |
| src/independence.rs:370 col 52 (independent_dominating) | `&` to `\|` | Limited: the same depth bound (exponential time). |
| src/metric.rs:47 col 22 (distances) | `&=` to `\|=` | No limit: `frontier` never clears in the inner loop. |
| src/metric.rs:47 col 34 (distances) | `-` to `+` | No limit: `frontier & (frontier + 1)` keeps `frontier` when bit 0 is clear. |
| src/metric.rs:47 col 34 (distances) | `-` to `/` | No limit: `frontier & frontier` is `frontier`. |
| src/metric.rs:53 col 25 (distances) | `&` to `^` | No limit: when all bits are in `seen`, the frontier moves to and fro along an edge. |
| src/metric.rs:53 col 25 (distances) | `&` to `\|` | No limit: the same movement along an edge. |
| src/metric.rs:54 col 14 (distances) | `\|=` to `&=` | No limit: `seen` is emptied, so visited vertices come back. |
| src/metric.rs:101 col 18 (component_count) | `!=` to `==` | No limit: the reached vertices stay in `remaining`. |
| src/metric.rs:102 col 27 (component_count) | `&=` to `\|=` | No limit: `remaining` never loses a bit. |
| src/metric.rs:102 col 30 (component_count) | delete `!` | No limit: an isolated vertex leaves itself in `remaining`. |
| src/trees.rs:30 col 13 (pow_mod) | `>` to `==` | No limit: for `e == 0`, `e >>= 1` keeps 0. |
| src/trees.rs:30 col 13 (pow_mod) | `>` to `>=` | No limit: `e >= 0` is always true. |
| src/tutte.rs:99 col 15 (Multi::contract_at) | `+=` to `*=` | No limit: `i` stays 0. |
| src/tutte.rs:126 col 5 (pop) | body to `Some(0)` | No limit: `sp` never falls, so `is_bridge` does not leave `while sp > 0`. |
| src/tutte.rs:126 col 5 (pop) | body to `Some(1)` | No limit: the same. |
| src/tutte.rs:129 col 13 (pop) | `-=` to `/=` | No limit: `sp / 1` is `sp`. |
| src/tutte.rs:155 col 30 (is_bridge) | `\|=` to `&=` | No limit: `seen` records nothing, so vertices are pushed again. |
| src/tutte.rs:160 col 15 (is_bridge) | `+=` to `*=` | No limit: `i` stays 0. |
| src/tutte.rs:167 col 5 (find_bridge) | body to `Some(0)` | No limit: `reduce` always finds a bridge and never breaks. |
| src/tutte.rs:167 col 5 (find_bridge) | body to `Some(1)` | No limit: the same. |
| src/tutte.rs:174 col 13 (strip_loops) | `<` to `==` | No limit: with `len == 0` and equal ends in the unused slot 0, `i` and `len` stay 0. |
| src/tutte.rs:180 col 15 (strip_loops) | `+=` to `*=` | No limit: `i` stays 0 when edge 0 is not a loop. |
