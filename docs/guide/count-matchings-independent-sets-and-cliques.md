# Count matchings, independent sets and cliques in a graph

To count matchings and perfect matchings, call `matching_polynomial` and `perfect_matching_count`.
To count independent (stable) sets and cliques by size, call `independence_polynomial` and `clique_polynomial`.
`independence_number` and `clique_number` give the largest sizes. All counts are exact.

## Complete example

```rust
use ricemath_graph_invariants::{
    Graph, clique_number, clique_polynomial, independence_number, independence_polynomial,
    matching_polynomial, perfect_matching_count,
};
use std::io::Write;
// Input: a cycle on 4 vertices.
let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
let matching = matching_polynomial(&graph); // x^4 - 4x^2 + 2
let perfect = perfect_matching_count(&graph);
writeln!(std::io::stdout(), "matching: {:?}", matching.coefficients())?;
writeln!(std::io::stdout(), "perfect matchings: {perfect}")?;
assert_eq!(matching.coefficients(), &[2, 0, -4, 0, 1]);
assert_eq!(perfect, 2);
let independent = independence_polynomial(&graph); // 1 + 4x + 2x^2
let cliques = clique_polynomial(&graph); // 1 + 4x + 4x^2
writeln!(
    std::io::stdout(),
    "independent: {:?}",
    independent.coefficients()
)?;
writeln!(std::io::stdout(), "cliques: {:?}", cliques.coefficients())?;
assert_eq!(independent.coefficients(), &[1, 4, 2]);
assert_eq!(cliques.coefficients(), &[1, 4, 4]);
let largest = (independence_number(&graph), clique_number(&graph));
writeln!(std::io::stdout(), "largest sizes: {largest:?}")?;
assert_eq!(largest, (2, 2));
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `n` (constructor) | vertices | 0 to 32 | `InvalidInput` |
| `edges` (constructor) | pairs of zero-based vertex labels | labels below `n`, no loops, no repeats | `InvalidInput` named `edges` |

## Errors

The six functions return plain values and accept every valid `Graph`.
Handle errors where you build the graph.

## Accuracy

Results are exact integers. In the [validation report](../validation-report.json), every row below equals route O; none has a route X comparison.

- `matching_polynomial`, `perfect_matching_count`: 35 rows each.
- `independence_polynomial`, `independence_number`: 41 rows each.
- `clique_polynomial`, `clique_number`: 41 rows each.

## Pitfalls

- The matching polynomial is the sum of (−1)^k m_k x^(n−2k). Signs alternate; take absolute values for the counts m_k.
- In independence and clique polynomials, the coefficient of x^k counts sets of k vertices. The constant 1 is the empty set.
- An odd vertex count has 0 perfect matchings. The graph with no vertex has 1.
- A largest (maximum) set is not the same as a set that cannot be extended (maximal).
- All these computations have exponential cost.

## Related

- [Compute chromatic and Tutte polynomials](compute-chromatic-and-tutte-polynomials.md): colourings.
- [Compute characteristic polynomials](compute-characteristic-polynomials.md): equals the matching polynomial for forests.
