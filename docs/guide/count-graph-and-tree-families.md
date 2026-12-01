# Count labeled and unlabeled graphs and trees
To count labeled graphs, connected labeled graphs, labeled trees (Cayley's formula), unlabeled graphs or unlabeled trees on `n` vertices, call one of five functions that take only `n`.
Each returns an exact `u128`. Unlabeled graph counts use Polya counting; unlabeled tree counts use Otter's formula.

## Complete example
```rust
use ricemath_graph_invariants::{
    connected_labeled_graph_count, labeled_graph_count, labeled_tree_count,
    unlabeled_graph_count, unlabeled_tree_count,
};
use std::io::Write;
// Input: vertex count n = 4.
let labeled = labeled_graph_count(4)?; // 2^6
let connected = connected_labeled_graph_count(4)?;
let trees = labeled_tree_count(5)?; // 5^3
let unlabeled = unlabeled_graph_count(4)?;
let unlabeled_trees = unlabeled_tree_count(6)?;
writeln!(
    std::io::stdout(),
    "{labeled} {connected} {trees} {unlabeled} {unlabeled_trees}"
)?;
assert_eq!((labeled, connected, trees), (64, 38, 125));
assert_eq!((unlabeled, unlabeled_trees), (11, 6));
// n above the table limit is an error.
assert!(labeled_graph_count(17).is_err());
Ok(())
```

## Inputs
| Function | Unit | Valid range | Outside the range |
|---|---|---|---|
| `labeled_graph_count` | vertices | 0 to 16 | `InvalidInput` named `n` |
| `connected_labeled_graph_count` | vertices | 0 to 16 | `InvalidInput` named `n` |
| `labeled_tree_count` | vertices | 0 to 28 | `InvalidInput` named `n` |
| `unlabeled_graph_count` | vertices | 0 to 16 | `InvalidInput` named `n` |
| `unlabeled_tree_count` | vertices | 0 to 84 | `InvalidInput` named `n` |

## Errors
- `Error::InvalidInput`: `n` is above the limit in the table. Use a smaller `n`.
- `Error::NoValue`: a checked integer step overflowed `u128`.

## Accuracy
All five results are exact integers. The [validation report](../validation-report.json) has these rows:
`labeled_graph_count` 19 (17 equal route O results, 2 expected errors);
`connected_labeled_graph_count` 19 (17, 2; 5 route X comparisons);
`labeled_tree_count` 31 (29, 2);
`unlabeled_graph_count` 19 (17, 2; 5 route X comparisons);
`unlabeled_tree_count` 23 (21, 2; 5 route X comparisons).

## Pitfalls
- Labeled counts treat vertex names as distinct; unlabeled counts treat isomorphic graphs as one.
- `n = 0` gives 1 for the graph counts and for the tree counts, by convention. `n = 1` gives 1 for trees.
- The counts use no `Graph` value. They count graph families, not the graph you hold.

## Related
- [Count spanning trees](count-spanning-trees.md): trees inside one given graph.
- [Compute graph distances and cycles](compute-graph-distances-and-cycles.md): components and connectivity of one graph.
