Previously uncaught: 2; killed by this row: 0; equivalent: 2 (the timeout mutant is covered by a test, see below).

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:62:25`, `build` | `u < v` to `u <= v` | A set diagonal bit (`u == v`) returns `InvalidInput` from the check on line 57 before line 62 runs, so the added equality case never inserts an edge. |
| `capi/src/lib.rs:62:25`, `build` | `u < v` to `u > v` | Line 57 accepts a set bit only when the reverse bit is also set, and `Graph::with_edge` calls `join`, which sets both adjacency rows (`src/graph.rs`), so the lower triangle inserts the same undirected edges. |

These are the same two mutants as in `docs/mutants/capi-11-build.md`. The tests in
`capi/tests/mutants_12_build.rs` compare `build` with the core graph for all 64 graphs on four vertices.

## Timeout: `copy_text`, `end -= 1` to `end /= 1`

The loop `while !text.is_char_boundary(end)` has no other limit than the decrement: with `/= 1`,
`end` never changes, so a text cut inside a multibyte character loops without end. The real code
stops because `end` reaches 0, which is always a boundary. The only callers pass static field and
reason texts; a test in the `#[cfg(test)]` module of `capi/src/lib.rs`
(`copy_text_cuts_at_a_character_boundary`) cuts a two-byte character and so hangs under the mutant
(a timeout kill). The real code is not changed in this row; no unbounded loop exists in the real code.
