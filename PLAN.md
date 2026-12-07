# PLAN: ricemath-graph-invariants

Status 2026-12-01: 0.1.0 ready for the owner's publish. Nothing is published. Plan source: the owner's
`ricemathplan` directory (domains/disc-discrete-esoteric.md row DISC-9; 08-owner-decisions.md;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Why this crate is still worth it (the petgraph overlap)

1. `petgraph` is the Rust graph crate: storage, traversal, shortest paths, flows, isomorphism; it has no chromatic, Tutte, matching or independence polynomial, no spectra and no enumeration counts.
2. Other Rust graph crates (`graphalgs`, `rustworkx-core`) add algorithms, not these invariants; NetworkX and SageMath have them, in Python.
3. This crate is `no_std`, allocates nothing (a graph is 32 bitsets) and gives exact integer results with checked overflow, plus spectra in `f32` and `f64`.
4. Every value is checked against an independent second route (exact Python, brute force, sympy, mpmath at 60 digits), with fixtures and stated bounds.
5. Clean provenance (no NetworkX, igraph or SageMath code read) and a no-dependency core that bindings and calculator pages can wrap; it does not compete with petgraph storage and can take a petgraph graph through `Graph::from_edges`.

## Scope of release 0.1

Graph invariants of small simple undirected graphs (at most `MAX_VERTICES = 32` vertices):

- Spectra (seed, `f32` and `f64`): adjacency, Laplacian `L = D - A`, signless Laplacian `Q = D + A`,
  normalized Laplacian `I - D^(-1/2) A D^(-1/2)`, ascending, into a caller slice.
- The spanning tree count (seed, `u128`).
- The characteristic polynomials of `A` and `L` (exact, `i128` coefficients).
- The chromatic polynomial and the chromatic number.
- The Tutte polynomial (graphs of at most `MAX_TUTTE_EDGES = 24` edges).
- The matching polynomial and the perfect matching count.
- The independence and clique polynomials and numbers.
- Counts of graph families on `n` vertices: labeled graphs, connected labeled graphs, labeled trees,
  unlabeled graphs (Polya), unlabeled trees (Otter), each up to a stated `n`.
- Distance and cycle invariants: components, diameter, radius, Wiener index, girth, triangles.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; the square root through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until
the owner publishes; dependency `libm` only, no dev-dependency, no dependency on another ricemath crate
or on `petgraph`; lint standard v1 from the first commit.

Adjustments to the plan row DISC-9 (2026-12-01):

1. "Small graphs" is fixed as at most 32 vertices (one `u32` bitset per vertex); the Tutte polynomial
   takes at most 24 edges. The exponential functions (chromatic, Tutte, matching, independence) state
   their cost; the fixtures stay at 10 to 16 vertices for them.
2. NetworkX (BSD) is named by the plan as the oracle. It is not installed on the machine of the seed
   session (checked 2026-12-01), so it was not called. The routes use exact Python (integers and
   fractions), brute force, sympy 1.14.0, numpy and scipy instead (see "Sources and validation routes").
3. "Enumerations of graph families" is five counts with closed forms or recurrences (labeled graphs,
   connected labeled graphs, labeled trees, unlabeled graphs, unlabeled trees). Counts that need a
   search (regular graphs) are later; unlabeled connected graphs and forests came as an extension
   (spec/families_euler.yaml), as did the flow and reliability polynomials (spec/tutte_more.yaml).
4. The Laplacian spectra were planned as a row; they need only the matrix builders of the seed, so the
   seed writes them (a row of three one-line wrappers is too small).
5. Results are exact integers wherever the invariant is an integer; a result or intermediate value that
   does not fit `u128`/`i128` is `Error::NoValue`, never a wrapped value.

Later, not in 0.1: graphs above 32 vertices (a bitset of `u64` or slices), multigraphs and directed
graphs as inputs, weighted graphs, graph isomorphism and canonical forms, the Tutte polynomial above 24
edges (a faster method), more enumerations, eigenvectors, a
`petgraph` adapter (a separate crate: no dependency here), the Python package (its own repository),
calculator pages, other languages, the platform matrix of the owner decision of 2026-11-28.

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float` (`f32`, `f64`): `ZERO`, `ONE`, `HALF`, `EPSILON`, `MANTISSA_DIGITS`, `from_f64`, `from_u32`, `from_usize`, `to_f64`, `abs`, `sqrt` (libm), `is_finite`. |
| C2 | `Graph`: `n <= 32` vertices `0..n`, one `u32` adjacency bitset per vertex, `Copy`, no loops, no repeated edges. Constructors `empty`, `from_edges` (checked: vertex range, loop, repeat); builders `path`, `cycle`, `complete`, `complete_bipartite`, `star`, `wheel`, `hypercube`, `grid`, `petersen`; reads `order`, `size`, `has_edge`, `neighbors`, `degree`, `vertex_set`, `edges`; edits `complement`, `without_edge`, `with_edge`, `without_vertex`, `contract` (merges parallel edges). |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`. Inputs are checked first, in the order of the arguments. |
| C4 | `IntPoly`: `i128` coefficients from `x^0` up to degree `<= 32`, zeros above the degree, `coefficients`, `coefficient`, `degree`, `evaluate` (checked). `TuttePoly`: `u64` coefficients `t_ij` of `x^i y^j`, `i, j <= 24`, `x_degree`, `y_degree`, `coefficient`, `evaluate` (checked). Both are fixed arrays. |
| C5 | Exact functions use checked integer arithmetic; an overflow is `Error::NoValue`. The methods in the stub docs are stated so that the fixture error rows (overflow) do not depend on the author. |
| C6 | Spectra: the matrix is built in `T` (normalized entry `-(1 / sqrt(d_u d_v))`, the product exact), then the cyclic Jacobi method (`src/eigen.rs`): stop when the sum of the squares of the upper off-diagonal entries is at most `eps^2` times the squared Frobenius norm, at most 64 sweeps (`NoValue`), eigenvalues sorted ascending. Only `+ - * /` and `sqrt` are used, so `tools/oracle/mirror.py` repeats it bit for bit. |
| C7 | The spanning tree count: the reduced Laplacian determinant modulo three primes near `2^62`, joined by the Chinese remainder theorem; exact for every graph of the type; `NoValue` above `u128::MAX` (`K_32`). |
| C8 | Accuracy of the spectra: each fixture row holds its bound `max_i |y_i - o_i| <= k eps scale`, `scale = max(1, max |o_i|)`, `k` the smallest power of two at least 8 times the largest error of the float mirror, at least 32 (largest mirror error 5.2 in `f64` and 6.0 in `f32`, so `k <= 64`). Exact functions: equality. |
| C9 | One public module per row (`charpoly`, `chromatic`, `tutte`, `matching`, `independence`, `families`, `metric`), declared in the seed. A stub holds only its doc (row, signatures, input rules, method). Only the seed functions are re-exported at the crate root now; the report row adds the others, so no function row edits `src/lib.rs`. |

## Fixture format: exact and float in one scheme

Three files, all written by `tools/oracle/gen_fixtures.py` with the same header style and the MANIFEST:

- `tests/fixtures/exact.tsv` (903 rows; 23 functions): columns `function case graph ints error o x`.
  `graph` is `n:u-v,u-v,...` (`-`: none), `ints` the integer arguments, `o` the exact integers (a
  polynomial as its coefficients from `x^0` up; the Tutte polynomial as `dx;dy;` and the coefficients
  row-major), `x` the route X integers or `-`. The check is equality with `o` and with `x`.
- `tests/fixtures/values.tsv` and `values_f32.tsv` (212 rows each; the 4 spectra): columns `function
  case graph ints error o scale k x`; the same graphs in both files (`ints` is the output slice length);
  the check is the bound of design point C8.
- Error rows (`NoValue`, `InvalidInput:<name>`) have `-` in the value fields in every file.

`tests/common/mod.rs` has one replay helper per kind (`replay_exact`, `replay_float`).

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written from
the definitions (`PROVENANCE.md`). Each spec cites its books and papers with `read: none` and the
locator `missing`. No code of NetworkX, igraph, SageMath or petgraph was read or copied.

| Route | What | Where |
|---|---|---|
| O | Exact: the definition or a standard method in Python integers and fractions (Kirchhoff by fraction elimination, Faddeev-LeVerrier, deletion-contraction, vertex recursions, breadth-first search, the counting formulas). Spectra: mpmath `eigsy` at 60 digits of the exact matrix | `tools/oracle/formulas.py`, the `o` column |
| S | A second method sharing no code with O: brute force over edge subsets, vertex subsets, colourings and permutations; independent-set partitions; subset expansion of the Tutte polynomial; Floyd-Warshall; the logarithm of the exponential generating function; Burnside; the Euler transform; polynomials from mpmath eigenvalues at 90 digits; mpmath `eighe` for the spectra (largest gap 7e-61). 806 exact checks; the generator stops on any difference | the generator only |
| X | sympy 1.14.0 `charpoly` and `det` (n <= 16 for charpoly), scipy 1.16.3 `csgraph` (components, distances), numpy 2.3.5 `eigvalsh` (spectra) and `trace(A^3)`, a brute force census of all graphs on n <= 5 vertices; 383 exact rows and every spectrum row have an `x`. None for the chromatic, Tutte, matching and independence polynomials and the girth (no library on the machine has them): route S and P take its place | the `x` column |
| P | Properties and closed forms of families (`K_n`, `C_n`, `P_n`, `K_{a,b}`, Petersen, hypercubes), identities between invariants (`T(1,1)` = tree count, matching = characteristic polynomial for forests, deletion-contraction, trace identities) | the test files |

Hard cases in the fixtures: the graph with no vertex and graphs with isolated vertices; graphs that are
not connected (`NoValue` for diameter, radius, Wiener index); forests (`NoValue` for the girth);
32-vertex graphs (`K_32`, `K_16,16`, `Q_5`, `P_32`, `C_32`, two random graphs) for the spectra, the
tree count, the characteristic polynomials and the distance invariants; overflow rows (`K_32` tree
count `2^150`; three Laplacian characteristic polynomials whose Faddeev-LeVerrier intermediates pass
`i128`); the edge limit of the Tutte polynomial (`K_8`, `Q_4`); the `n` limits of every enumeration
(the last valid `n` and the first invalid one); repeated eigenvalues (Petersen, `K_n`, hypercubes).

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. If a row cannot meet a
fixture row with a correct method, the author does not change the fixture and writes in the commit
message: the function, the fixture rows (case, graph, ints), the value found and the method used. The
owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on | Status |
|---|---|---|---|
| seed | Shared API, `spectrum` (4 functions), `trees`, oracle, fixtures, stubs, specs, lint standard v1, gate | - | done |
| CHARACTERISTIC-POLYNOMIALS | `charpoly`: 2 functions | - | done |
| CHROMATIC-POLYNOMIAL | `chromatic`: 2 functions | - | done |
| TUTTE-POLYNOMIAL | `tutte`: 1 function | - | done |
| MATCHING-POLYNOMIAL | `matching`: 2 functions | - | done |
| INDEPENDENCE-AND-CLIQUE-POLYNOMIALS | `independence`: 4 functions | - | done |
| GRAPH-FAMILY-COUNTS | `families`: 5 functions | - | done |
| DISTANCE-INVARIANTS | `metric`: 6 functions | - | done |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above | done |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row | done |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for the graph constructors and all 27 functions, error details, generated header, C test, fixture replay through C, input checks, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN | open |
| WASM-1 to -4 | WebAssembly module `wasm/` with a plain C ABI over the C library, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal words, docs/wasm.md | C-LIBRARY-1 to -7 | done |
| PYTHON-1 to -4 | Python package `python/ricemath_graph_invariants` (ctypes over the C library), stubs, fixture replay, thread test, docs/python.md | WASM-1 to -4 | done |

Each function row edits only its own module file and spec file and creates its own test file, so the
seven rows run in parallel with disjoint file sets. They call only the public API, the seed functions
and the crate-internal helpers of the seed.

## Not measured or not done in the seed

- All function rows are implemented; fixture replay and property tests run in the gate.
  `tests/replay_guard.rs` also checks that the replay helpers reject wrong results.
- No comparison with NetworkX (not installed, not called, not read).
- The float mirror uses numpy scalars, which round `+ - * /` and `sqrt` as IEEE 754 asks, as `libm` and
  Rust do; the factor 8 in `k` covers any difference.
- The no_std build for `thumbv7em-none-eabihf` is a gate step; `cargo test --no-default-features` runs
  the no_std mode on the host. A spectrum call needs about 8 KB of stack in `f64`.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured. The exponential functions (chromatic, Tutte, matching, independence) are for
  small graphs; their stub docs state the cost.
