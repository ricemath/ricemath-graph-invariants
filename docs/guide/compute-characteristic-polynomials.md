# Compute the characteristic polynomial of a graph

To compute the adjacency characteristic polynomial det(xI − A) or the Laplacian one det(xI − L), call `characteristic_polynomial` or `laplacian_characteristic_polynomial`.
Both use Faddeev-LeVerrier recursion and return exact `i128` coefficients, constant term first.

## Complete example

```rust
use ricemath_graph_invariants::{
    Graph, characteristic_polynomial, laplacian_characteristic_polynomial,
};
use std::io::Write;
// Input: a triangle.
let graph = Graph::from_edges(3, &[[0, 1], [1, 2], [2, 0]])?;
let adjacency = characteristic_polynomial(&graph)?;
writeln!(std::io::stdout(), "A: {:?}", adjacency.coefficients())?;
assert_eq!(adjacency.coefficients(), &[-2, -3, 0, 1]); // x^3 - 3x - 2
let laplacian = laplacian_characteristic_polynomial(&graph)?;
writeln!(std::io::stdout(), "L: {:?}", laplacian.coefficients())?;
assert_eq!(laplacian.coefficients(), &[0, 9, -6, 1]); // x^3 - 6x^2 + 9x
assert_eq!(adjacency.evaluate(2)?, 0); // 2 is an adjacency eigenvalue
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `g` | vertices and edges | simple undirected graph, 0 to 32 vertices | the `Graph` constructor returns `InvalidInput` |
| `x` (`evaluate`) | dimensionless integer | any `i128` whose Horner steps fit `i128` | `NoValue` |

## Errors

- `Error::NoValue` from either polynomial: a sum, product or division of the recursion does not fit `i128`.
- Three 32-vertex Laplacian cases in the fixtures give `NoValue`: K_32, K_16,16 and a dense random graph.
- `Error::NoValue` from `evaluate`: a Horner step does not fit `i128`.

## Accuracy

Coefficients are exact integers. From the [validation report](../validation-report.json):

| Function | Rows | Equal route O | Expected errors | Route X |
|---|---|---|---|---|
| `characteristic_polynomial` | 51 | 51 | 0 | 41 |
| `laplacian_characteristic_polynomial` | 51 | 48 | 3 | 41 |

## Pitfalls

- `coefficients()` runs from x^0 upward. Many texts print the highest power first.
- The sign convention is det(xI − M), so the polynomial is monic. det(M − xI) differs in sign for odd order.
- The graph with no vertex gives the constant 1.
- An intermediate overflow gives `NoValue` even if the final coefficients would fit.

## Related

- [Compute graph spectra](compute-graph-spectra.md): the roots as floating-point eigenvalues.
- [Count spanning trees](count-spanning-trees.md): the exact tree count without a polynomial.
- [Count matchings, independent sets and cliques](count-matchings-independent-sets-and-cliques.md): the matching polynomial.
