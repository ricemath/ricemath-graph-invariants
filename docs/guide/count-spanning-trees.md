# Count the spanning trees of a graph

To count the spanning trees of a graph (its tree number or complexity), call `spanning_tree_count`.
It applies Kirchhoff's matrix-tree theorem and returns an exact `u128` count.

## Complete example

```rust
use ricemath_graph_invariants::{Graph, spanning_tree_count};
use std::io::Write;
// Input: the complete graph on 4 vertices, as an edge list.
let graph = Graph::from_edges(4, &[[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]])?;
let trees = spanning_tree_count(&graph)?;
writeln!(std::io::stdout(), "spanning trees: {trees}")?; // 16
assert_eq!(trees, 16);
// A disconnected graph has no spanning tree.
assert_eq!(spanning_tree_count(&Graph::empty(2)?)?, 0);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `n` (constructor) | vertices | 0 to 32 | `InvalidInput` |
| `edges` (constructor) | pairs of zero-based vertex labels | labels below `n`, no loops, no repeats | `InvalidInput` named `edges` |

## Errors

- `Error::InvalidInput`: the graph constructor rejected the vertex count or an edge. Fix the input.
- `Error::NoValue`: the count is above `u128::MAX`. The complete graph on 32 vertices, with 32^30 = 2^150 trees, is an example.

## Accuracy

The count is an exact integer, computed modulo three primes and joined by the Chinese remainder theorem.
The [validation report](../validation-report.json) has 51 rows for `spanning_tree_count`: 50 equal route O results, 1 expected error, 50 route X comparisons.

## Pitfalls

- A disconnected graph and the graph with no vertex give 0, not an error. One vertex gives 1.
- Edges are undirected and unweighted. Resistances or weights cannot be entered.
- `[0, 1]` and `[1, 0]` are the same edge, so listing both is an error.
- Converting a large count to `f32` or `f64` can lose digits.

## Related

- [Compute graph spectra](compute-graph-spectra.md): Laplacian eigenvalues.
- [Compute characteristic polynomials](compute-characteristic-polynomials.md): `laplacian_characteristic_polynomial`.
- [Compute chromatic and Tutte polynomials](compute-chromatic-and-tutte-polynomials.md): `T(1, 1)` of a connected graph is its tree count.
