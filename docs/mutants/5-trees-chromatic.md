Previously uncaught: 30; killed by this row: 1; equivalent: 29.

Locations are those of the work packet (function and operator). Where the line has since
moved, the current line is in brackets. The source is unchanged by this row. The killing
tests are in `tests/mutants_5_trees_chromatic.rs`.

## Killed

| Location | Mutation | Test |
| --- | --- | --- |
| `src/trees.rs:122` [134], `spanning_tree_count` | col 36 `%` to `+` (`a1 % p2` to `a1 + p2`) | `spanning_tree_count_large_complete_graphs_exact` and `spanning_tree_count_large_complete_bipartite_exact`: for `K_27`, `K_28` and `K_{16,16}`, the count mod `p1` is larger than the count mod `p2`, so `a2 + p2 - (a1 + p2)` underflows and the test panics. Checked by a manual mutation. |

## Equivalent

| Location | Mutation | Checkable equivalence reason |
| --- | --- | --- |
| `src/chromatic.rs:113` [137], `colourable` | `\|` to `^` | The colour classes are pairwise disjoint (a vertex goes into one class only), so their OR equals their XOR. |
| `src/chromatic.rs:118` [142], `colourable` | `&` to `^` | This expression only ranks the next vertex (`max_by_key`), and the backtracking search tries every class for every vertex, so the bool result does not depend on the order. |
| `src/chromatic.rs:118` [142], `colourable` | `&` to `\|` | Same as the row above: only the order of the complete search changes, not its result. |
| `src/chromatic.rs:118` [142], `colourable` | `!=` to `==` | Same as the row above: only the order of the complete search changes, not its result. |
| `src/chromatic.rs:168` [202], `line_graph` | `+` to `*` | `skip(i)` adds only the pair `j = i`, and `Graph::with_edge` ignores `u == v`. |
| `src/graph.rs:455` [`without_vertex`], `Graph::without_vertex` | `\|` to `^` | The low part and the shifted high part have no common bit (see `docs/mutants/4-graph-families.md`). |
| `src/graph.rs:496` [`contract`], `Graph::contract` | `\|` to `^` | Common neighbours that XOR omits already have an edge to the kept vertex (see `docs/mutants/4-graph-families.md`). |
| `src/graph.rs:831` [923], `Edges::next` | `+` to `*` | `low_bits(u)` also lets through only bit `u`, and a simple graph has no loop, so `neighbors(u)` never has bit `u`. |
| `src/independence.rs:66`, `independence_of` | `\|` to `^` | `bit(v)` is never in `g.neighbors(v)` (no loops), so OR equals XOR. |
| `src/independence.rs:226` [270], `domination_terms` | `\|` to `^` (`bit(v) \| g.neighbors(v)`) | `bit(v)` is never in `g.neighbors(v)`, so OR equals XOR. |
| `src/independence.rs:304` [368], `independent_dominating` | `\|` to `^` | `bit(v)` is never in `g.neighbors(v)`, so OR equals XOR. |
| `src/independence.rs:306` [370], `independent_dominating` | `&` to `^` | Every available vertex is undominated (the first call passes the same set twice, and `closed` is removed from both). So the original test is always true. The XOR is false only when `undominated == bit(v)`. Then the extra branch cannot dominate `v` (no neighbour in `rest`), and `min` gives `take`. |
| `src/independence.rs:306` [370], `independent_dominating` | `&` to `\|` | The original `undominated & bit(v) != 0` is always true (see the row above), and so is the mutant. |
| `src/metric.rs:115` [126], `distance_stats` | `>` to `<` | Distances are symmetric, so adding `d(source, v)` over `v < source` gives the same total as over `v > source`. |
| `src/metric.rs:115` [126], `distance_stats` | `>` to `>=` | The extra term is `d(source, source) = 0`. |
| `src/metric.rs:299` [365], `triangle_count` | `+` to `*` | `!low_bits(v)` also lets through only bit `v`, which `g.neighbors(v)` never has. |
| `src/metric.rs:425` [541], `weighted_distances` | `<=` to `>` | The kept pairs become `v <= u`. By symmetry this is the same set of unordered pairs, plus `v == u` with `d = 0`, and each kind then gives the value 0. |
| `src/trees.rs:69`, `det_mod` | col 29 `%` to `+` | `(p - det) + p < 2p < 2^64`, and the next statement `mul_mod(det, pivot, p)` reduces modulo `p`. Checked by a manual mutation. |
| `src/trees.rs:75`, `det_mod` | `+` to `*` | `skip(c)` also eliminates the pivot row with itself. That row is already copied to `pivot_row`, and later pivot searches and swaps use only rows `> c`, so the determinant is not changed. |
| `src/trees.rs:122` [134], `spanning_tree_count` | col 42 `%` to `+` | The value is less than `3 p2 < 2^64`, and `mul_mod` reduces modulo `p2`. |
| `src/trees.rs:122` [134], `spanning_tree_count` | col 59 `%` to `+` | `p1 + p2 < 2^64`, and `pow_mod` reduces through `mul_mod` before it uses the base. Checked by a manual mutation. |
| `src/trees.rs:125` [137], `spanning_tree_count` | col 33 `%` to `+` | `p1 + p3 < 2^64` goes into `mul_mod`, which reduces modulo `p3`. |
| `src/trees.rs:125` [137], `spanning_tree_count` | col 42 `%` to `+` | `p2 + p3 < 2^64` goes into `mul_mod`, which reduces modulo `p3`. |
| `src/trees.rs:126` [138], `spanning_tree_count` | col 45 `%` to `+` | The value is less than `3 p3 < 2^64`, and `mul_mod` reduces modulo `p3`. Checked by a manual mutation. |
| `src/tutte.rs:81`, `Multi::without` | `<` to `<=` | The extra case `idx == last` copies the last edge onto itself. |
| `src/tutte.rs:94`, `Multi::contract_at` | `<` to `<=` | The extra pass writes slot `len`, which is outside the edge list. No `Multi` operation makes the list longer, so that slot is never read. |
| `src/tutte.rs:144`, `is_bridge` | `>` to `>=` | At `sp == 0`, `pop` returns `None`, and the loop body breaks out of the loop. |
| `src/tutte.rs:304` [316], `expand` | `<` to `<=` | At `k == power`, the numerator `power - k` is 0. The new `term` (0) is computed but not used after the last pass. |
| `src/tutte.rs:341` [363], `flow_polynomial` | `-` to `+` | Only the parity of `nullity` is used, and `size + c + order` and `size + c - order` differ by the even number `2 order`. |

