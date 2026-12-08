Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:62:25`, `build` | `u < v` to `u <= v` | A set diagonal bit (`u == v`) returns `InvalidInput` from the check on line 57 before line 62 runs, so the added equality case never inserts an edge. |
| `capi/src/lib.rs:62:25`, `build` | `u < v` to `u > v` | Line 57 accepts a set bit only when the reverse bit is also set, and `Graph::with_edge` calls `join`, which sets both `adj[u]` and `adj[v]` (`src/graph.rs`), so the lower triangle inserts the same undirected edges as the upper triangle. |

These two mutants are the same as the two listed in `docs/mutants/capi-8-build.md`.
`Graph` holds only `n` and the adjacency bit rows, so the order of the
`with_edge` calls cannot be seen. For a malformed adjacency, validation visits
the cells in the same order and returns the same error. The partly built graph
is local and is dropped.

The tests in `capi/tests/mutants_10_build.rs` give the same evidence through an
exported function, as a C caller sees it:

- `every_graph_on_four_vertices_matches_the_core_result_through_the_c_function`:
  Given each of the 64 simple graphs on four vertices, when
  `rm_graphinv_maximum_matching` runs, then the return code and `detail.code`
  are 0, `detail.set` is 0, and the pairs are equal to the core
  `matching::maximum_matching` result for the graph built with `Graph::with_edge`.
- `diagonal_and_one_sided_bits_give_invalid_input_at_position_one`: Given one
  diagonal bit or one bit without its reverse in either triangle, when
  `rm_graphinv_maximum_matching` runs, then the code is 257, the kind is
  `RM_GRAPHINV_INVALID_INPUT`, `detail.field` is `g`, `detail.set` is 0 and the
  outputs are not changed.

## Timeout analysis

At `capi/src/lib.rs:177:13`, `copy_text`, the change of `end -= 1` to
`end /= 1` keeps the index unchanged. When the truncation point is inside a
UTF-8 character, `while !text.is_char_boundary(end)` then has no limit and does
not stop. The real loop decreases `end` by one each time, so it stops after at
most `end` iterations, because index 0 is always a character boundary. The
mutant makes a loop with no limit; the real code is correct, and this row does
not change production code.

## Validation

The new tests pass in less than 0.01 seconds. `cargo clippy --all-targets -D
warnings` and `cargo fmt --check` are clean for the crate. No production source
and no existing test changed. The cargo-mutants run of step 1 and
`tools/gate.sh` were not run in this session; they are left for the factory
check.
