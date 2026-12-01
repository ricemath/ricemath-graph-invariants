# ricemath-graph-invariants

Graph invariants of small graphs in Rust: the chromatic, Tutte, matching, independence, clique and
characteristic polynomials, the spanning tree count, the chromatic, independence and clique numbers,
distance invariants (components, diameter, radius, Wiener index, girth, triangles) and counts of graph
families (labeled and unlabeled graphs and trees) as exact integers; the adjacency, Laplacian, signless
Laplacian and normalized Laplacian spectra in `f32` and `f64`. A graph has at most 32 vertices and is
stored as adjacency bitsets. `no_std`, no allocation, no unsafe code; overflow is an error, never a
wrong value.

## Status: started, nothing published

The repository is seeded: the graph type, the exact result types, the four spectra, the spanning tree
count, the oracle fixtures of every planned function and the gate. The SkyBuild factory writes the
other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
