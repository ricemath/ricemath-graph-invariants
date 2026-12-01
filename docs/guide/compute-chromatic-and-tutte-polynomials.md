# Compute the chromatic polynomial, chromatic number and Tutte polynomial

To count proper vertex colourings (colorings) of a graph, call `chromatic_polynomial`; for the fewest colours, call `chromatic_number`.
For the Tutte polynomial T(x, y), call `tutte_polynomial`. Both polynomials use deletion-contraction and have exact integer coefficients.

## Complete example

```rust
use ricemath_graph_invariants::{
    Graph, chromatic_number, chromatic_polynomial, tutte_polynomial,
};
use std::io::Write;
// Input: a cycle on 4 vertices.
let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
let chromatic = chromatic_polynomial(&graph);
writeln!(std::io::stdout(), "P(k): {:?}", chromatic.coefficients())?;
assert_eq!(chromatic.coefficients(), &[0, -3, 6, -4, 1]);
let colourings = chromatic.evaluate(3)?; // 3 colours
let minimum = chromatic_number(&graph);
writeln!(
    std::io::stdout(),
    "colourings: {colourings}, minimum: {minimum}"
)?;
assert_eq!((colourings, minimum), (18, 2));
let tutte = tutte_polynomial(&graph)?; // x^3 + x^2 + x + y
let trees = tutte.evaluate(1, 1)?;
writeln!(std::io::stdout(), "T(1, 1): {trees}")?;
assert_eq!(trees, 4);
assert_eq!((tutte.coefficient(3, 0), tutte.coefficient(0, 1)), (1, 1));
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `g` (chromatic) | vertices and edges | 0 to 32 vertices | the `Graph` constructor returns `InvalidInput` |
| `g` (Tutte) | edges | at most `MAX_TUTTE_EDGES` = 24 | `InvalidInput` named `g` |
| `k` (`evaluate`) | colours | non-negative integer for a colouring count | `NoValue` if a step does not fit `i128` |

## Errors

- `chromatic_polynomial` and `chromatic_number` return plain values, with no error for a valid `Graph`.
- `tutte_polynomial` returns `InvalidInput` above 24 edges, and `NoValue` if a coefficient does not fit `u64`.
- `evaluate` returns `NoValue` on overflow.

## Accuracy

Results are exact integers. The [validation report](../validation-report.json) records:

- `chromatic_polynomial` and `chromatic_number`: 32 rows each, all equal route O.
- `tutte_polynomial`: 35 rows, 33 equal route O and 2 expected errors.
- None of these three has a route X comparison.

## Pitfalls

- Cost grows exponentially with the edge count. The 32-vertex limit does not mean that every graph finishes in practical time.
- `chromatic_polynomial` coefficients run from k^0 upward.
- `coefficient(i, j)` of a Tutte polynomial is the coefficient of x^i y^j.
- The graph with no vertex has chromatic polynomial 1 and chromatic number 0. A graph with no edge has T = 1.

## Related

- [Count spanning trees](count-spanning-trees.md): the tree count with no 24-edge limit.
- [Count matchings, independent sets and cliques](count-matchings-independent-sets-and-cliques.md): clique number and independent sets.
