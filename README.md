# ricemath-graph-invariants

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 00:49:29 UTC
Development branch: `dev-002`
Commits main..dev-002: 15
Commits to the 500 close: 485

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 103 | 0 | 0 | 0 |

Last 10 merged tasks:
- None recorded.

In work now:
- None.

Last cycle close: dev-001 → dev-002 at 2026-12-05 01:26:20 UTC
<!-- factory-progress:end -->

Compute exact graph polynomials, counts and distances, and adjacency and Laplacian eigenvalues in Rust for engineers and scientists, using Kirchhoff's matrix-tree theorem, Faddeev-LeVerrier recursion, deletion-contraction and the cyclic Jacobi method.

## What you can compute

- [Compute adjacency and Laplacian spectra](docs/guide/compute-graph-spectra.md): adjacency, Laplacian, signless Laplacian and normalized Laplacian eigenvalues.
- [Count spanning trees](docs/guide/count-spanning-trees.md): exact counts by Kirchhoff's matrix-tree theorem.
- [Compute characteristic polynomials](docs/guide/compute-characteristic-polynomials.md): adjacency and Laplacian determinants by Faddeev-LeVerrier recursion.
- [Compute chromatic and Tutte polynomials](docs/guide/compute-chromatic-and-tutte-polynomials.md): proper colourings, chromatic number and the Tutte polynomial by deletion-contraction.
- [Count matchings, independent sets and cliques](docs/guide/count-matchings-independent-sets-and-cliques.md): polynomials, perfect matchings and largest set sizes.
- [Count labeled and unlabeled graphs and trees](docs/guide/count-graph-and-tree-families.md): graph enumeration, Polya counting and Otter's tree formula.
- [Compute graph distances and cycles](docs/guide/compute-graph-distances-and-cycles.md): components, diameter, radius, Wiener index, girth and triangles.

See the [guide index](docs/guide/index.md) for a "Which function do I need?" map.
The function index below covers the implemented API.

## Install and count spanning trees

Version 0.1.0 is ready for the owner's publish, but is not published. The manifest keeps `publish = false`.
For a local checkout, add this dependency, replacing the path with its location:

```toml
[dependencies]
ricemath-graph-invariants = { path = "../ricemath-graph-invariants-rust" }
```

Build a graph from vertex pairs and compute its spanning tree count and diameter:

```rust
use ricemath_graph_invariants::{Graph, diameter, spanning_tree_count};
// Construct an unweighted path from vertex pairs.
let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3]])?;
let trees = spanning_tree_count(&graph)?;
assert_eq!(trees, 1);
let longest_distance = diameter(&graph)?;
assert_eq!(longest_distance, 3); // Distances count edges.
assert_eq!(graph.order(), 4);
assert_eq!(graph.size(), 3);
Ok(())
```

The example body runs in a test returning `Result<(), ricemath_graph_invariants::Error>` in
[tests/doc_examples.rs](tests/doc_examples.rs). See [the release checklist](docs/release-checklist-0.1.md) for publish steps.

## Find a function

