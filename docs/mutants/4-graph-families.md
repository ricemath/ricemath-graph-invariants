Previously uncaught: 6; killed by this row: 0; equivalent: 6.

The six survivors listed in the work packet are equivalent for the supported
inputs; boundary tests in `tests/mutants_4_graph_families.rs` and the eigen unit
module check the relevant results without claiming to kill equivalent changes.
Locations below refer to the production source, whose lines are unchanged.

| Location | Mutation | Checkable equivalence reason |
| --- | --- | --- |
| `src/eigen.rs:62`, `rotate` | `>` to `>=` | Only equality at `abs(theta) = 1/epsilon` changes branch, where `theta * theta + 1` rounds to `theta * theta` for both sealed float types, its square root is exactly `abs(theta)`, and both branches yield the same signed reciprocal power of two. |
| `src/families.rs:204`, `labeled_tree_count` | `<` to `<=` | Only `n = 2` changes branch, and the original checked power is `2^0 = 1`, equal to the shortcut. |
| `src/families.rs:375`, `unlabeled_tree_count` | `<` to `<=` | Only `n = 3` changes branch, and rooted counts `r(1) = 1`, `r(2) = 1`, `r(3) = 2` make the original result `2 - (1 + 1)/2 = 1`, equal to the shortcut. |
| `src/graph.rs:455`, `Graph::without_vertex` | `\|` to `^` | The low mask contains only bits below `v` and the shifted high part contains only bits at or above `v`, so their disjoint union equals their XOR. |
| `src/graph.rs:496`, `Graph::contract` | `\|` to `^` | Common neighbors omitted by XOR already have edges to `a` in the copied graph `g`, and the loop only adds edges before removing `b`. |
| `src/graph.rs:831`, `Edges::next` | `+` to `*` | Changing `low_bits(self.u + 1)` to `low_bits(self.u * 1)` exposes only the diagonal bit, which is always zero in a simple graph. |

The eigen boundary test checks both signs and both `f32` and `f64` by result
bits. Graph tests cover the highest vertex label, deletion across both parts
of a bitset, contraction with common and exclusive neighbors, and ordered,
exhausted iteration. Small tree counts follow directly from unique trees at
the shortcut boundaries, rather than copied fixture values.

## Timeout review

There is no explicit iteration cap in either `gcd` or `Edges::next`.
The unchanged algorithms terminate through decreasing remainders, increasing
vertex indices and clearing edge bits; the mutations below can break those
arguments. No production fix is included in this tests-only row.

| Location | Mutation | Iteration limit and termination effect |
| --- | --- | --- |
| `src/families.rs:80`, `gcd` | `%` to `/` | No cap; `(a, b) = (1, 1)` repeats forever because the quotient stays 1. |
| `src/graph.rs:826`, `Edges::next` | return `Some([0; 2])` | No cap; every call produces another item, so a consumer waiting for `None` can run forever. |
| `src/graph.rs:826`, `Edges::next` | return `Some([1; 2])` | No cap; every call produces another item, so a consumer waiting for `None` can run forever. |
| `src/graph.rs:827`, `Edges::next` | `+=` to `*=` | No cap; an edgeless graph with at least one vertex keeps `u = 0` and `rest = 0` forever inside the while loop. |
| `src/graph.rs:834`, `Edges::next` | `&=` to `\|=` | No cap across calls; an edge bit is never cleared, so a consumer can receive the same edge forever. |
| `src/graph.rs:834`, `Edges::next` | `-` to `+` | No cap across calls; a single set bit above bit zero survives `rest & (rest + 1)`, so iteration can repeat forever. |
| `src/graph.rs:834`, `Edges::next` | `-` to `/` | No cap across calls; `rest & (rest / 1)` leaves every nonzero remainder unchanged, so iteration can repeat forever. |

The eigen solver separately has a fixed `MAX_SWEEPS = 64` limit; none of the
seven reported timeout mutations is in that solver. The timeout mutations show
unbounded mutated loops, not a defect in the unchanged production algorithms.

## Validation

Using cargo-mutants 27.1.0, a post-change scan filtered to exactly the six
locations above completed in three minutes: six tested, six MISSED, as expected
for equivalent changes. The unfiltered scan found 426 candidates and confirmed
the eigen survivor before it was interrupted to fit the session budget; the
two exhaustive scans requested by the packet were not completed. Mutation
workers were limited to two, following the repository's CPU limit.

The retained XLL include-cleaner findings are resolved by direct `stddef.h`
includes in `excel-xll/src/xll.c` and `excel-xll/tests/harness.c`; neither file
includes `corecrt.h`. The gate's exact XLL clang-tidy invocation exits 0.
The graph/family boundary tests and all six eigen unit tests also pass.

The complete gate exits 0 with final line `GATE GREEN` when run as
`XDG_CACHE_HOME="$PWD/target/tool-cache" GOLANGCI_LINT_CACHE="$PWD/target/golangci-cache" nice -n 10 tools/gate.sh`.
These environment overrides keep lint caches writable in the checkout; the
first run stopped because the default staticcheck cache was read-only.
The gate skips XLL build, lint and Wine stages because the Windows Rust target
is absent; the exact XLL clang-tidy command was therefore also run directly,
as reported above. The XLL build and Wine harness were not run in this session.
