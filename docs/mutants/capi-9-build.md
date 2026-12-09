Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:62`, `build` | `u < v` to `u <= v` | A set diagonal bit (`u == v`) returns `InvalidInput` from the check on line 57 before line 62 runs, so the added equality case never inserts an edge. |
| `capi/src/lib.rs:62`, `build` | `u < v` to `u > v` | Line 57 accepts a set bit only when the reverse bit is also set, and `Graph::with_edge` calls `join`, which sets both `adj[u]` and `adj[v]` (`src/graph.rs`), so the lower triangle inserts the same undirected edges as the upper triangle. |

A C caller cannot see either comparison change. For malformed adjacency,
validation visits the cells in the same order and returns the same error before
any output is written. The partly built graph is local and is dropped.

The tests in `capi/tests/mutants_9_build.rs` give evidence for both readings
of the comparison through the exported functions:

- `every_graph_on_four_vertices_gives_core_results_through_c`: Given all 64
  simple graphs on four vertices, when `rm_graphinv_triangle_count`,
  `rm_graphinv_component_count` and `rm_graphinv_matching_polynomial` run, then
  each returns code 0 and the same value as the core function on the core graph
  built with `Graph::with_edge`.
- `a_path_through_vertex_31_gives_core_results_through_c`: Given order 32 with
  a path through vertices 0 to 31, and a triangle that uses vertex 31, when the
  same functions run, then the results are equal to the core results.
- `one_sided_and_diagonal_bits_give_invalid_input_for_g_through_c`: Given one
  bit without its reverse in either triangle, or a diagonal bit, when
  `rm_graphinv_triangle_count` runs, then the code is 257, the kind is 1, the
  kind name is `invalid_input`, the detail has `set` 0 and field `g`, and the
  output is not changed.

## Timeout analysis

At `capi/src/lib.rs:177`, `copy_text`, the change of `end -= 1` to `end /= 1`
keeps the index unchanged. When the truncation point is inside a UTF-8
character, `while !text.is_char_boundary(end)` then has no limit and does not
stop. For example, a copy of `"aé"` into three bytes starts at byte 2, inside
`é`. The real loop decreases `end` by one each time, so it stops after at most
`end` iterations, because index 0 is always a character boundary. This row
does not change production code.

## Validation

The `cargo mutants` command of the row needed an approval that this session did
not have, so the row used the manual fallback: each of the two changes at
`capi/src/lib.rs:62` was made by hand, `cargo test --offline -p
ricemath-graph-invariants-capi` ran, and the change was undone. With each
change, every capi test passed, the new tests included. `capi/src/lib.rs` is
equal to the base. The new tests run in less than 2 seconds in total.
