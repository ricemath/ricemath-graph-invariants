Mutants not caught before this row: 29; killed by this row: 1; listed as equivalent: 28 (by reading the code; `cargo mutants` was not run in this session, so each entry is a code argument).

## Equivalent mutants

| Location | Mutation | Why it is equal |
|---|---|---|
| src/trees.rs `det_mod`, `det = (p - det) % p` | `%` to `+` | The next line `mul_mod(det, pivot, p)` reduces `det` modulo `p`, and `2p - det` fits in `u64`. |
| src/trees.rs `det_mod`, `.skip(c + 1)` | `+` to `*` | The pivot row is copied before the loop and no later step reads row `c` again, so reducing it too changes nothing. |
| src/trees.rs `spanning_tree_count`, outer `% p2` of `t2` | `%` to `+` | The value goes to `mul_mod(.., p2)`, which reduces it. |
| src/trees.rs `spanning_tree_count`, `inv_mod(p1 % p2, p2)` | `%` to `+` | `pow_mod` reduces every product modulo `p2`, so `p1 + p2` and `p1 % p2` give the same power. |
| src/trees.rs `spanning_tree_count`, `p1 % p3` and `p2 % p3` | `%` to `+` | Both go to `mul_mod(.., p3)`, which reduces them. |
| src/trees.rs `spanning_tree_count`, outer `% p3` of `t3` | `%` to `+` | The value goes to `mul_mod(.., p3)`, which reduces it. |
| src/tutte.rs `Multi::without`, `idx < last` | `<` to `<=` | For `idx == last` the move copies the last edge onto itself. |
| src/tutte.rs `Multi::contract_at`, `i < out.len` | `<` to `<=` | The slot at `out.len` is outside the edge list and is never read. |
| src/tutte.rs `is_bridge`, `sp > 0` | `>` to `>=` | With `sp == 0`, `pop` gives `None` and the loop breaks. |
| src/tutte.rs `expand`, `k < power` | `<` to `<=` | For `k == power` the numerator is 0, so the new term is 0 and is never used. |
| src/tutte.rs `flow_polynomial`, nullity | `-` to `+` | `order` is added instead of subtracted: the parity changes by `2 * order`, so `sign` is equal. |
| src/metric.rs `distance_stats`, `v > source` | `>` to `<` | Distance is symmetric, so the sum over `v < source` is the same unordered sum. |
| src/metric.rs `distance_stats`, `v > source` | `>` to `>=` | For `v == source` the distance is 0 and adds nothing. |
| src/metric.rs `triangle_count`, `low_bits(v + 1)` | `+` to `*` | The mask then also keeps bit `v`, but `v` is never in `neighbors(v)` (no loops). |
| src/metric.rs `weighted_distances`, `v <= u` | `<=` to `>` | The summed pair values (`d`, `d(d+1)/2`, `d(a+b)`, `d a b`) are symmetric in `u` and `v`. |
| src/graph.rs `without_vertex`, `(b & low_bits(v)) \| (high << v)` | `\|` to `^` | The two operands have no common bit. |
| src/graph.rs `contract`, `neighbors(a) \| neighbors(b)` | `\|` to `^` | A common neighbour `w` drops out of `merged`, but `a` is already joined to `w`. |
| src/graph.rs `Edges::next`, `low_bits(self.u + 1)` | `+` to `*` | The mask then keeps bit `u`, but `u` is never in `neighbors(u)` (no loops). |
| src/chromatic.rs `colourable`, `a \| b` fold | `\|` to `^` | The colour classes are disjoint, so xor and or are equal. |
| src/chromatic.rs `line_graph`, `skip(i + 1)` | `+` to `*` | The pair `(i, i)` is skipped by `with_edge` (`u != v` check). |
| src/independence.rs `independence_of`, `bit(v) \| neighbors(v)` | `\|` to `^` | `v` is never in `neighbors(v)` (no loops). |
| src/independence.rs `domination_terms`, `bit(v) ^ neighbors(v)` | `^` to `\|` | `v` is never in `neighbors(v)` (no loops). |
| src/independence.rs `independent_dominating`, `bit(v) \| neighbors(v)` | `\|` to `^` | `v` is never in `neighbors(v)` (no loops). |
| src/independence.rs `independent_dominating`, `undominated & bit(v)` | `&` to `^` | Every available vertex is undominated, so `undominated == bit(v)` is the only case that changes; then the skip branch has no cover and the minimum is still `take`. |
| src/independence.rs `independent_dominating`, `undominated & bit(v)` | `&` to `\|` | `bit(v)` is nonzero, so the test is true; it is already true for every available vertex. |
| src/independence.rs `independent_dominating`, `!= 0` | `!=` to `==` | The line is a shortcut only: without it `take.min(skip)` gives the same value. |
| src/independence.rs `independent_dominating`, `neighbors(v) & rest` | `&` to `\|` | Same shortcut: when it does not fire, `take.min(skip)` gives the same value. |

A brute-force test over all graphs of 1 to 6 vertices (`independent_domination_matches_brute_force_on_all_small_graphs`) passed with each of the four `independent_dominating` mutants applied by hand, which agrees with the entries above.

## Killed

- src/trees.rs `spanning_tree_count`, `a1 % p2` to `a1 + p2` in `t2`: killed by `spanning_trees_of_complete_graphs_above_the_first_prime` (K_n for n = 17 to 28, Cayley `n^(n-2)`). Applied by hand: the test fails. The residue `a2` is below `a1` only when the count is near `1e36` or more, so K_27 and K_28 are needed.

## Timeout mutants (25)

From reading the code, no loop below has an iteration limit that a mutated line leaves in force. I did not run these here. No code was changed.

| Location | Mutation | Loop and limit |
|---|---|---|
| src/trees.rs `pow_mod` `e > 0` | `>` to `>=` | `while e >= 0` never ends: `e >>= 1` keeps `e` at 0. No limit. |
| src/trees.rs `pow_mod` `e > 0` | `>` to `==` | The loop body is skipped and the result is 1, so `inv_mod` is wrong; a wrong value, not an endless loop by itself. |
| src/graph.rs `Edges::next` `+=` / `&=` / `-` | `*=`, `\|=`, `+`, `/` | `while self.rest == 0` and the `rest` update rely on `rest` shrinking; the mutants stop that and the iterator never ends. No limit. |
| src/metric.rs `distances` lines 47, 53, 54 | all | The `frontier != 0` loops rely on `frontier` shrinking and `seen` growing; the mutants stop that. No limit. |
| src/metric.rs `component_count` lines 101, 102 | all | `remaining` must lose the bits of the component; the mutants keep it nonzero. No limit. |
| src/tutte.rs `contract_at` `i += 1`, `strip_loops` `i += 1`, `is_bridge` `i += 1` | `*=` | `i` stays 0, so `while i < len` never ends. No limit. |
| src/tutte.rs `pop`, `is_bridge`, `find_bridge`, `strip_loops` `<` to `==` | all | `sp` does not fall, `seen` is not kept, or the bridge or loop is never removed, so the caller repeats forever. No limit. |
