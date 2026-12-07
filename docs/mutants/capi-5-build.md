Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:62`, `build` | `u < v` to `u <= v` | Set diagonal bits return an error before insertion, so `set` implies `u != v` at this comparison and both predicates select the same edges. |
| `capi/src/lib.rs:62`, `build` | `u < v` to `u > v` | Validation requires symmetric adjacency and `Graph::with_edge` joins both endpoints, so either triangle inserts exactly the same undirected edges. |

Neither survivor can be killed by an observable-behavior test. The new tests in
`capi/tests/mutants_5_build.rs` provide additional boundary evidence:

- `every_simple_graph_through_order_five_rebuilds_exactly`: Given every simple
  graph of orders zero through five, when rebuilt and passed
  through the exported characteristic-polynomial function, then its full topology
  and all output coefficients agree with the core graph and polynomial.
- `each_diagonal_is_rejected_before_insertion_at_every_order`: Given a loop
  at every vertex of every order one through 32, when passed through
  that export, then status is exactly 257, kind is 1, name is `invalid_input`,
  output stays unchanged, and all detail fields, set bits and string padding agree.

## Timeout analysis

At `capi/src/lib.rs:177`, `copy_text`, changing `end -= 1` to `end /= 1`
leaves `end` unchanged. When truncation falls inside a UTF-8 character, its
`while !text.is_char_boundary(end)` loop has no iteration limit and never exits.
For example, copying `"aé"` into three bytes sets `end` to 2, inside `é`.
The real decrement reaches a character boundary in at most the initial `end`
iterations. Existing private-helper tests already exercise UTF-8 truncation,
zero capacity and the final nul. No production change is needed or made here.

## Validation

Both runs used cargo-mutants 27.1.0, offline, with this command (under
`nice -n 10` and `CARGO_BUILD_JOBS=2`):

```sh
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-graph-invariants-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-5
```

Each run tested 69 mutants in three minutes: 58 caught, 8 unviable, the two
equivalent comparisons missed, and the `copy_text` change timed out. Both
returned status 3 due to these documented outcomes. The repeated run included
the new regression tests.

`cargo test --offline --workspace -j 2` passed. The focused test binary passed
both tests in 1.50 seconds under concurrent validation load; the gate ran both
in 0.25 seconds total. Formatting and workspace Clippy passed.

The first gate passed Rust, C, firmware, WebAssembly and Python checks, then
stopped because staticcheck could not write its default cache on a read-only
filesystem. The repeated gate used
`XDG_CACHE_HOME="$PWD/target/gate-cache"` and
`GOLANGCI_LINT_CACHE="$PWD/target/golangci-cache"`, resolving that cache error.
It passed Go lint, race tests and cross builds, Perl checks and tests,
MATLAB/Octave checks and tests, Excel checks and tests, and the XLL cross build.

The repeated gate exited 1 at XLL clang-tidy: `misc-include-cleaner` reports
that no header providing `size_t` is directly included at
`excel-xll/src/xll.c:17:42` and `excel-xll/tests/harness.c:25:5`.
These existing files are outside this row's allowed paths and were not changed.
The final XLL harness was not reached; no `GATE GREEN` was produced.
A gate run after the owner resolves those unrelated lint errors remains needed.
