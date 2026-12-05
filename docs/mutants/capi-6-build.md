Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:62`, `build` | `u < v` to `u <= v` | A set diagonal bit is rejected at lines 57–60 before insertion, so equality cannot reach this comparison with `set` true. |
| `capi/src/lib.rs:62`, `build` | `u < v` to `u > v` | Symmetry validation requires both directions of every edge and `Graph::with_edge` joins both endpoints, so either triangle inserts exactly the same undirected edges. |

Neither survivor has an observable difference that a regression test can kill.
The tests in `capi/tests/mutants_6_build.rs` supply additional boundary evidence:

- `every_single_edge_at_maximum_order_matches_core_through_c`: Given all 496
  endpoint pairs at order 32, when each graph is rebuilt and passed through
  `rm_graphinv_walk_count`, then its topology and split output agree with the
  core crate, status is zero, and the complete detail is cleared.
- `diagonal_and_asymmetric_bits_at_last_vertex_preserve_c_output`: Given a
  diagonal bit or either unmatched direction involving vertex 31, when passed
  through that export, then status is 257, kind is 1, name is `invalid_input`,
  output is untouched, and detail strings match the core error with zero numeric
  fields, zero set bits and nul padding through the final buffer element.

## Timeout analysis

At `capi/src/lib.rs:177`, `copy_text`, changing `end -= 1` to `end /= 1`
leaves `end` unchanged. If truncation falls inside a UTF-8 character, the
`while !text.is_char_boundary(end)` loop has no iteration limit and never exits.
For example, `"aé"` copied into three bytes starts at byte 2, inside `é`.
The original loop decreases `end` until a character boundary, with zero always
being a boundary; at most the initial `end` iterations are possible.
Existing private-helper tests cover this input, zero capacity, short buffers,
ASCII truncation, four-byte UTF-8 truncation and the final nul at exact capacity.
No production code was changed; the unbounded loop occurs only in the mutant.

## Validation

Validation results will be recorded after the mutation runs and project gate.
