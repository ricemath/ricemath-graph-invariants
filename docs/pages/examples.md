# Worked examples

These examples use small networks to answer questions from daily work.

## Count ways to keep four sites connected

Four sites have a direct link between every pair. The complete network has 6 links.

```rust
use ricemath_graph_invariants::{Graph, spanning_tree_count};
let graph = Graph::complete(4).unwrap();
println!("{} spanning trees", spanning_tree_count(&graph).unwrap());
```

```python
import pyrmathgraphinvariants as gi
print(gi.spanning_tree_count(gi.complete(4)), "spanning trees")
```

```text
16 spanning trees
```

There are 16 ways to keep all four sites connected with no loop.

## Find the fewest channels for a four-site ring

Four sites form a ring with 4 links. Adjacent sites cannot use the same channel.

```rust
use ricemath_graph_invariants::{Graph, chromatic_number};
let graph = Graph::cycle(4).unwrap();
println!("{} channels", chromatic_number(&graph));
```

```python
import pyrmathgraphinvariants as gi
print(gi.chromatic_number(gi.cycle(4)), "channels")
```

```text
2 channels
```

Two channels are enough to assign different channels to linked sites.

## Measure the longest trip across a six-site ring

Six sites form a ring with 6 links. Distance counts the links in a shortest trip.

```rust
use ricemath_graph_invariants::{Graph, diameter};
let graph = Graph::cycle(6).unwrap();
println!("{} links", diameter(&graph).unwrap());
```

```python
import pyrmathgraphinvariants as gi
print(gi.diameter(gi.cycle(6)), "links")
```

```text
3 links
```

The most distant pair needs three links for a shortest trip.

## Check whether a three-site path is balanced

Three sites form a path with 2 links. The adjacency spectrum gives three eigenvalues.

```rust
use ricemath_graph_invariants::{Graph, adjacency_spectrum};
let graph = Graph::path(3).unwrap();
let mut values = [0.0_f64; 3];
adjacency_spectrum(&graph, &mut values).unwrap();
println!("{values:.3?}");
```

```python
import pyrmathgraphinvariants as gi
print([round(value, 3) for value in gi.adjacency_spectrum(gi.path(3))])
```

```text
[-1.414, 0.000, 1.414]
```

The paired positive and negative values describe the symmetric path structure.
