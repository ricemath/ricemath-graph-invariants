Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:62`, `build` | `u < v` to `u <= v` | The preceding validation returns an error for every set diagonal bit, so `set` implies `u != v` when insertion is reached and both comparisons select exactly the same edges. |
| `capi/src/lib.rs:62`, `build` | `u < v` to `u > v` | Validation requires symmetric adjacency and `Graph::with_edge` joins both endpoints, so selecting the lower rather than upper triangle rebuilds exactly the same undirected graph. |

These mutations cannot be distinguished through the C exports or `build` itself.
The tests in `capi/tests/mutants_4_build.rs` check walk counts against the core
for orders 0, 1, 2, 31 and 32, and reject diagonal and one-sided edges in both
orientations. They check complete error details, status decoding and untouched
output halves on failure. Existing error-kind tests cover every documented kind.

## Timeout analysis

At `capi/src/lib.rs:177`, `copy_text`, replacing `end -= 1` with `end /= 1`
leaves `end` unchanged. If truncation falls inside a UTF-8 character, the loop
condition remains true forever; there is no iteration limit or other exit.
For example, copying `"aé"` into three bytes starts at byte 2, inside `é`.
The real code decreases `end` until it reaches a character boundary, so it
terminates after at most the initial `end` iterations. Existing unit tests
`copy_text_cuts_at_a_char_boundary_with_final_nul` and
`copy_text_handles_zero_capacity_and_four_byte_utf8_boundaries` exercise this
case and zero capacity. Production code is unchanged in this row.
