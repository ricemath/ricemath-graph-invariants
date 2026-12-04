Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

| Location | Mutation | Checkable reason |
| --- | --- | --- |
| `capi/src/lib.rs:62`, `build`, `if set && u < v` | `<` to `<=` | A set diagonal bit returns an error at the preceding validation, so equality never reaches insertion. |
| `capi/src/lib.rs:62`, `build`, `if set && u < v` | `<` to `>` | Valid adjacency is symmetric and `Graph::with_edge` uses `join` to OR both endpoint bits, so either orientation inserts exactly the same edges. |

For invalid adjacency, validation reads the unchanged input representation and
returns the same error before inserting the invalid edge. Intermediate graphs
are local and never returned on error. Thus the orientation change also preserves
every invalid-input outcome. No test can distinguish these two mutants from the
original implementation through the public API.

## Regression coverage

The tests in `capi/tests/mutants_3_build.rs` check these boundaries through C exports:

- Given all 496 endpoint pairs at order 32, when component counts are requested,
  then valid pairs match the core and removing either orientation returns 257;
  every diagonal bit is also rejected without changing the output
  (`every_edge_orientation_and_diagonal_is_validated_through_c`).
- Given path and cycle representations at every order from 0 through 32, when
  a line graph is requested, then its order and every adjacency row match the
  core result (`line_graph_output_preserves_core_topology_at_each_order`).
- Given an edge incident to the last vertex at each order from 2 through 32,
  when the order shrinks by one, then C rejects the representation and preserves
  the output (`shrinking_order_rejects_previously_valid_edge_without_writing_output`).
- Given every low-byte kind with positive and negative packed high bits, when
  the exported decoders are called, then both the exact numeric kind and its
  complete nul-terminated name match the documented mapping
  (`signed_packed_codes_decode_every_low_byte_and_exact_name`).

Graph calls also check the exact return code, kind and name, all numeric detail
fields and set bits, field padding, success detail clearing, and final reason nul.
Expected graph results come from the core API, without copied formulas or fixtures.
Existing private `copy_text` tests check zero and short capacities, exact fit,
UTF-8 truncation, final nul, and preservation of bytes outside the destination.

## Timeout analysis

| Location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:177`, `copy_text`, `end -= 1` | `-=` to `/=` | The original loop decreases `end` until a UTF-8 boundary, at latest zero, but division by one leaves a nonboundary offset unchanged and the mutated loop has no iteration limit. |

For example, copying `"é"` into a two-byte destination starts at offset 1,
inside the character. The existing private
`copy_text_cuts_at_a_char_boundary_with_final_nul` test reaches that case.
The mutation therefore hangs; it is not equivalent and is separate from the two
survivors counted above. Production code is unchanged. No defect in the original
implementation was found.

## Validation

Mutation scans use cargo-mutants 27.1.0, offline Cargo, and two workers instead of
four to follow the repository CPU limit. Both complete scans tested 69 mutants:
58 caught, 8 unviable, the two equivalent `build` mutants `MISSED`, and the
documented `copy_text` mutant `TIMEOUT`. The automatic timeout was 71 seconds
initially and 89 seconds in the final scan. Both scans exit 3 for those findings.

All four new tests pass in 0.44 seconds combined in the focused run and 0.12
seconds in the workspace run. Workspace tests and focused Clippy with warnings
denied pass. The full gate exits 0 and ends with `GATE GREEN`, using
`XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh` to keep caches
inside the writable checkout. No production source or fixture was changed.
