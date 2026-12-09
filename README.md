# ricemath-graph-invariants

This Rust crate calculates exact graph invariants for engineers and scientists.
It gives graph polynomials, counts, distances, and adjacency and Laplacian eigenvalues.
It uses Kirchhoff's matrix-tree theorem, Faddeev-LeVerrier recursion, deletion-contraction and the cyclic Jacobi method.

- `no_std` support: set `default-features = false`.
- No allocation: graphs, polynomials and matrix workspaces use fixed storage.
- No unsafe code in the Rust crate.
- Spectra in `f32` or `f64`; all other functions use exact integers.
- Same bits on every platform: square roots use `libm`.

## Install

```sh
cargo add ricemath-graph-invariants
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-graph-invariants = "0.1"
```

For `no_std`, set `default-features = false` on the dependency. The default feature is `std`.

## Example

This example makes a graph from vertex pairs. It then calculates the spanning tree count and the diameter.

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

A test runs this body and returns `Result<(), ricemath_graph_invariants::Error>`.
See [tests/doc_examples.rs](tests/doc_examples.rs).

## What you can calculate

- [Compute adjacency and Laplacian spectra](docs/guide/compute-graph-spectra.md): adjacency, Laplacian, signless Laplacian and normalized Laplacian eigenvalues.
- [Count spanning trees](docs/guide/count-spanning-trees.md): exact counts by Kirchhoff's matrix-tree theorem.
- [Compute characteristic polynomials](docs/guide/compute-characteristic-polynomials.md): adjacency and Laplacian determinants by Faddeev-LeVerrier recursion.
- [Compute chromatic and Tutte polynomials](docs/guide/compute-chromatic-and-tutte-polynomials.md): proper colourings, chromatic number and the Tutte polynomial by deletion-contraction.
- [Count matchings, independent sets and cliques](docs/guide/count-matchings-independent-sets-and-cliques.md): polynomials, perfect matchings and largest set sizes.
- [Count labeled and unlabeled graphs and trees](docs/guide/count-graph-and-tree-families.md): graph enumeration, Polya counting and Otter's tree formula.
- [Compute graph distances and cycles](docs/guide/compute-graph-distances-and-cycles.md): components, diameter, radius, Wiener index, girth and triangles.

The [guide index](docs/guide/index.md) has a "Which function do I need?" map.

## Find a function

[The crate root](src/lib.rs) re-exports all functions below.
`g` is a simple, undirected, unweighted `Graph` with at most `MAX_VERTICES = 32` vertices.
Vertex identifiers start at zero. `n` is a vertex count and `m` is an edge count.
Eigenvalues, polynomial variables and coefficients are dimensionless. Counts have no physical units.
Distances count edges. `IntPoly` keeps exact `i128` coefficients in ascending powers.
`TuttePoly` keeps exact `u64` coefficients of `x^i y^j`.
`Result` gives the listed value or an `Error`.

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

## Errors and number types

`Error` is a non-exhaustive enum with `InvalidInput { name, reason }` and `NoValue { reason }`.
It implements `Display` and `core::error::Error`. The functions check inputs in argument order.

- `InvalidInput`: graph constructors reject more than 32 vertices, out-of-range endpoints, loops and repeated edges. Builders also check their family sizes; see [Graph](src/graph.rs). Spectra reject short `out` slices. Tutte rejects more than 24 edges. Family counts reject `n` above their table limits.
- `NoValue`: diameter, radius and Wiener index need a nonempty connected graph. Girth needs a cycle. Checked integer overflow, also intermediate overflow, gives `NoValue`. Spectra give `NoValue` if Jacobi iteration does not converge in 64 sweeps.

Functions that return a bare integer or `IntPoly` have no error return for a valid `Graph`.
Empty and disconnected graphs have zero spanning trees. The empty characteristic polynomial is one.
Graph limits give the supported inputs, not practical run times.
Chromatic, Tutte, matching, independence and clique calculations have exponential cost.
Speed is not measured.

The four spectrum functions accept `f32` or `f64` through the sealed `Float` trait.
The element type of the output array selects the precision.
They write the first `g.order()` entries in ascending order and return that count.
Square roots use `libm`. All other functions use exact integers.
The library allocates nothing.

## Accuracy and validation

[The validation report](docs/validation-report.json) has 903 exact rows: 856 equal route O results and 47 expected errors. 383 rows also have route X values.
Spectra have 424 rows for the two precisions: 16 expected errors and 400 route X comparisons. Each function has 53 rows per precision.
Route O uses exact Python arithmetic or mpmath at 60 digits.
Route S uses independent recurrences, brute force or higher precision.
Route X uses sympy, numpy, scipy or a brute force census where available.
Route P checks identities and closed forms in Rust. [The specs](spec/) describe each route.
The report counts fixture checks, not route S or P tests.
Spectrum rows use max absolute eigenvalue error ≤ k × epsilon × max(1, max absolute oracle eigenvalue).
The largest measured normalized error in the report is 5.971, and the largest k is 64.
These are fixture measurements, not error guarantees for every graph.
[PLAN.md](PLAN.md) gives the limits and the validation design.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python. Status: complete, not yet published.
The package name is `pyrmathgraphinvariants`, with exact integers as `int` and spectra in f64 and f32. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the Rust crate for C, in `capi/`. Status: complete, not yet published.
It uses `unsafe` only at the C boundary and has spectra in f64 and f32, bit for bit. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly and JavaScript. Status: complete, not yet published.
Exact integers are BigInt, and spectra are in f64 and f32. See [docs/wasm.md](docs/wasm.md).

For JavaScript, install the npm package: `npm install @ricemath/graph-invariants`. See [docs/wasm.md](docs/wasm.md).

The PyPI package `pyrmathgraphinvariants` (`pip install pyrmathgraphinvariants`) is in `python/`.
It binds every function of the C library with ctypes (standard library only), with
exact integers as `int` and spectra in f64 and f32, replayed against the fixtures. Its
platform wheels hold the C library; see
[docs/python.md](docs/python.md) for setup and a checked example.

### Go

The repository of this crate also contains a complete port for Go (package `graphinvariants`, standard library only). Status: complete, not yet published.
It supports `float32` and `float64`. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a complete port for Perl. Status: complete, not yet published.
It is pure Perl and needs no compiler or non-core runtime dependency. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel (Office add-in), through the WebAssembly wrapper. Status: complete, not yet published.
See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL add-in), for 64-bit Excel for Windows. Status: complete, not yet published.
See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave, with double and single spectra. Status: complete, not yet published.
See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The specs record these citations with `read: none` and `locator: missing`.
No source text was read for the formulas.

- N. Biggs, *Algebraic Graph Theory*: spectra, characteristic polynomials and spanning trees.
- C. D. Godsil, *Algebraic Combinatorics*: characteristic and matching polynomials, spanning trees.
- J. A. Bondy and U. S. R. Murty, *Graph Theory*: colouring, independent sets, cliques and distances.
- F. Harary and E. M. Palmer, *Graphical Enumeration*: graph and tree counts.
- G. H. Golub and C. F. Van Loan, *Matrix Computations*: the symmetric eigenvalue method.
- W. T. Tutte, *A contribution to the theory of chromatic polynomials* (1954).
- R. Otter, *The number of trees* (1948).

The specs also cite mpmath, numpy, scipy and sympy as BSD-3-Clause value sources.
They have `read: none` and the locator “routes O, S and X of tools/oracle/gen_fixtures.py; documentation only”.
These libraries gave oracle values; their source was not read. NetworkX was not called or read.
[PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE) give the recorded provenance.

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