All functions below are re-exported by [the crate root](src/lib.rs).
`g` is a simple, undirected, unweighted `Graph` with at most `MAX_VERTICES = 32` vertices.
Vertex identifiers are zero-based; `n` is a vertex count and `m` an edge count.
Eigenvalues and polynomial variables and coefficients are dimensionless; counts have no physical units.
Distances count edges. `IntPoly` stores exact `i128` coefficients in ascending powers;
`TuttePoly` stores exact `u64` coefficients of `x^i y^j`.
`Result` returns the listed value or an `Error`.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `adjacency_spectrum` | `Result<usize>` eigenvalue count; writes dimensionless eigenvalues | `g`; `out: &mut [f32 or f64]`, at least n entries | Eigenvalues of A in ascending order; cyclic Jacobi. |
| `laplacian_spectrum` | `Result<usize>` eigenvalue count; writes dimensionless eigenvalues | `g`; `out`, at least n float entries | Eigenvalues of L = D − A, ascending. |
| `signless_laplacian_spectrum` | `Result<usize>` eigenvalue count; writes dimensionless eigenvalues | `g`; `out`, at least n float entries | Eigenvalues of Q = D + A, ascending. |
| `normalized_laplacian_spectrum` | `Result<usize>` eigenvalue count; writes dimensionless eigenvalues | `g`; `out`, at least n float entries | I − D^(−1/2) A D^(−1/2); isolated vertices have zero diagonal. |
| `spanning_tree_count` | `Result<u128>` spanning trees | `g` | Kirchhoff determinant; empty or disconnected gives zero. |
| `characteristic_polynomial` | `Result<IntPoly>` dimensionless coefficients | `g` | det(xI − A), Faddeev-LeVerrier recursion. |
| `laplacian_characteristic_polynomial` | `Result<IntPoly>` dimensionless coefficients | `g` | det(xI − L); intermediate overflow can prevent a result. |
| `chromatic_polynomial` | `IntPoly` dimensionless coefficients | `g`; polynomial argument counts colours | Evaluation counts proper colourings; exponential cost in m. |
| `chromatic_number` | `usize` colours | `g` | Minimum colours for a proper colouring; exponential cost. |
| `tutte_polynomial` | `Result<TuttePoly>` dimensionless coefficients | `g`, m ≤ `MAX_TUTTE_EDGES = 24` | Bivariate Tutte polynomial; exponential cost. |
| `matching_polynomial` | `IntPoly` dimensionless signed coefficients | `g` | Sum of (−1)^k m_k x^(n−2k), m_k counts k-edge matchings; exponential cost. |
| `perfect_matching_count` | `u128` perfect matchings | `g` | Matchings covering every vertex; exponential cost. |
| `independence_polynomial` | `IntPoly` independent-set counts by size | `g`; exponent counts vertices | Includes the empty set; exponential vertex recursion. |
| `clique_polynomial` | `IntPoly` clique counts by size | `g`; exponent counts vertices | Independence polynomial of the complement; exponential cost. |
| `independence_number` | `usize` vertices | `g` | Largest independent-set size; exponential cost. |
| `clique_number` | `usize` vertices | `g` | Largest clique size; exponential cost. |
| `labeled_graph_count` | `Result<u128>` labeled simple graphs | `n` vertices, 0..=16 | 2^(n(n−1)/2); n = 0 gives one. |
| `connected_labeled_graph_count` | `Result<u128>` connected labeled graphs | `n` vertices, 0..=16 | Connected-component recurrence; n = 0 gives one by convention. |
| `labeled_tree_count` | `Result<u128>` labeled trees | `n` vertices, 0..=28 | n^(n−2); n = 0 or 1 gives one. |
| `unlabeled_graph_count` | `Result<u128>` unlabeled simple graphs | `n` vertices, 0..=16 | Polya counting over permutation cycle types; n = 0 gives one. |
| `unlabeled_tree_count` | `Result<u128>` unlabeled trees | `n` vertices, 0..=84 | Otter's formula from rooted trees; n = 0 gives one. |
| `component_count` | `usize` connected components | `g` | Bitset breadth-first search; empty graph gives zero. |
| `diameter` | `Result<usize>` edges | `g`, nonempty and connected | Largest vertex eccentricity. |
| `radius` | `Result<usize>` edges | `g`, nonempty and connected | Smallest vertex eccentricity. |
| `wiener_index` | `Result<u64>` summed edge distances | `g`, nonempty and connected | Sum of shortest-path distances over unordered vertex pairs. |
| `girth` | `Result<usize>` edges | `g` containing a cycle | Length of a shortest cycle. |
| `triangle_count` | `u64` triangles | `g` | Each triangle counted once. |

## Handle errors and choose a float type

`Error` is a non-exhaustive enum with `InvalidInput { name, reason }` and `NoValue { reason }`.
It implements `Display` and `core::error::Error`. Inputs are checked in argument order.

- `InvalidInput`: graph constructors reject more than 32 vertices, out-of-range endpoints, loops and repeated edges. Builders also check their family-specific sizes; see [Graph](src/graph.rs). Spectra reject short `out` slices; Tutte rejects more than 24 edges; family counts reject `n` above their table limits.
- `NoValue`: diameter, radius and Wiener index require a nonempty connected graph; girth requires a cycle. Checked integer overflow, including intermediate overflow, also gives `NoValue`. Spectra give `NoValue` if Jacobi iteration does not converge within 64 sweeps.

