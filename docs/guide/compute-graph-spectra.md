# Compute adjacency and Laplacian eigenvalues of a graph

To compute a graph spectrum (adjacency, Laplacian, signless Laplacian or normalized Laplacian eigenvalues), call one of four functions with a `Graph` and an output slice.
Each uses the cyclic Jacobi method and writes dimensionless eigenvalues in ascending order.

## Complete example

```rust
use ricemath_graph_invariants::{
    Graph, adjacency_spectrum, laplacian_spectrum, normalized_laplacian_spectrum,
    signless_laplacian_spectrum,
};
use std::io::Write;
// Input: the path on 3 vertices, labeled 0 to 2.
let graph = Graph::from_edges(3, &[[0, 1], [1, 2]])?;
let mut values = [0.0_f64; 3];
let count = adjacency_spectrum(&graph, &mut values)?;
writeln!(std::io::stdout(), "adjacency: {values:?}")?; // -sqrt(2), 0, sqrt(2)
assert_eq!(count, 3);
assert!((values.iter().map(|v| v * v).sum::<f64>() - 4.0).abs() < 1e-12);
laplacian_spectrum(&graph, &mut values)?;
writeln!(std::io::stdout(), "Laplacian: {values:?}")?; // 0, 1, 3
assert!((values.iter().sum::<f64>() - 4.0).abs() < 1e-12);
signless_laplacian_spectrum(&graph, &mut values)?;
writeln!(std::io::stdout(), "signless Laplacian: {values:?}")?; // 0, 1, 3
assert!((values.iter().sum::<f64>() - 4.0).abs() < 1e-12);
normalized_laplacian_spectrum(&graph, &mut values)?;
writeln!(std::io::stdout(), "normalized Laplacian: {values:?}")?; // 0, 1, 2
assert!((values.iter().sum::<f64>() - 3.0).abs() < 1e-12);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `g` | vertices and edges | simple undirected graph, 0 to 32 vertices | the `Graph` constructor returns `InvalidInput` |
| `out` | dimensionless `f32` or `f64` | length at least `g.order()` | `InvalidInput` named `out` |

The function returns the vertex count and writes only the first `g.order()` entries.

## Errors

- `Error::InvalidInput`: pass a slice with one entry per vertex, or more.
- `Error::NoValue`: the Jacobi method did not converge within 64 sweeps. Do not use the slice.

## Accuracy

The [validation report](../validation-report.json) has 53 rows per function and precision: 2 expected errors and 50 route X comparisons.
Error is max absolute eigenvalue error in units of epsilon × max(1, max absolute oracle eigenvalue).

| Function | Largest error `f32` / `f64` | Largest bound k `f32` / `f64` |
|---|---|---|
| `adjacency_spectrum` | 4.775 / 4.944 | 64 / 64 |
| `laplacian_spectrum` | 5.971 / 4.878 | 64 / 64 |
| `signless_laplacian_spectrum` | 3.891 / 4.800 | 32 / 64 |
| `normalized_laplacian_spectrum` | 5.626 / 5.201 | 64 / 64 |

These are fixture measurements, not a guarantee for every graph.

## Pitfalls

- L = D − A, Q = D + A and I − D^(−1/2) A D^(−1/2) are different matrices. Check which one your source means.
- An isolated vertex has a zero diagonal entry in the normalized Laplacian.
- Epsilon of `f32` is much larger than that of `f64`. Compare eigenvalues with a tolerance, not `==`.
- Entries of `out` past `g.order()` are not eigenvalues.

## Related

- [Count spanning trees](count-spanning-trees.md): exact integer count from the Laplacian.
- [Compute characteristic polynomials](compute-characteristic-polynomials.md): exact coefficients instead of eigenvalues.