## Timeout review

No loop below has an explicit iteration limit. The real code stops because a bitset,
counter or stack decreases. Where a mutant breaks that argument, the loop can run with no
limit. No production code is changed in this tests-only row.

| Location | Mutation | Iteration limit and effect |
| --- | --- | --- |
| `src/graph.rs:826`, `Edges::next` | body to `Some([0; 2])` / `Some([1; 2])` | No limit: the iterator never ends, so a `collect`, `count` or `sum` of its items does not stop. |
| `src/graph.rs:827`, `Edges::next` | `+=` to `*=` | No limit: `u` stays 0, so `while self.rest == 0` never ends. |
| `src/graph.rs:834`, `Edges::next` | `&=` to `\|=`; `-` to `+`; `-` to `/` | No limit: `rest` no longer loses its lowest bit (for example `rest & (rest / 1) = rest`), so the iterator never ends. |
| `src/independence.rs:306`, `independent_dominating` | `!=` to `==`; `&` to `^`; `&` to `\|`; `==` to `!=` | Bounded: `available` loses `v` in every call, so the depth is at most 32. The mutants remove the forced-vertex cut, and the search becomes exponential (slow, not endless). |
| `src/metric.rs:47`, `distances` | `&=` to `\|=`; `-` to `+`; `-` to `/` | No limit: `frontier` no longer loses its lowest bit, so the inner loop never ends. |
| `src/metric.rs:53`, `distances` | `&` to `^`; `&` to `\|` | No limit: the new frontier can hold seen vertices (with `\|` it always holds `source`), so the outer loop never ends. The comment "at most 32 layers" is not checked. |
| `src/metric.rs:54`, `distances` | `\|=` to `&=` | No limit: `seen` stops growing, so on a graph with an edge the frontier never becomes empty. |
| `src/metric.rs:90`, `component_count` | `!=` to `==` | No limit: the reached vertices, including the source, are never removed, so `remaining` never becomes 0. |
| `src/metric.rs:91`, `component_count` | `&=` to `\|=`; delete `!` | No limit: `remaining` never decreases. |
| `src/trees.rs:30`, `pow_mod` | `>` to `>=` | No limit: `e >= 0` is always true for `u64`, and `e >>= 1` stays at 0. |
| `src/trees.rs:30`, `pow_mod` | `>` to `==` | This loop is not the cause: every caller passes `e = p - 2 > 0`, so the body never runs and `pow_mod` returns 1. The timeout comes from callers that work with the wrong inverse. |
| `src/tutte.rs:99`, `Multi::contract_at` | `+=` to `*=` | No limit: `i` stays 0. |
| `src/tutte.rs:126`, `pop` | body to `Some(0)` / `Some(1)` | No limit: `sp` is never decreased, so `while sp > 0` in `is_bridge` never ends. |
| `src/tutte.rs:129`, `pop` | `-=` to `/=` | No limit: `sp /= 1` does not change `sp`. |
| `src/tutte.rs:155`, `is_bridge` | `\|=` to `&=` | No limit: `seen` loses its bits, so vertices are pushed again and again (`push` drops values only when the stack is full). |
| `src/tutte.rs:160`, `is_bridge` | `+=` to `*=` | No limit: `i` stays 0. |
| `src/tutte.rs:167`, `find_bridge` | body to `Some(0)` / `Some(1)` | No limit: `reduce` has a `loop` with no limit. It contracts forever, because `len` saturates at 0 and `find_bridge` still answers `Some`. |
| `src/tutte.rs:174`, `strip_loops` | `<` to `==` | No limit: with `len == 0`, slot 0 reads as a loop, and `without` keeps `len` at 0. |
| `src/tutte.rs:180`, `strip_loops` | `+=` to `*=` | No limit: `i` stays 0 at a non-loop edge. |