Functions returning a bare integer or `IntPoly` have no error return for a valid `Graph`.
Empty and disconnected graphs have zero spanning trees; the empty characteristic polynomial is one.
Graph limits describe supported inputs, not practical running times: chromatic, Tutte, matching,
independence and clique computations have exponential cost. Speed has not been measured.

The four spectrum functions accept either `f32` or `f64` through the sealed `Float` trait.
Choose the output array's element type to select the precision. They write the first `g.order()`
entries in ascending order and return that count. Square roots use `libm`.
All remaining functions use exact integers.

For `no_std`, set `default-features = false` on the dependency. The default feature is `std`.
The library allocates nothing; graphs, polynomials and matrix workspaces use fixed storage.

## Accuracy and validation

[The validation report](docs/validation-report.json) records 903 exact rows: 856 equal route O results and 47 expected errors; 383 rows also have route X values.
Across both precisions, spectra have 424 rows, including 16 expected errors and 400 route X comparisons; each function has 53 rows per precision.
Route O uses exact Python arithmetic or mpmath at 60 digits; route S uses independent recurrences, brute force or higher precision; route X uses sympy, numpy, scipy or a brute force census where available.
Route P checks identities and closed forms in Rust; [the specs](spec/) describe each route. The report counts fixture checks, not route S or P tests.
Spectrum rows use max absolute eigenvalue error ≤ k × epsilon × max(1, max absolute oracle eigenvalue); the report's largest measured normalized error is 5.971 and largest k is 64.
These are fixture measurements, not error guarantees for every graph; [PLAN.md](PLAN.md) records limits and validation design.

## C library

The C library `capi/` gives every function to C, with spectra in f64 and f32 bit for bit.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It also builds without `std` and is not published; see [docs/c-api.md](docs/c-api.md).

A pure Go port of every function is in `go/` (package `graphinvariants`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
A pure-Perl port in `perl/` needs no compiler or non-core runtime dependency; see [docs/perl.md](docs/perl.md).
- [Excel add-in](docs/excel.md)

- MATLAB/Octave functions in `matlab/` wrap the C library with double and single spectra; see [docs/matlab.md](docs/matlab.md).
- [Excel XLL](docs/excel-xll.md)

## JavaScript and WebAssembly

The WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` provide all graph
constructors and invariants, with exact integers as BigInt and spectra in f64 and f32.
The wrapper is private and not published; see [docs/wasm.md](docs/wasm.md) for build
instructions and a Node example.

## Python

The PyPI package `pyrmathgraphinvariants` (`pip install pyrmathgraphinvariants`) is in `python/`.
It binds every function of the C library with ctypes (standard library only), with
exact integers as `int` and spectra in f64 and f32, replayed against the fixtures. Its
platform wheels hold the C library; see
[docs/python.md](docs/python.md) for setup and a checked example.

## Citations and licence

The specs record the following citations with `read: none` and `locator: missing`;
no source text was read for the formulas:

- N. Biggs, *Algebraic Graph Theory*: spectra, characteristic polynomials and spanning trees.
- C. D. Godsil, *Algebraic Combinatorics*: characteristic and matching polynomials, spanning trees.
- J. A. Bondy and U. S. R. Murty, *Graph Theory*: colouring, independent sets, cliques and distances.
- F. Harary and E. M. Palmer, *Graphical Enumeration*: graph and tree counts.
- G. H. Golub and C. F. Van Loan, *Matrix Computations*: the symmetric eigenvalue method.
- W. T. Tutte, *A contribution to the theory of chromatic polynomials* (1954).
- R. Otter, *The number of trees* (1948).

The specs also cite mpmath, numpy, scipy and sympy as BSD-3-Clause value sources,
with `read: none` and the locator “routes O, S and X of tools/oracle/gen_fixtures.py; documentation only”.
They were called for oracle values; their source was not read. NetworkX was not called or read.
See [PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE) for the recorded provenance.

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
Development cycle dev-002 starts from main commit bd59e6b766d1bc92ffc8d101a4950c6d52e4c4e8.
Development cycle dev-003 starts from main commit 03380d573f0a5fc432ea8934a76f51269cba4f18.
