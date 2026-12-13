Not caught before this row: 28. Killed by this row: 2 (both end as a test timeout, not as a failed assertion). Listed as equivalent: 26.

## Equivalent mutants

| Location | Mutation | Why it is equal |
|---|---|---|
| src/chromatic.rs:137 colourable | `\|` to `^` | The colour classes are disjoint bit sets, so OR and XOR of them are equal. |
| src/chromatic.rs:202 line_graph | `+` to `*` | `skip(i)` makes the pair (i, i), and `with_edge` ignores `u == v`, so no edge changes. |
| src/graph.rs:507 without_vertex | `\|` to `^` | `b & low_bits(v)` and `high << v` use disjoint bits. |
| src/graph.rs:552 contract | `\|` to `^` | XOR only drops common neighbours of `a` and `b`, and `a` already has them. |
| src/graph.rs:923 Edges::next | `+` to `*` | `low_bits(u)` keeps bit `u`, but `neighbors(u)` never holds `u` (no loops). |
| src/independence.rs:66 independence_of | `\|` to `^` | `bit(v)` is not in `neighbors(v)`, so OR and XOR are equal. |
| src/independence.rs:270 domination_terms | `^` to `\|` | `bit(v)` is not in `neighbors(v)`, so XOR and OR are equal. |
| src/independence.rs:368 independent_dominating | `\|` to `^` | `bit(v)` is not in `neighbors(v)`, so OR and XOR are equal. |
| src/independence.rs:370 independent_dominating | `&` to `\|` (col 20) | A vertex still in `available` is always in `undominated` (taking a vertex removes its closed neighbourhood from `available`), so the test is true in both forms. |
| src/metric.rs:126 distance_stats | `>` to `<` | The unordered sum over `v < source` equals the sum over `v > source` once every source is used (distances are symmetric). |
| src/metric.rs:126 distance_stats | `>` to `>=` | The added term is the distance `0` from the source to itself. |
| src/metric.rs:365 triangle_count | `+` to `*` | `low_bits(v)` keeps bit `v`, but `v` is not in `neighbors(u) & neighbors(v)`. |
| src/metric.rs:541 weighted_distances | `<=` to `>` | The pair weight is symmetric in `u` and `v`, so counting `v > u` or `v < u` gives the same total. |
| src/trees.rs:69 det_mod | `%` to `+` | The value goes only to `mul_mod`, which reduces modulo `p`. |
| src/trees.rs:75 det_mod | `+` to `*` | `skip(c)` also visits row `c`, which is cleared; the loop uses the copy `pivot_row` and never reads row `c` again. |
| src/trees.rs:134 col 36 | `%` to `+` | The term is `a1 + p2`, and the outer `% p2` removes the extra `p2` (no u64 overflow). |
| src/trees.rs:134 col 42 | `%` to `+` | The next call is `mul_mod(.., p2)`, which reduces the sum. |
| src/trees.rs:134 col 59 | `%` to `+` | `inv_mod` calls `pow_mod`, which reduces every product through `mul_mod`. |
| src/trees.rs:137 col 33 | `%` to `+` | `mul_mod(.., p3)` reduces `p1 + p3`. |
| src/trees.rs:137 col 42 | `%` to `+` | `mul_mod(.., p3)` reduces `p2 + p3`. |
| src/trees.rs:138 | `%` to `+` | The value goes to `mul_mod(.., p3)`, which reduces it. |
| src/tutte.rs:81 Multi::without | `<` to `<=` | For `idx == last` the copy of the last edge onto itself changes nothing. |
| src/tutte.rs:94 contract_at | `<` to `<=` | The extra step renames ends of a slot at index `len`, which is outside the live edges. |
| src/tutte.rs:144 is_bridge | `>` to `>=` | With `sp == 0`, `pop` returns `None` and the loop breaks at once. |
| src/tutte.rs:316 expand | `<` to `<=` | For `k == power` the numerator is `0`, so the term computed is never used. |

## Killed by this row

- src/independence.rs:370 col 20 `&` to `^` and col 29 `!=` to `==`: the brute-force tests in `tests/mutants_15_trees_independence.rs` make the changed code run past 20 s (TIMEOUT in cargo-mutants), so they are no longer silent.

## Timeout mutants (test run over 120 s earlier)

Each loop below ends because of a bound that the real code keeps; only the changed line can remove the bound.

- src/metric.rs:47, 53, 54 (distances), 101, 102 (component_count): the loops stop because `frontier` or `remaining` loses bits each pass. A changed line (`|=` to `&=`, `&` to `^`, `!=` to `==`, `-` to `+`) can keep bits, so there is no iteration limit then. No code change here.
- src/graph.rs:919, 926 (Edges::next): the `while self.rest == 0` loop stops because `u` grows to `n`. `+=` to `*=` keeps `u` at 0, and `&=` to `|=` or `-` to `+` keep `rest` non-zero: no iteration limit then.
- src/trees.rs:30 (pow_mod): the loop stops when `e` reaches 0 by `e >>= 1`. `>` to `>=` makes the test always true, so the loop never ends (no iteration limit). `>` to `==` skips the loop for `e > 0` and loops forever for `e == 0`.
- src/tutte.rs:99, 180 `+=` to `*=`: the index stays at 0, so the `while` loop has no limit. :129 `-=` to `/=`, :155 and :160 are the same kind (a counter or set that no longer moves). :126 `pop` returning `Some(0)` or `Some(1)` and :167 `find_bridge` returning `Some(0)` or `Some(1)` make the caller repeat the same item. :174 `<` to `==` leaves loops in place.
- src/independence.rs:370 col 52: the recursion still ends (every call removes `v`), but the branch counts grow, so the run is slow, not endless.

The locations above whose loop has no limit under the changed line are given in the answer of the row.
