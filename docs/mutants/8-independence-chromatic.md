Not caught before this row: 18; killed by this row: 0; equivalent: 18.

Lines are those of the packet; `cargo mutants --list` (cargo-mutants 27.1.0) gives the same
lines and columns in the current source. Rust gives `&` and `^` a higher precedence than `|`,
and all bit operators a higher precedence than `==` and `!=`; the reasons below use this.
Boundary tests for the code facts named here: `tests/mutants_8_independence_chromatic.rs`.

## Equivalent mutants

| Location | Mutation | Why the result cannot change |
|---|---|---|
| src/chromatic.rs:137 col 53 (`colourable`) | `\|` to `^` | The colour classes are disjoint vertex sets (a vertex is added to one class and removed on backtrack), so the XOR fold of the classes equals their OR fold. |
| src/chromatic.rs:142 col 47 (`colourable`) | `&` to `^` | The expression is only the saturation key of `max_by_key` that picks the next uncoloured vertex; the backtracking still tries every allowed class for that vertex, so only the search order changes. |
| src/chromatic.rs:142 col 47 (`colourable`) | `&` to `\|` | Same as above: only the vertex order of an exhaustive search changes, not the set of colourings searched. |
| src/chromatic.rs:142 col 64 (`colourable`) | `!=` to `==` | Same as above: the saturation count picks the next vertex only; any vertex order gives an exact search. |
| src/chromatic.rs:202 col 57 (`line_graph`) | `+` to `*` | `skip(i * 1)` adds the pair `(i, i)`, and `Graph::with_edge` returns the graph unchanged when `u == v`. |
| src/eigen.rs:62 col 28 (`rotate`) | `>` to `>=` | At `\|theta\| = 1/EPSILON` (a power of two) `sqrt(theta^2 + 1)` rounds to `\|theta\|`, so both branches give `t = HALF / theta` exactly. |
| src/families.rs:240 col 10 (`labeled_tree_count`) | `<` to `<=` | For `n = 2` the shortcut gives `1` and the formula gives `2^0 = 1`. |
| src/families.rs:435 col 10 (`unlabeled_tree_count`) | `<` to `<=` | For `n = 3` the shortcut gives `1` and the formula gives the one tree on 3 vertices (the path), also `1`. |
| src/graph.rs:507 col 31 (`Graph::without_vertex`) | `\|` to `^` | `b & low_bits(v)` holds only bits below `v` and `high << v` only bits at `v` and above, so the two parts are disjoint and XOR equals OR. |
| src/graph.rs:552 col 41 (`Graph::contract`) | `\|` to `^` | A common neighbour `w` of `a` and `b` drops out of `merged`, but `g` already has the edge `{a, w}`, so `join` is not needed for it. |
| src/graph.rs:923 col 69 (`Edges::next`) | `+` to `*` | `low_bits(u)` instead of `low_bits(u + 1)` keeps bit `u` only, and no `Graph` has a loop (`from_edges` and `with_edge` reject `u == v`). |
| src/independence.rs:66 col 30 (`independence_of`) | `\|` to `^` | `v` is not in `g.neighbors(v)` (no loops), so `bit(v) ^ neighbors(v)` equals `bit(v) \| neighbors(v)`. |
| src/independence.rs:270 col 52 (`domination_terms`) | `^` to `\|` | `^` binds tighter than `\|`, so the expression is `covered \| (bit(v) ^ neighbors(v))`, and `v` is not in its own neighbour set, so XOR and OR give the same set. |
| src/independence.rs:368 col 25 (`independent_dominating`) | `\|` to `^` | `closed = bit(v) \| neighbors(v)` and `v` is not in its own neighbour set, so XOR equals OR. |
| src/independence.rs:370 col 20 (`independent_dominating`) | `&` to `^` | `available` is always a subset of `undominated` (both start as `vertex_set()`, the take branch removes `closed` from both, the skip branch only shrinks `available`), so `undominated & bit(v) != 0` is always true; the mutant is false only when `undominated == bit(v)`, and then the code falls through to `take.min(skip)`, where the skip branch cannot dominate `v` (no neighbour of `v` is in `rest`) and returns at least `order + 1`, so the minimum is `take`. |
| src/independence.rs:370 col 20 (`independent_dominating`) | `&` to `\|` | `undominated \| bit(v)` is never zero, and the real condition is always true for the same reason as above, so the branch taken is the same. |
| src/independence.rs:370 col 29 (`independent_dominating`) | `!=` to `==` | The mutant makes the shortcut never apply; the fall-through `take.min(skip)` gives `take` in that case (see above), so only the time changes. |
| src/matching.rs:208 col 13 (`nu_on`) | `<` to `<=` | When `best == bound = \|set\| / 2`, `nu_on(g, rest)` is at most `(\|set\| - 1) / 2 <= bound`, so `best.max(...)` keeps `best`. |

## Mutants with a test run over 120 seconds

"No limit" means the loop or recursion has no iteration counter; it stops only by the
shrinking-set or decreasing-count argument that the mutation breaks.

