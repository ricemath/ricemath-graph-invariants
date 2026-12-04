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

## Validation

Both runs of cargo-mutants 27.1.0 used:

```sh
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-graph-invariants-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-4
```

Each run tested 69 mutants: 58 caught, 8 unviable, the two equivalent `build`
mutants missed, and the `copy_text` mutant timed out. The exit status was 3
because of those documented survivors and the timeout. The first run took
3 minutes; the second took 4 minutes. The focused test binary passed both
tests in less than 0.01 seconds, and both passed during workspace testing.

The project gate passed the workspace tests, no-default-features tests, lint,
documentation, C smoke tests, WebAssembly replay, Python tests, Go checks,
Perl tests, MATLAB/Octave checks, Excel tests, and XLL build and lint checks.
It could not complete the final Wine harness: `wineserver` attempts to create
its socket directory under read-only `/run/user/1001/wine`. Redirecting
`XDG_RUNTIME_DIR` and `TMPDIR` to writable directories did not change that
location. Writable `XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` were sufficient
to resolve an earlier staticcheck cache error. No gate or production code
was changed to bypass these checks; a run with a writable Wine runtime
directory is still required to obtain `GATE GREEN`.
