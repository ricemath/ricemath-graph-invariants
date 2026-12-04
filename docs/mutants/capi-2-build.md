Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

| Location | Mutation | Checkable reason |
| --- | --- | --- |
| `capi/src/lib.rs:62`, `build`, `if set && u < v` | `<` to `<=` | Every set diagonal bit returns `InvalidInput` at the preceding validation, so the added equality case cannot reach edge insertion. |
| `capi/src/lib.rs:62`, `build`, `if set && u < v` | `<` to `>` | A valid adjacency is symmetric and `Graph::with_edge` calls `join` to set both endpoint bits with OR, so choosing the opposite orientation adds exactly the same edges. |

Invalid representations also behave identically: validation uses the original adjacency,
returns before the current insertion when it finds an invalid bit, and exposes none
of the partially built graph on error. Thus neither mutation changes a C-visible
result, including errors.

`capi/tests/mutants_2_build.rs` checks the exported component and triangle counts
against the core at orders 0, 1, 2, 31 and 32, including edges incident to vertex 31.
It checks rejection of every diagonal bit at order 32, asymmetric adjacency,
symmetric bits outside order 31, and order 33. It checks unchanged outputs on
errors, numeric detail fields and set bits, and every documented error kind/name
through the exported decoders. These tests exercise the equivalence boundaries;
they cannot kill equivalent mutations.

`rebuilt_topology_preserves_spectrum_bits_and_output_bounds` also compares the
exported adjacency spectrum with the core spectrum bit for bit for a 32-vertex
graph with unequal degrees and edges incident to vertices 30 and 31. Given that
graph, when the caller supplies capacities 31, 32 and 33, then the short buffer
returns 513 without changing either output, while sufficient buffers return the
core count and spectrum and preserve the trailing sentinel. The test is in
`capi/tests/mutants_2_build.rs` and checks the detail fields for both outcomes.

## Timeout analysis

| Location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:177`, `copy_text`, `end -= 1` | `-=` to `/=` | The original loop decreases `end` to a UTF-8 boundary (at worst zero), but division by one leaves a nonboundary index unchanged and the mutated loop has no iteration limit. |

For example, copying `"aé"` into three bytes starts at byte index 2, inside `é`.
The existing `copy_text_cuts_at_a_char_boundary_with_final_nul` test reaches this
case. The new private `copy_text_handles_zero_capacity_and_four_byte_utf8_boundaries`
test additionally checks capacities 0 through 8, four-byte character truncation,
the final nul at each nonempty capacity, and bytes beyond the destination slice.
The timeout mutation is separate from the two survivors counted above.
Production code is unchanged; the unbounded mutated loop is reported for review.

## Validation

Mutation checks use cargo-mutants 27.1.0 with offline Cargo and two workers,
following the repository's CPU limit (`-j 2` instead of the packet's `-j 4`).
The initial scan completed all 69 mutants: 58 caught, 8 unviable, the two
`build` mutations above `MISSED`, and the documented `copy_text` mutation
`TIMEOUT` (57-second automatic test limit).
The final scan on the completed tests produced the same counts: 69 tested,
58 caught, 8 unviable, 2 equivalent `MISSED`, and 1 `TIMEOUT` (56-second
automatic test limit). Both scans exit 3 because the survivors are equivalent
and the documented mutation times out.

The five exported regression tests and two private `copy_text` tests pass;
each focused test group finishes in 0.00 seconds. The added spectrum test also
passes Clippy with warnings denied.

The full project gate exits 0 and ends with `GATE GREEN` using
`XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh`. The cache override
keeps staticcheck's cache writable in a restricted workspace; the default-cache
attempt stopped at Go staticcheck with a read-only filesystem error.