| Location | Mutation | Is there an iteration limit? |
|---|---|---|
| src/families.rs:80 col 19 (`gcd`) | `%` to `/` | No. For `gcd(1, 1)` the loop keeps `a = b = 1` because `1 / 1 = 1`, and `while b != 0` has no other stop. |
| src/graph.rs:919 col 20 (`Edges::next`) | `+=` to `*=` | No. When `u = 0` and `rest = 0`, `u *= 1` keeps `u = 0`, so `while self.rest == 0` never ends. |
| src/graph.rs:926 col 19 (`Edges::next`) | `&=` to `\|=` | No. `rest \|= rest - 1` never clears `rest`, so the iterator never returns `None`. |
| src/graph.rs:926 col 32 (`Edges::next`) | `-` to `+` | No. For `rest = 0b10`, `rest & (rest + 1) = 0b10`, so the iterator never ends. |
| src/graph.rs:926 col 32 (`Edges::next`) | `-` to `/` | No. `rest & (rest / 1) = rest`, so the iterator returns the same edge for ever. |
| src/independence.rs:370 col 52 (`independent_dominating`) | `&` to `\|` | Yes, by recursion depth: each call removes `v` from `available`, so it ends; the shortcut is lost and the search becomes slow (a timeout, not a hang). |
| src/matching.rs:90 col 21 (`polynomial_on`) | `!=` to `==` | No. With `neighbors == 0` the body clears a bit of an empty set, so `neighbors` stays `0` and the loop runs for ever. |
| src/matching.rs:92 col 19 (`polynomial_on`) | `&=` to `\|=` | No. `neighbors \|= !bit(u)` never becomes zero. |
| src/matching.rs:92 col 22 (`polynomial_on`) | delete `!` | No. `neighbors &= bit(u)` keeps `bit(u)`, so the loop never ends. |
| src/matching.rs:155 col 19 (`perfect_on`) | `&=` to `\|=` | No. `neighbors \|= !bit(u)` never becomes zero. |
| src/matching.rs:155 col 22 (`perfect_on`) | delete `!` | No. `neighbors &= bit(u)` keeps `bit(u)`. |
| src/matching.rs:195 col 5 (`nu_on`) | body to `1` | No. In `maximum_matching` the loop `while target > 0` keeps `target = 1`; `set` goes to `0` and stays there. |
| src/matching.rs:199 col 20 (`nu_on`) | `&` to `^` | No. `set ^ !bit(v)` holds bits outside `set`, so the recursive argument is not a smaller set and the recursion has no limit. |
| src/matching.rs:202 col 40 (`nu_on`) | `&` to `\|` | Yes. `neighbors` loses one bit per pass and each recursive set is a subset of `rest`, so it ends; only the work grows. |
| src/matching.rs:203 col 26 (`nu_on`) | `&&` to `\|\|` | No. With `neighbors == 0` and `best < bound`, the body works on `lowest(0)` and `neighbors` stays `0`. |
| src/matching.rs:205 col 19 (`nu_on`) | `&=` to `\|=` | No. `neighbors` never becomes zero, and `best < bound` can stay true. |
| src/matching.rs:205 col 22 (`nu_on`) | delete `!` | No. `neighbors &= bit(u)` keeps `bit(u)`. |
| src/matching.rs:255 col 18 (`maximum_matching`) | `>` to `==` | No. With `target == 0` the loop removes vertices until `set == 0`, then `nu_on(0) == 0` takes the `continue` for ever. |
| src/matching.rs:255 col 18 (`maximum_matching`) | `>` to `>=` | No. After the last pair `target == 0`, and the loop continues for ever as above. |
| src/matching.rs:257 col 24 (`maximum_matching`) | `&` to `^` | No. `rest` holds bits outside `set`, so `set` does not shrink. |
| src/matching.rs:257 col 24 (`maximum_matching`) | `&` to `\|` | No. `rest = set \| !bit(v)` grows instead of shrinking. |
| src/matching.rs:257 col 26 (`maximum_matching`) | delete `!` | No. `rest = bit(v)`, no pair is found, and `set` stays the same. |
| src/matching.rs:258 col 27 (`maximum_matching`) | `==` to `!=` | No. When `v` must stay unmatched, no neighbour passes the test and `set` stays the same. |
| src/matching.rs:262 col 44 (`maximum_matching`) | `&` to `^` | No. If no candidate gives `target`, `set` stays the same. |
| src/matching.rs:263 col 25 (`maximum_matching`) | `!=` to `==` | No. The inner loop is skipped, so `set` stays the same. |
| src/matching.rs:265 col 26 (`maximum_matching`) | delete `!` | No. `neighbors &= bit(u)` keeps `bit(u)`; the inner loop runs for ever when the test fails. |
| src/matching.rs:266 col 18 (`maximum_matching`) | `+` to `*` | No. `1 * nu` misses the target by one, no pair is found, and `set` stays the same. |
| src/matching.rs:266 col 18 (`maximum_matching`) | `+` to `-` | No. `1 - nu` misses the target (or wraps), and `set` stays the same. |
| src/matching.rs:266 col 34 (`maximum_matching`) | `&` to `^` | No. The recursive set has bits outside `rest`; when no candidate gives `target`, `set` stays the same. |
| src/matching.rs:266 col 34 (`maximum_matching`) | `&` to `\|` | No. Same as above. |
| src/matching.rs:266 col 36 (`maximum_matching`) | delete `!` | No. `nu_on(bit(u)) = 0`, so the test passes only for `target = 1`; otherwise `set` stays the same. |
| src/matching.rs:266 col 45 (`maximum_matching`) | `==` to `!=` | No. Pairs that do not keep the maximum are taken, `target` can stay above the real matching size of the rest, and then `set` stops changing. |
| src/matching.rs:271 col 24 (`maximum_matching`) | `-=` to `+=` | No. `target` grows, and `while target > 0` has no other stop. |
| src/matching.rs:271 col 24 (`maximum_matching`) | `-=` to `/=` | No. `target /= 1` never changes `target`. |
| src/matching.rs:272 col 28 (`maximum_matching`) | `&` to `\|` | No. `set = rest \| !bit(u)` grows, so the loop does not converge. |

These are infinite loops only in the mutated code; the real code terminates and no change
to `src/` is made in this row.
