Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:62:25`, `build` | `u < v` to `u <= v` | A set diagonal bit (`u == v`) returns `InvalidInput` from the check on line 57 before line 62 runs, so the added equality case never inserts an edge. |
| `capi/src/lib.rs:62:25`, `build` | `u < v` to `u > v` | Line 57 accepts a set bit only when the reverse bit is also set, and `Graph::with_edge` calls `join`, which sets both `adj[u]` and `adj[v]` (`src/graph.rs`), so the lower triangle inserts the same undirected edges as the upper triangle. |

These are the same two mutants as in `docs/mutants/capi-10-build.md` and
`docs/mutants/capi-8-build.md`. `Graph` holds only `n` and the adjacency bit
rows, so the order of the `with_edge` calls cannot be seen. For a malformed
adjacency, validation visits the cells in the same order and returns the same
error; the partly built graph is local and is dropped.

The tests in `capi/tests/mutants_11_build.rs` give the same evidence through a
different exported function, as a C caller sees it:

- `every_graph_on_five_vertices_gives_the_core_line_graph_through_the_c_function`:
  Given each of the 1024 simple graphs on five vertices, when
  `rm_graphinv_line_graph` runs, then the return code and `detail.code` are 0,
  `detail.set` is 0, and the output graph is equal to the core
  `chromatic::line_graph` result for the graph built with `Graph::with_edge`.
  The line graph depends on every edge, so an edge that is lost or added by
  `build` changes the output.
- `full_order_and_one_sided_bits_at_the_bound`: Given `n = 32` (exactly at the
  bound) with the edge {30, 31}, the output is the core line graph (one
  vertex). Given one bit without its reverse in the lower or the upper
  triangle, the code is 257, the kind is `RM_GRAPHINV_INVALID_INPUT`,
  `detail.field` is `g`, `detail.set` is 0 and the output is not changed.

## Timeout analysis

At `capi/src/lib.rs:177:13`, `copy_text`, the change of `end -= 1` to
`end /= 1` keeps the index unchanged. When the truncation point is inside a
UTF-8 character, `while !text.is_char_boundary(end)` then has no limit and does
not stop. The real loop decreases `end` by one each time, so it stops after at
most `end` iterations, because index 0 is always a character boundary. The
mutant makes a loop with no limit; the real code is correct, and this row does
not change production code.

## Validation

The new tests pass in 0.01 seconds. `cargo clippy -D warnings` on the new test
and `cargo fmt --all --check` are clean. No production source and no existing
test changed. The cargo-mutants run of step 1 and `tools/gate.sh` were not run
in this session; they are left for the factory check.
