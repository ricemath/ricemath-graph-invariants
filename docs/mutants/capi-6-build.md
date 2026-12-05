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

Both mutation runs used cargo-mutants 27.1.0 with this command, under
`nice -n 10` and `CARGO_BUILD_JOBS=2`:

```sh
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-graph-invariants-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-6
```

The first run took three minutes and the second four minutes; each tested 69
mutants: 58 caught, 8 unviable, the two documented equivalents missed, and the
`copy_text` change timed out. Each returned status 3 for those outcomes.

`cargo test --offline --locked --workspace -j 2` passed, including the two new
tests in 0.02 seconds total. Workspace Clippy and formatting passed in the gate.
No production source was changed.

The gate used writable caches via `XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE`
under `target/`. Its first complete pass through the checks stopped at the final
Wine harness because Wine could not create a server directory in read-only
`/run/user/1000`. A repeat uses `XDG_RUNTIME_DIR` under `target/` as well.
The repeat reached the same final harness and failed with the same read-only
server-directory error: this Wine installation still selects `/run/user/1000`
despite the environment override. Both runs passed all preceding checks,
including the XLL cross build, clang-tidy and cppcheck. Neither produced
`GATE GREEN`; the final harness needs an environment where Wine can create its
server directory. No gate checks were bypassed and no protected files changed.
