# Compute graph distances and cycles
To find the number of connected components, the diameter, radius, Wiener index (sum of shortest-path distances), girth (shortest cycle length) or triangle count of a graph, call the function of that name.
Distances count edges; the graph is unweighted.

## Complete example
```rust
use ricemath_graph_invariants::{
    Graph, component_count, diameter, girth, radius, triangle_count, wiener_index,
};
use std::io::Write;
// Input: a cycle on 6 vertices.
let graph = Graph::cycle(6)?;
let shape = (
    diameter(&graph)?,
    radius(&graph)?,
    wiener_index(&graph)?,
    girth(&graph)?,
);
writeln!(
    std::io::stdout(),
    "diameter, radius, Wiener, girth: {shape:?}"
)?;
assert_eq!(shape, (3, 3, 27, 6));
assert_eq!(component_count(&graph), 1);
assert_eq!(triangle_count(&Graph::complete(4)?), 4);
// A path has no cycle, so girth has no value.
assert!(girth(&Graph::path(4)?).is_err());
Ok(())
```

## Inputs
| Function | Input | Unit of result | Requirement |
|---|---|---|---|
| `component_count` | `Graph` | components | none; the empty graph gives 0 |
| `diameter` | `Graph` | edges | nonempty and connected |
| `radius` | `Graph` | edges | nonempty and connected |
| `wiener_index` | `Graph` | sum of edge distances | nonempty and connected |
| `girth` | `Graph` | edges | graph contains a cycle |
| `triangle_count` | `Graph` | triangles | none |

The graph has at most 32 vertices. Constructors reject larger sizes with `InvalidInput`.

## Errors
- `Error::NoValue`: `diameter`, `radius` or `wiener_index` got an empty or disconnected graph, `girth` got a graph with no cycle, or a sum overflowed.
- `Error::InvalidInput`: a graph constructor rejected its input.

## Accuracy
Results are exact integers. The [validation report](../validation-report.json) has these rows:
`component_count` 51 (51 equal route O results, 51 route X comparisons);
`diameter`, `radius` and `wiener_index` 51 each (45 equal, 6 expected errors, 45 route X comparisons);
`girth` 51 (38 equal, 13 expected errors);
`triangle_count` 51 (51 equal, 50 route X comparisons).

## Pitfalls
- `component_count` and `triangle_count` return a bare number, not a `Result`.
- Each triangle counts once, not six times.
- The Wiener index sums over unordered vertex pairs.
- Distances count edges. No weights can be entered.

## Related
- [Count spanning trees](count-spanning-trees.md): zero for a disconnected graph.
- [Compute graph spectra](compute-graph-spectra.md): eigenvalues of the same graph.
- [Count labeled and unlabeled graphs and trees](count-graph-and-tree-families.md): family counts.
