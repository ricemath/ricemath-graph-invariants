Not caught before this row: 13; killed by this row: 0; equivalent: 13.

Lines are those of the packet; the functions and operators were found at the same places
in the current source. The mutants were checked by hand (each change made, tests run,
change undone). Rust gives `^` and `&` a higher precedence than `|`, and all bit operators
a higher precedence than `!=`; the reasons below use this. Boundary tests for the facts
named here: `tests/mutants_7_chromatic_graph.rs`.

## Equivalent mutants

| Location | Mutation | Why the result cannot change |
|---|---|---|
| src/chromatic.rs:137 col 53 (`colourable`) | `\|` to `^` | The colour classes are disjoint vertex sets, so the XOR fold of the classes equals their OR fold. |
| src/chromatic.rs:142 col 47 (`colourable`) | `&` to `^` | The expression only orders the uncoloured vertices (saturation key); the backtracking still tries every class for the chosen vertex, so the answer is the same and only the search order changes. |
| src/chromatic.rs:142 col 47 (`colourable`) | `&` to `\|` | Same as above: only the key of `max_by_key` that picks the next vertex changes, not the set of colourings searched. |
| src/chromatic.rs:142 col 64 (`colourable`) | `!=` to `==` | Same as above: the saturation count picks the next vertex only; any vertex order gives an exact search. |
| src/chromatic.rs:202 col 57 (`line_graph`) | `+` to `*` | `skip(i * 1)` adds the pair `(i, i)`, and `Graph::with_edge` returns the graph unchanged when `u == v`. |
| src/eigen.rs:62 col 28 (`rotate`) | `>` to `>=` | At `\|theta\| = 1/EPSILON` (a power of two) `sqrt(theta^2 + 1)` rounds to `\|theta\|`, so both branches give `t = HALF / theta` exactly. |
| src/families.rs:240 col 10 (`labeled_tree_count`) | `<` to `<=` | For `n = 2` the shortcut gives `1` and the formula gives `2^0 = 1`. |
| src/families.rs:435 col 10 (`unlabeled_tree_count`) | `<` to `<=` | For `n = 3` the shortcut gives `1` and the rooted-count formula gives the one tree on 3 vertices (the path), also `1`. |
| src/graph.rs:507 col 31 (`Graph::without_vertex`) | `\|` to `^` | `b & low_bits(v)` holds only bits below `v` and `high << v` only bits at `v` and above, so the two parts are disjoint and XOR equals OR. |
| src/graph.rs:552 col 41 (`Graph::contract`) | `\|` to `^` | A common neighbour `w` of `a` and `b` drops out of `merged`, but `g` already has the edge `{a, w}`, so `join` is not needed for it. |
| src/graph.rs:923 col 69 (`Edges::next`) | `+` to `*` | `low_bits(u)` instead of `low_bits(u + 1)` keeps bit `u` only, and no `Graph` has a loop (`from_edges` and `with_edge` reject `u == v`). |
| src/independence.rs:66 col 30 (`independence_of`) | `\|` to `^` | `v` is not in `g.neighbors(v)` (no loops), so `bit(v) ^ neighbors(v)` equals `bit(v) \| neighbors(v)`. |
| src/independence.rs:270 col 52 (`domination_terms`) | `\|` to `^` | `^` binds tighter than `\|`, so the mutant is `covered \| (bit(v) ^ neighbors(v))`, and `v` is not in its own neighbour set. |

The three mutants at src/chromatic.rs:142 could in principle be seen as a slower search,
but no graph of at most 32 vertices was found where the saturation order is fast and the
static degree order is slow by a margin that a test under 5 seconds can measure.

## Mutants with a test run over 120 seconds

| Location | Mutation | Is there an iteration limit? |
|---|---|---|
| src/families.rs:80 col 19 (`gcd`) | `%` to `/` | No. For `gcd(1, 1)` the loop keeps `a = b = 1` because `1 / 1 = 1`, and `while b != 0` has no other stop. |
| src/graph.rs:919 col 20 (`Edges::next`) | `+=` to `*=` | No. When `u = 0` and `rest = 0`, `u *= 1` keeps `u = 0`, so `while self.rest == 0` never ends. |
| src/graph.rs:926 col 19 (`Edges::next`) | `&=` to `\|=` | No. `rest \|= rest - 1` never clears `rest`, so the iterator never returns `None` and each caller loop (`for` over `edges()`) runs with no limit. |
| src/graph.rs:926 col 32 (`Edges::next`) | `-` to `+` | No. For `rest = 0b10`, `rest & (rest + 1) = 0b10`, so `rest` stops changing and the iterator never ends. |
| src/graph.rs:926 col 32 (`Edges::next`) | `-` to `/` | No. `rest & (rest / 1) = rest`, so the iterator returns the same edge for ever. |

These are infinite loops only in the mutated code; the real code is correct and no
change to `src/` is made in this row.
