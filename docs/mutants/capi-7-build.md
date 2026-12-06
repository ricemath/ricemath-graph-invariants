Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:62`, `build` | `u < v` to `u <= v` | A set diagonal bit is rejected by the preceding validation before insertion, so the added equality case cannot insert an edge. |
| `capi/src/lib.rs:62`, `build` | `u < v` to `u > v` | Validation requires symmetric adjacency and `Graph::with_edge` sets both endpoint bits, so selecting the opposite triangle inserts the same undirected edges. |

For malformed adjacency, validation still visits every cell and returns the same
error before any graph is returned; the partially rebuilt graph is local.
Neither comparison change has an observable effect through the C API.

The tests in `capi/tests/mutants_7_build.rs` provide boundary evidence:

- `symmetric_graphs_preserve_core_spectrum_at_order_boundaries`: Given all 64
  simple graphs on four vertices and orders 0, 1 and 32, when the C export
  rebuilds them, then spectra match the core result bit for bit, including
  untouched output padding, and successful detail fields are cleared.
- `diagonal_bits_are_rejected_before_edge_insertion`: Given a diagonal bit at
  each of the 32 positions, when the C export runs, then status is exactly 257,
  kind is 1, name is `invalid_input`, detail has zero numeric fields and set bits
  with fully nul-padded strings, and output and count remain untouched.
- `error_kind_names_ignore_argument_position_for_every_kind`: Given every
  defined kind and an unknown kind with several argument positions, when the
  exported helpers run, then the low-byte kind and exact name are preserved;
  a null graph also returns exactly 259 with complete detail and unchanged output.

## Timeout analysis

At `capi/src/lib.rs:177`, `copy_text`, replacing `end -= 1` with `end /= 1`
leaves the index unchanged. When truncation is inside a UTF-8 character,
`while !text.is_char_boundary(end)` has no iteration limit and never exits.
For example, copying `"aé"` into three bytes starts at byte 2, inside `é`.
The original loop strictly decreases the index, reaches a boundary after at
most its initial value in iterations, and cannot pass zero (always a boundary).
Existing private tests already exercise UTF-8 truncation, short and empty
buffers, and exact-capacity final nul termination. Production code is unchanged.

## Validation

The initial cargo-mutants 27.1.0 run tested 69 mutants: 59 caught, 8 unviable,
1 missed (`build`, `<` to `<=`) and 1 timeout (`copy_text`, `-=` to `/=`).
Both originally reported comparison mutants remain classified by the code facts
above; a reported catch alone does not establish an observable difference.
The final run uses the completed test file.

Commands use `nice -n 10`; mutation workers share two jobserver tasks:

```sh
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-graph-invariants-capi -f capi/src/lib.rs --no-shuffle -j 4 --jobserver-tasks 2 -o target/mutants-capi-7
cargo test --offline --locked -j 2 --workspace
```

The workspace tests and focused Clippy pass. The three new tests initially
passed in 0.09 seconds total. No production source or existing tests changed.

The final run completed in seven minutes: 69 mutants tested, 58 caught,
8 unviable, 2 missed and 1 timeout (exit status 3). Its only MISSED entries were
`capi/src/lib.rs:62:25`, `<` to `>` and `<` to `<=`, both listed above.
Its only TIMEOUT entry was `capi/src/lib.rs:177:13`, `-=` to `/=` in
`copy_text`, stopped by the test runner after 150 seconds; the mutated loop
itself has no limit. No additional survivor or production defect was found.

The gate passed every preceding check, including workspace tests, host and
firmware no_std checks, C smoke and linking examples, WebAssembly and MATLAB
fixture replay, Python tests, Go race tests and cross builds, Perl tests, Excel
tests, and the XLL Windows build and lint checks. It stopped at the final
`XLL: UDF harness under wine` step: `wineserver` could not create its server
directory under `/run/user/1000/wine` because that filesystem is read-only.
The gate exited 1 and did not print `GATE GREEN`. Writable cache and runtime
locations under `target/` did not prevent Wine from selecting that directory.
The remaining harness needs an environment with a writable Wine server path;
no gate check was bypassed and no environment configuration file was changed.
