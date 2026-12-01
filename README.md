# ricemath-graph-invariants

Graph invariants of small graphs in Rust: the chromatic, Tutte, matching, independence, clique and
characteristic polynomials, the spanning tree count, the chromatic, independence and clique numbers,
distance invariants (components, diameter, radius, Wiener index, girth, triangles) and counts of graph
families (labeled and unlabeled graphs and trees) as exact integers; the adjacency, Laplacian, signless
Laplacian and normalized Laplacian spectra in `f32` and `f64`. A graph has at most 32 vertices and is
stored as adjacency bitsets. `no_std`, no allocation, no unsafe code; overflow is an error, never a
wrong value.

## Status: 0.1.0 ready for the owner's publish

All 27 functions are implemented and validated. Nothing is published; the crate keeps
`publish = false`. See [the release checklist](docs/release-checklist-0.1.md) for owner steps.

Every exact value is checked for equality against an exact Python oracle and a second independent
method (brute force, other recurrences), and against sympy, scipy or a brute force census where they
have the function. Every spectrum is checked against mpmath at 60 digits with a bound per row that a
float mirror of the method measured.

```rust
use ricemath_graph_invariants::{Graph, laplacian_spectrum, spanning_tree_count};

let g = Graph::petersen();
assert_eq!(spanning_tree_count(&g), Ok(2000));
let mut ev = [0.0_f64; 10];
laplacian_spectrum(&g, &mut ev).unwrap(); // 0, 2 (5 times), 5 (4 times)
assert!(ev[0].abs() < 1e-13 && (ev[9] - 5.0).abs() < 1e-13);
```

## Functions

The counts and measurements below come from [the validation report](docs/validation-report.json);
ranges come from `spec/*.yaml`. All graph inputs are simple, undirected and have at most 32 vertices.
Exact counts exclude expected-error rows. Spectrum errors are the largest measured
`max_i abs(y_i - oracle_i) / (eps * scale)`, where `scale = max(1, max_i abs(oracle_i))`.
Each spectrum fixture passes its own bound `error ≤ k`; the table shows the largest `k` for that
function and precision, not a replacement for the individual row bounds. These are fixture
measurements, not a guarantee of the same error on every supported graph.

| Function | What it gives | Stated range | Measured agreement |
|---|---|---|---|
| `adjacency_spectrum` | Eigenvalues of A | n ≤ 32; out.len() ≥ n; InvalidInput out if shorter; NoValue after 64 unconverged sweeps | f64: 4.944, max k = 64.000; f32: 4.775, max k = 64.000 |
| `laplacian_spectrum` | Eigenvalues of L = D − A | n ≤ 32; out.len() ≥ n; InvalidInput out if shorter; NoValue after 64 unconverged sweeps | f64: 4.878, max k = 64.000; f32: 5.971, max k = 64.000 |
| `signless_laplacian_spectrum` | Eigenvalues of Q = D + A | n ≤ 32; out.len() ≥ n; InvalidInput out if shorter; NoValue after 64 unconverged sweeps | f64: 4.800, max k = 64.000; f32: 3.891, max k = 32.000 |
| `normalized_laplacian_spectrum` | Eigenvalues of the normalized Laplacian | n ≤ 32; out.len() ≥ n; InvalidInput out if shorter; NoValue after 64 unconverged sweeps | f64: 5.201, max k = 64.000; f32: 5.626, max k = 64.000 |
| `spanning_tree_count` | Number of spanning trees | n ≤ 32; empty or disconnected gives 0; NoValue above u128::MAX | exact rows equal: 50 |
| `characteristic_polynomial` | det(xI − A), exact i128 coefficients | n ≤ 32; empty gives 1; NoValue on intermediate i128 overflow | exact rows equal: 51 |
| `laplacian_characteristic_polynomial` | det(xI − L), exact i128 coefficients | n ≤ 32; empty gives 1; NoValue on intermediate i128 overflow (3 fixture rows) | exact rows equal: 48 |
| `chromatic_polynomial` | Proper-colouring polynomial | n ≤ 32; exponential in edges; fixtures n ≤ 10, m ≤ 20 | exact rows equal: 32 |
| `chromatic_number` | Minimum number of colours | n ≤ 32; exponential in edges; fixtures n ≤ 10, m ≤ 20 | exact rows equal: 32 |
| `tutte_polynomial` | Bivariate Tutte polynomial | n ≤ 32, m ≤ 24; InvalidInput g above 24 edges; exponential cost | exact rows equal: 33 |
| `matching_polynomial` | Signed matching polynomial | n ≤ 32; exponential cost; fixtures n ≤ 12 | exact rows equal: 35 |
| `perfect_matching_count` | Number of perfect matchings | n ≤ 32; exponential cost; fixtures n ≤ 12 | exact rows equal: 35 |
| `independence_polynomial` | Independent sets counted by size | n ≤ 32; exponential cost; fixtures n ≤ 16 | exact rows equal: 41 |
| `clique_polynomial` | Cliques counted by size | n ≤ 32; exponential cost; fixtures n ≤ 16 | exact rows equal: 41 |
| `independence_number` | Largest independent-set size | n ≤ 32; exponential cost; fixtures n ≤ 16 | exact rows equal: 41 |
| `clique_number` | Largest clique size | n ≤ 32; exponential cost; fixtures n ≤ 16 | exact rows equal: 41 |
| `labeled_graph_count` | Number of labeled simple graphs | 0 ≤ n ≤ 16; n = 0 gives 1; InvalidInput n otherwise | exact rows equal: 17 |
| `connected_labeled_graph_count` | Number of connected labeled graphs | 0 ≤ n ≤ 16; n = 0 gives 1; InvalidInput n otherwise | exact rows equal: 17 |
| `labeled_tree_count` | Number of labeled trees | 0 ≤ n ≤ 28; n = 0 gives 1; InvalidInput n otherwise | exact rows equal: 29 |
| `unlabeled_graph_count` | Number of unlabeled simple graphs | 0 ≤ n ≤ 16; n = 0 gives 1; InvalidInput n otherwise | exact rows equal: 17 |
| `unlabeled_tree_count` | Number of unlabeled trees | 0 ≤ n ≤ 84; n = 0 gives 1; InvalidInput n otherwise | exact rows equal: 21 |
| `component_count` | Number of connected components | n ≤ 32 | exact rows equal: 51 |
| `diameter` | Largest eccentricity | n ≤ 32; NoValue for empty or disconnected graphs | exact rows equal: 45 |
| `radius` | Smallest eccentricity | n ≤ 32; NoValue for empty or disconnected graphs | exact rows equal: 45 |
| `wiener_index` | Sum of distances over unordered vertex pairs | n ≤ 32; NoValue for empty or disconnected graphs | exact rows equal: 45 |
| `girth` | Length of a shortest cycle | n ≤ 32; NoValue for a forest | exact rows equal: 38 |
| `triangle_count` | Number of triangles | n ≤ 32 | exact rows equal: 51 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
