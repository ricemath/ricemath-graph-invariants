# ricemath-graph-invariants

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. Roads and towns, computers and cables, or people and friendships are all graphs. The library counts and measures things in a graph. Engineers, scientists and students use it. Most answers are exact whole numbers, with no rounding. Here is one example. Take 4 towns in a ring, joined by 4 roads. The library tells you that there are 4 ways to keep all towns joined with only 3 roads. It also tells you that the two farthest towns are 2 roads apart.

This Rust crate calculates exact graph invariants for engineers and scientists.
It gives graph polynomials, counts, distances, and adjacency and Laplacian eigenvalues.

- `no_std` support: set `default-features = false`.
- No allocation: graphs, polynomials and matrix workspaces use fixed storage.
- No unsafe code in the Rust crate.
- Spectra in `f32` or `f64`; all other functions use exact integers.
- Same bits on every platform: square roots use `libm`.

## Install

```sh
cargo add ricemath-graph-invariants
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-graph-invariants = "0.1"
```

- **Versions:** the crate is at version 0.1.2 on crates.io. It needs Rust 1.85 or newer (edition 2024).
- **Platforms:** it works on each platform that Rust supports. It gives the same bits on every platform.
- **`no_std`:** set `default-features = false` on the dependency. The default feature is `std`.

For Go, run `go get ricemath.com/graph-invariants@latest`. See the [Go reference](https://pkg.go.dev/ricemath.com/graph-invariants) and the [Go guide](https://github.com/ricemath/ricemath-graph-invariants/blob/HEAD/go/README.md).

For Perl, install `Math::RiceMath::GraphInvariants` with `cpanm Math::RiceMath::GraphInvariants`. See the [Perl guide](docs/perl.md).

Import what you need at the top of your code:

```rust,ignore
use ricemath_graph_invariants::{Graph, Error, diameter, spanning_tree_count};
```

## Quick start

This program makes a path of 4 vertices. It then gets the spanning tree count and the diameter.

```rust
use ricemath_graph_invariants::{Graph, diameter, spanning_tree_count};
fn main() -> Result<(), ricemath_graph_invariants::Error> {
    // Construct an unweighted path from vertex pairs.
    let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3]])?;
    let trees = spanning_tree_count(&graph)?;
    let longest_distance = diameter(&graph)?; // Distances count edges.
    println!("{trees} spanning tree, diameter {longest_distance}");
    Ok(())
}
```

```text
1 spanning tree, diameter 3
```

This program shows an error. A graph with no edge is not connected, so it has no diameter.

```rust
use ricemath_graph_invariants::{Graph, diameter};
fn main() -> Result<(), ricemath_graph_invariants::Error> {
    let graph = Graph::empty(3)?;
    match diameter(&graph) {
        Ok(value) => println!("diameter {value}"),
        Err(error) => println!("error: {error}"),
    }
    Ok(())
}
```

```text
error: no value: the graph is not connected
```

## Functions

[The crate root](https://github.com/ricemath/ricemath-graph-invariants/blob/main/src/lib.rs) re-exports all functions below.
`g` is a simple, undirected, unweighted `Graph` with at most `MAX_VERTICES = 32` vertices.
Vertex identifiers start at zero. `n` is a vertex count and `m` is an edge count.
Eigenvalues, polynomial variables and coefficients are dimensionless. Counts have no physical units.
Distances count edges. Each name in the index links to its section.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| [`Graph::empty`](#graphempty) | `Result<Graph>` a graph with no edge | `n` vertices | Makes a start graph. |
| [`Graph::from_edges`](#graphfrom_edges) | `Result<Graph>` a graph | `n` vertices; `edges` pairs of vertex numbers | Makes a graph from a list of pairs. |
| [`adjacency_spectrum`](#adjacency_spectrum) | `Result<usize, Error>` | `g, out` | Gives the eigenvalues of the adjacency matrix. |
| [`laplacian_spectrum`](#laplacian_spectrum) | `Result<usize, Error>` | `g, out` | Gives the eigenvalues of the Laplacian matrix. |
| [`signless_laplacian_spectrum`](#signless_laplacian_spectrum) | `Result<usize, Error>` | `g, out` | Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). |
| [`normalized_laplacian_spectrum`](#normalized_laplacian_spectrum) | `Result<usize, Error>` | `g, out` | Gives the eigenvalues of the normalized Laplacian matrix. |
| [`spanning_tree_count`](#spanning_tree_count) | `Result<u128, Error>` | `g` | Tells you how many different spanning trees a graph has. |
| [`characteristic_polynomial`](#characteristic_polynomial) | `Result<IntPoly, Error>` | `g` | Gives the exact polynomial whose roots are the adjacency eigenvalues. |
| [`laplacian_characteristic_polynomial`](#laplacian_characteristic_polynomial) | `Result<IntPoly, Error>` | `g` | Gives the exact polynomial whose roots are the Laplacian eigenvalues. |
| [`chromatic_polynomial`](#chromatic_polynomial) | `IntPoly` | `g` | Tells you, for each number of colours, how many proper colourings the graph has. |
| [`chromatic_number`](#chromatic_number) | `usize` | `g` | Tells you the fewest colours that colour the graph properly. |
| [`tutte_polynomial`](#tutte_polynomial) | `Result<TuttePoly, Error>` | `g` | Gives the Tutte polynomial of a graph. |
| [`matching_polynomial`](#matching_polynomial) | `IntPoly` | `g` | Counts the matchings of each size and gives them as one polynomial. |
| [`perfect_matching_count`](#perfect_matching_count) | `u128` | `g` | Tells you how many ways you can pair all vertices so that each vertex is in one pair. |
| [`independence_polynomial`](#independence_polynomial) | `IntPoly` | `g` | Counts the independent sets of each size and gives them as one polynomial. |
| [`clique_polynomial`](#clique_polynomial) | `IntPoly` | `g` | Counts the cliques of each size and gives them as one polynomial. |
| [`independence_number`](#independence_number) | `usize` | `g` | Tells you the size of the largest independent set. |
| [`clique_number`](#clique_number) | `usize` | `g` | Tells you the size of the largest clique. |
| [`labeled_graph_count`](#labeled_graph_count) | `Result<u128, Error>` | `n` | Tells you how many different graphs you can draw on `n` named vertices. |
| [`connected_labeled_graph_count`](#connected_labeled_graph_count) | `Result<u128, Error>` | `n` | Tells you how many of the graphs on `n` named vertices are in one piece. |
| [`labeled_tree_count`](#labeled_tree_count) | `Result<u128, Error>` | `n` | Tells you how many trees you can build on `n` named vertices. |
| [`unlabeled_graph_count`](#unlabeled_graph_count) | `Result<u128, Error>` | `n` | Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices. |
| [`unlabeled_tree_count`](#unlabeled_tree_count) | `Result<u128, Error>` | `n` | Tells you how many trees on `n` vertices are different when you ignore the names of the vertices. |
| [`component_count`](#component_count) | `usize` | `g` | Tells you how many separate pieces the graph has. |
| [`diameter`](#diameter) | `Result<usize, Error>` | `g` | Tells you the longest of all the shortest trips between two vertices. |
| [`radius`](#radius) | `Result<usize, Error>` | `g` | Tells you how far the best-placed vertex is from the vertex that is farthest from it. |
| [`wiener_index`](#wiener_index) | `Result<u64, Error>` | `g` | Adds up the shortest distances of all pairs of vertices. |
| [`girth`](#girth) | `Result<usize, Error>` | `g` | Tells you the length of the shortest cycle. |
| [`triangle_count`](#triangle_count) | `u64` | `g` | Tells you how many triangles the graph has. |

Guides by task:

- [Compute adjacency and Laplacian spectra](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/guide/compute-graph-spectra.md)
- [Count spanning trees](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/guide/count-spanning-trees.md)
- [Compute characteristic polynomials](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/guide/compute-characteristic-polynomials.md)
- [Compute chromatic and Tutte polynomials](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/guide/compute-chromatic-and-tutte-polynomials.md)
- [Count matchings, independent sets and cliques](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/guide/count-matchings-independent-sets-and-cliques.md)
- [Count labeled and unlabeled graphs and trees](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/guide/count-graph-and-tree-families.md)
- [Compute graph distances and cycles](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/guide/compute-graph-distances-and-cycles.md)

The [guide index](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/guide/index.md) has a "Which function do I need?" map.
Each example below shows the real printed result under the code.

### `Graph::empty`

- **In plain words:** Makes a graph with `n` vertices and no edge. Use it as a start, then add edges.

- **Call:**

```rust,ignore
pub fn empty(n: usize) -> Result<Graph, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | vertices | the number of vertices | 0 to 32 |

- **Result:** `Result<Graph, Error>`: a `Graph` with `n` vertices and no edge.
- **Errors:** `InvalidInput` for `n`: `n` is above `MAX_VERTICES` (32). Give a smaller `n`.
- **Example:**

```rust
use ricemath_graph_invariants::Graph;
let graph = Graph::empty(5)?;
println!("{} vertices, {} edges", graph.order(), graph.size());
Ok(())
```

```text
5 vertices, 0 edges
```

- **Method:** It checks `n`, then fills a fixed table with no edge.

`Graph` is a simple, undirected graph with at most 32 vertices. It has no loop and no repeated edge. Vertex numbers start at 0. It keeps its edges in a fixed table, so it does not allocate memory. Read it with these methods: `order()` gives the vertex count, `size()` gives the edge count, `degree(v)` gives the edges at vertex `v`, `has_edge(u, v)` tests one edge, and `edges()` walks all edges.

### `Graph::from_edges`

- **In plain words:** Makes a graph from a list of pairs of vertices. Use it to enter your own network.

- **Call:**

```rust,ignore
pub fn from_edges(n: usize, edges: &[[usize; 2]]) -> Result<Graph, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | vertices | the number of vertices | 0 to 32 |
| `edges` | `&[[usize; 2]]` | vertex numbers | the pairs of vertices that an edge joins | each number is 0 to `n` − 1; no loop, no repeated edge |

- **Result:** `Result<Graph, Error>`: a `Graph`.
- **Errors:** `InvalidInput` for `n`: `n` is above 32. `InvalidInput` for `edges`: a vertex number is `n` or more, a pair joins a vertex to itself, or a pair is repeated. Correct the pair.
- **Example:**

```rust
use ricemath_graph_invariants::Graph;
let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3]])?;
println!("{} vertices, {} edges", graph.order(), graph.size());
println!("degree of vertex 1: {}", graph.degree(1));
Ok(())
```

```text
4 vertices, 3 edges
degree of vertex 1: 2
```

- **Method:** It checks each pair, then sets the edge in a fixed table.

### `adjacency_spectrum`

- **In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

- **Call:**

```rust,ignore
pub fn adjacency_spectrum<F: Float>(g: &Graph, out: &mut [F]) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |
| `out` | `&mut [f32]` or `&mut [f64]` | none | the slice that receives the eigenvalues | at least `g.order()` entries |

- **Result:** `Result<usize, Error>`: the number of values written, which is `g.order()`. The values are in `out`, in ascending order. They have no unit.
- **Errors:** `InvalidInput` for `out`: `out` has fewer than `g.order()` entries. Give a longer slice. `NoValue`: the method did not settle in 64 sweeps. The matrix gives no result.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, adjacency_spectrum};
let graph = Graph::from_edges(3, &[[0, 1], [1, 2]])?;
let mut values = [0.0_f64; 3];
let count = adjacency_spectrum(&graph, &mut values)?;
println!("{count} values: {values:.3?}");
Ok(())
```

```text
3 values: [-1.414, 0.000, 1.414]
```

- **Method:** Cyclic Jacobi iteration on the adjacency matrix A.

### `laplacian_spectrum`

- **In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

- **Call:**

```rust,ignore
pub fn laplacian_spectrum<F: Float>(g: &Graph, out: &mut [F]) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |
| `out` | `&mut [f32]` or `&mut [f64]` | none | the slice that receives the eigenvalues | at least `g.order()` entries |

- **Result:** `Result<usize, Error>`: the number of values written, which is `g.order()`. The values are in `out`, in ascending order. They have no unit.
- **Errors:** `InvalidInput` for `out`: `out` has fewer than `g.order()` entries. Give a longer slice. `NoValue`: the method did not settle in 64 sweeps. The matrix gives no result.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, laplacian_spectrum};
let graph = Graph::from_edges(3, &[[0, 1], [1, 2]])?;
let mut values = [0.0_f64; 3];
let count = laplacian_spectrum(&graph, &mut values)?;
println!("{count} values: {values:.3?}");
Ok(())
```

```text
3 values: [0.000, 1.000, 3.000]
```

- **Method:** Cyclic Jacobi iteration on L = D − A.

### `signless_laplacian_spectrum`

- **In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

- **Call:**

```rust,ignore
pub fn signless_laplacian_spectrum<F: Float>(g: &Graph, out: &mut [F]) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |
| `out` | `&mut [f32]` or `&mut [f64]` | none | the slice that receives the eigenvalues | at least `g.order()` entries |

- **Result:** `Result<usize, Error>`: the number of values written, which is `g.order()`. The values are in `out`, in ascending order. They have no unit.
- **Errors:** `InvalidInput` for `out`: `out` has fewer than `g.order()` entries. Give a longer slice. `NoValue`: the method did not settle in 64 sweeps. The matrix gives no result.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, signless_laplacian_spectrum};
let graph = Graph::from_edges(3, &[[0, 1], [1, 2]])?;
let mut values = [0.0_f64; 3];
let count = signless_laplacian_spectrum(&graph, &mut values)?;
println!("{count} values: {values:.3?}");
Ok(())
```

```text
3 values: [0.000, 1.000, 3.000]
```

- **Method:** Cyclic Jacobi iteration on Q = D + A.

### `normalized_laplacian_spectrum`

- **In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

- **Call:**

```rust,ignore
pub fn normalized_laplacian_spectrum<F: Float>(g: &Graph, out: &mut [F]) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |
| `out` | `&mut [f32]` or `&mut [f64]` | none | the slice that receives the eigenvalues | at least `g.order()` entries |

- **Result:** `Result<usize, Error>`: the number of values written, which is `g.order()`. The values are in `out`, in ascending order. They have no unit.
- **Errors:** `InvalidInput` for `out`: `out` has fewer than `g.order()` entries. Give a longer slice. `NoValue`: the method did not settle in 64 sweeps. The matrix gives no result.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, normalized_laplacian_spectrum};
let graph = Graph::from_edges(3, &[[0, 1], [1, 2]])?;
let mut values = [0.0_f64; 3];
let count = normalized_laplacian_spectrum(&graph, &mut values)?;
println!("{count} values: {values:.3?}");
Ok(())
```

```text
3 values: [0.000, 1.000, 2.000]
```

- **Method:** Cyclic Jacobi iteration on I − D^(−1/2) A D^(−1/2).

### `spanning_tree_count`

- **In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

- **Call:**

```rust,ignore
pub fn spanning_tree_count(g: &Graph) -> Result<u128, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `Result<u128, Error>`: the number of spanning trees, a whole number with no unit. A graph with no vertices or a graph that is not connected gives 0.
- **Errors:** `NoValue`: the count does not fit `u128`. Use a smaller graph.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, spanning_tree_count};
let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
let trees = spanning_tree_count(&graph)?;
println!("{trees}");
Ok(())
```

```text
4
```

- **Method:** Kirchhoff's matrix-tree theorem: the determinant of a reduced Laplacian matrix, with three prime moduli.

### `characteristic_polynomial`

- **In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

- **Call:**

```rust,ignore
pub fn characteristic_polynomial(g: &Graph) -> Result<IntPoly, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `Result<IntPoly, Error>`: an `IntPoly`: exact `i128` coefficients, lowest power first. They have no unit.
- **Errors:** `NoValue`: a middle number or the result does not fit its integer type. The graph is too rich for this function.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, characteristic_polynomial};
let graph = Graph::from_edges(3, &[[0, 1], [1, 2], [2, 0]])?;
let poly = characteristic_polynomial(&graph)?;
println!("{:?}", poly.coefficients());
Ok(())
```

```text
[-2, -3, 0, 1]
```

- **Method:** Faddeev-LeVerrier recursion for det(xI − A).

`IntPoly` is a polynomial in one variable with exact `i128` coefficients. `coefficients()` gives them with the lowest power first. `coefficient(k)` gives the coefficient of `x^k`, `degree()` gives the highest power, and `evaluate(x)` gives the value at `x`.

### `laplacian_characteristic_polynomial`

- **In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

- **Call:**

```rust,ignore
pub fn laplacian_characteristic_polynomial(g: &Graph) -> Result<IntPoly, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `Result<IntPoly, Error>`: an `IntPoly`: exact `i128` coefficients, lowest power first. They have no unit.
- **Errors:** `NoValue`: a middle number or the result does not fit its integer type. The graph is too rich for this function.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, laplacian_characteristic_polynomial};
let graph = Graph::from_edges(3, &[[0, 1], [1, 2], [2, 0]])?;
let poly = laplacian_characteristic_polynomial(&graph)?;
println!("{:?}", poly.coefficients());
Ok(())
```

```text
[0, 9, -6, 1]
```

- **Method:** Faddeev-LeVerrier recursion for det(xI − L).

### `chromatic_polynomial`

- **In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

- **Call:**

```rust,ignore
pub fn chromatic_polynomial(g: &Graph) -> IntPoly
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `IntPoly`: the number of proper colourings as a polynomial in the number of colours. an `IntPoly`: exact `i128` coefficients, lowest power first. They have no unit.
- **Errors:** None for a valid `Graph`. `evaluate` gives `NoValue` on overflow.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, chromatic_polynomial};
let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
let poly = chromatic_polynomial(&graph);
println!("{:?}", poly.coefficients());
println!("{}", poly.evaluate(3)?);
Ok(())
```

```text
[0, -3, 6, -4, 1]
18
```

- **Method:** Deletion and contraction of edges.

### `chromatic_number`

- **In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

- **Call:**

```rust,ignore
pub fn chromatic_number(g: &Graph) -> usize
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `usize`: the fewest colours, with no unit.
- **Errors:** None for a valid `Graph`.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, chromatic_number};
let graph = Graph::from_edges(3, &[[0, 1], [1, 2], [2, 0]])?;
let colours = chromatic_number(&graph);
println!("{colours}");
Ok(())
```

```text
3
```

- **Method:** A search for the smallest number of colours that works.

### `tutte_polynomial`

- **In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

- **Call:**

```rust,ignore
pub fn tutte_polynomial(g: &Graph) -> Result<TuttePoly, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `Result<TuttePoly, Error>`: a `TuttePoly` with exact `u64` coefficients of `x^i y^j`. The values have no unit.
- **Errors:** `InvalidInput` for `g`: the graph has more than 24 edges (`MAX_TUTTE_EDGES`). Remove edges. `NoValue`: a coefficient does not fit `u64`.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, tutte_polynomial};
let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
let poly = tutte_polynomial(&graph)?;
println!("{}", poly.coefficient(3, 0));
println!("{}", poly.evaluate(1, 1)?);
Ok(())
```

```text
1
4
```

- **Method:** Deletion and contraction of edges.

`TuttePoly` is a polynomial in two variables with exact `u64` coefficients. `coefficient(i, j)` gives the coefficient of `x^i y^j`. `x_degree()` and `y_degree()` give the highest powers. `evaluate(x, y)` gives the value at a point and can give `NoValue` on overflow.

### `matching_polynomial`

- **In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

- **Call:**

```rust,ignore
pub fn matching_polynomial(g: &Graph) -> IntPoly
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `IntPoly`: an `IntPoly`: exact `i128` coefficients, lowest power first. They have no unit. The sign of the term for k-edge matchings is (−1)^k.
- **Errors:** None for a valid `Graph`.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, matching_polynomial};
let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3]])?;
let poly = matching_polynomial(&graph);
println!("{:?}", poly.coefficients());
Ok(())
```

```text
[1, 0, -3, 0, 1]
```

- **Method:** Recursion on edges and vertices: the sum of (−1)^k m_k x^(n−2k).

### `perfect_matching_count`

- **In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

- **Call:**

```rust,ignore
pub fn perfect_matching_count(g: &Graph) -> u128
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `u128`: the number of perfect matchings, with no unit.
- **Errors:** None for a valid `Graph`.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, perfect_matching_count};
let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
let count = perfect_matching_count(&graph);
println!("{count}");
Ok(())
```

```text
2
```

- **Method:** Recursion on sets of vertices.

### `independence_polynomial`

- **In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

- **Call:**

```rust,ignore
pub fn independence_polynomial(g: &Graph) -> IntPoly
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `IntPoly`: an `IntPoly`: exact `i128` coefficients, lowest power first. They have no unit. The coefficient of `x^k` counts the independent sets of size k. The empty set counts once.
- **Errors:** None for a valid `Graph`.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, independence_polynomial};
let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
let poly = independence_polynomial(&graph);
println!("{:?}", poly.coefficients());
Ok(())
```

```text
[1, 4, 2]
```

- **Method:** Recursion on vertices.

### `clique_polynomial`

- **In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

- **Call:**

```rust,ignore
pub fn clique_polynomial(g: &Graph) -> IntPoly
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `IntPoly`: an `IntPoly`: exact `i128` coefficients, lowest power first. They have no unit. The coefficient of `x^k` counts the cliques of size k.
- **Errors:** None for a valid `Graph`.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, clique_polynomial};
let graph = Graph::from_edges(3, &[[0, 1], [1, 2], [2, 0]])?;
let poly = clique_polynomial(&graph);
println!("{:?}", poly.coefficients());
Ok(())
```

```text
[1, 3, 3, 1]
```

- **Method:** The independence polynomial of the complement graph.

### `independence_number`

- **In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

- **Call:**

```rust,ignore
pub fn independence_number(g: &Graph) -> usize
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `usize`: the size of the largest independent set, in vertices.
- **Errors:** None for a valid `Graph`.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, independence_number};
let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
let size = independence_number(&graph);
println!("{size}");
Ok(())
```

```text
2
```

- **Method:** A search over sets of vertices.

### `clique_number`

- **In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

- **Call:**

```rust,ignore
pub fn clique_number(g: &Graph) -> usize
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `usize`: the size of the largest clique, in vertices.
- **Errors:** None for a valid `Graph`.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, clique_number};
let graph = Graph::from_edges(3, &[[0, 1], [1, 2], [2, 0]])?;
let size = clique_number(&graph);
println!("{size}");
Ok(())
```

```text
3
```

- **Method:** A search over sets of vertices.

### `labeled_graph_count`

- **In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

- **Call:**

```rust,ignore
pub fn labeled_graph_count(n: usize) -> Result<u128, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | vertices | the number of vertices | 0 to 16 |

- **Result:** `Result<u128, Error>`: the number of labeled simple graphs. `n` = 0 gives 1, a whole number with no unit.
- **Errors:** `InvalidInput` for `n`: `n` is above 16. Give a smaller `n`.
- **Example:**

```rust
use ricemath_graph_invariants::labeled_graph_count;
let count = labeled_graph_count(4)?;
println!("{count}");
Ok(())
```

```text
64
```

- **Method:** The formula 2^(n(n−1)/2).

### `connected_labeled_graph_count`

- **In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

- **Call:**

```rust,ignore
pub fn connected_labeled_graph_count(n: usize) -> Result<u128, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | vertices | the number of vertices | 0 to 16 |

- **Result:** `Result<u128, Error>`: the number of connected labeled graphs. `n` = 0 gives 1 by convention, a whole number with no unit.
- **Errors:** `InvalidInput` for `n`: `n` is above 16. Give a smaller `n`.
- **Example:**

```rust
use ricemath_graph_invariants::connected_labeled_graph_count;
let count = connected_labeled_graph_count(4)?;
println!("{count}");
Ok(())
```

```text
38
```

- **Method:** A recurrence over the size of the component that holds vertex 0.

### `labeled_tree_count`

- **In plain words:** Tells you how many trees you can build on `n` named vertices.

- **Call:**

```rust,ignore
pub fn labeled_tree_count(n: usize) -> Result<u128, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | vertices | the number of vertices | 0 to 28 |

- **Result:** `Result<u128, Error>`: the number of labeled trees. `n` = 0 or 1 gives 1, a whole number with no unit.
- **Errors:** `InvalidInput` for `n`: `n` is above 28. Give a smaller `n`.
- **Example:**

```rust
use ricemath_graph_invariants::labeled_tree_count;
let count = labeled_tree_count(5)?;
println!("{count}");
Ok(())
```

```text
125
```

- **Method:** Cayley's formula n^(n−2).

### `unlabeled_graph_count`

- **In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

- **Call:**

```rust,ignore
pub fn unlabeled_graph_count(n: usize) -> Result<u128, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | vertices | the number of vertices | 0 to 16 |

- **Result:** `Result<u128, Error>`: the number of unlabeled simple graphs. `n` = 0 gives 1, a whole number with no unit.
- **Errors:** `InvalidInput` for `n`: `n` is above 16. Give a smaller `n`.
- **Example:**

```rust
use ricemath_graph_invariants::unlabeled_graph_count;
let count = unlabeled_graph_count(5)?;
println!("{count}");
Ok(())
```

```text
34
```

- **Method:** Polya counting over the cycle types of the vertex permutations.

### `unlabeled_tree_count`

- **In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

- **Call:**

```rust,ignore
pub fn unlabeled_tree_count(n: usize) -> Result<u128, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | vertices | the number of vertices | 0 to 84 |

- **Result:** `Result<u128, Error>`: the number of unlabeled trees. `n` = 0 gives 1, a whole number with no unit.
- **Errors:** `InvalidInput` for `n`: `n` is above 84. Give a smaller `n`.
- **Example:**

```rust
use ricemath_graph_invariants::unlabeled_tree_count;
let count = unlabeled_tree_count(7)?;
println!("{count}");
Ok(())
```

```text
11
```

- **Method:** Otter's formula: count rooted trees, then correct for the root.

### `component_count`

- **In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

- **Call:**

```rust,ignore
pub fn component_count(g: &Graph) -> usize
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `usize`: the number of connected components. A graph with no vertices gives 0.
- **Errors:** None for a valid `Graph`.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, component_count};
let graph = Graph::from_edges(5, &[[0, 1], [2, 3]])?;
let pieces = component_count(&graph);
println!("{pieces}");
Ok(())
```

```text
3
```

- **Method:** Breadth-first search from each vertex that is not yet reached.

### `diameter`

- **In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

- **Call:**

```rust,ignore
pub fn diameter(g: &Graph) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `Result<usize, Error>`: the diameter, in edges.
- **Errors:** `NoValue`: the graph has no vertex or is not connected. Give a nonempty connected graph.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, diameter};
let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3]])?;
let value = diameter(&graph)?;
println!("{value}");
Ok(())
```

```text
3
```

- **Method:** The largest eccentricity, by breadth-first search from each vertex.

### `radius`

- **In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

- **Call:**

```rust,ignore
pub fn radius(g: &Graph) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `Result<usize, Error>`: the radius, in edges.
- **Errors:** `NoValue`: the graph has no vertex or is not connected. Give a nonempty connected graph.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, radius};
let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3]])?;
let value = radius(&graph)?;
println!("{value}");
Ok(())
```

```text
2
```

- **Method:** The smallest eccentricity, by breadth-first search from each vertex.

### `wiener_index`

- **In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

- **Call:**

```rust,ignore
pub fn wiener_index(g: &Graph) -> Result<u64, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `Result<u64, Error>`: the sum of the distances of all unordered vertex pairs, in edges.
- **Errors:** `NoValue`: the graph has no vertex or is not connected. Give a nonempty connected graph. `NoValue` also when the sum does not fit `u64`.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, wiener_index};
let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3]])?;
let value = wiener_index(&graph)?;
println!("{value}");
Ok(())
```

```text
10
```

- **Method:** The sum of shortest-path distances over unordered pairs, by breadth-first search.

### `girth`

- **In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

- **Call:**

```rust,ignore
pub fn girth(g: &Graph) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `Result<usize, Error>`: the length of the shortest cycle, in edges.
- **Errors:** `NoValue`: the graph has no cycle. Handle this error when the graph can be a forest.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, girth};
let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
let value = girth(&graph)?;
println!("{value}");
Ok(())
```

```text
4
```

- **Method:** Breadth-first search from each vertex.

### `triangle_count`

- **In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

- **Call:**

```rust,ignore
pub fn triangle_count(g: &Graph) -> u64
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `&Graph` | vertices, edges | the graph | 0 to 32 vertices |

- **Result:** `u64`: the number of triangles, with no unit. Each triangle counts once.
- **Errors:** None for a valid `Graph`.
- **Example:**

```rust
use ricemath_graph_invariants::{Graph, triangle_count};
let graph = Graph::from_edges(4, &[[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]])?;
let count = triangle_count(&graph);
println!("{count}");
Ok(())
```

```text
4
```

- **Method:** A count of shared neighbours on each edge.

## Errors

`Error` is a non-exhaustive enum with `InvalidInput { name, reason }` and `NoValue { reason }`.
It implements `Display` and `core::error::Error`. The functions check inputs in argument order.

- `InvalidInput`: graph constructors reject more than 32 vertices, out-of-range endpoints, loops and repeated edges. Builders also check their family sizes; see [Graph](https://github.com/ricemath/ricemath-graph-invariants/blob/main/src/graph.rs). Spectra reject short `out` slices. Tutte rejects more than 24 edges. Family counts reject `n` above their table limits. Correct the input that `name` gives.
- `NoValue`: diameter, radius and Wiener index need a nonempty connected graph. Girth needs a cycle. Checked integer overflow, also intermediate overflow, gives `NoValue`. Spectra give `NoValue` if Jacobi iteration does not converge in 64 sweeps.

Functions that return a bare integer or `IntPoly` have no error return for a valid `Graph`.
Empty and disconnected graphs have zero spanning trees. The empty characteristic polynomial is one.
Graph limits give the supported inputs, not practical run times.
Chromatic, Tutte, matching, independence and clique calculations have exponential cost.
Speed is not measured.

## Number types

The four spectrum functions accept `f32` or `f64` through the sealed `Float` trait.
The element type of the output array selects the precision.
They write the first `g.order()` entries in ascending order and return that count.
Square roots use `libm`. All other functions use exact integers.
`IntPoly` keeps exact `i128` coefficients in ascending powers.
`TuttePoly` keeps exact `u64` coefficients of `x^i y^j`.
The library allocates nothing.

## Accuracy

The tests compare the results of the library with values from independent calculations.
[The validation report](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/validation-report.json) lists 903 exact comparisons. In 856 of them the result is equal to the reference value. The other 47 are expected errors. 383 of them also match values from a second tool.
Spectra have 424 comparisons for the two precisions: 16 expected errors and 400 comparisons with a second tool. Each function has 53 comparisons per precision.
The reference values come from exact Python arithmetic or mpmath at 60 digits, from independent recurrences and brute force, and from sympy, numpy and scipy where available.
Identity checks and closed forms run in Rust. [The specs](https://github.com/ricemath/ricemath-graph-invariants/blob/main/spec/) describe each method.
For spectra, the test limit is: the largest absolute eigenvalue error is at most k × epsilon × max(1, the largest absolute reference eigenvalue).
The largest measured normalized error in the report is 5.971, and the largest k is 64.
These are measurements on the test graphs, not error guarantees for every graph.

## Sources

The methods are the matrix-tree theorem, Faddeev-LeVerrier recursion, deletion-contraction, Polya counting, Otter's formula and the cyclic Jacobi method.
The code was written new from the mathematical definitions. The books and papers that name these methods are cited, but no text of them was read for the formulas.
The Python packages mpmath, numpy, scipy and sympy gave reference values only; their source was not read.
[PROVENANCE.md](https://github.com/ricemath/ricemath-graph-invariants/blob/main/PROVENANCE.md) has the table of sources, with the "Read" column. [NOTICE](https://github.com/ricemath/ricemath-graph-invariants/blob/main/NOTICE) has the recorded provenance.

## Release notes

### Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Rust 0.1.1 (2026-12-08)

- Package update. The functions are the same as in 0.1.0.

### Rust 0.1.0 (2026-12-08)

- Graphs: `Graph` (at most 32 vertices), builders and edits, `IntPoly`, `TuttePoly`, `Error`, the `Float` type for `f32` and `f64`, and `VERSION`.
- Spectra: `adjacency_spectrum`, `laplacian_spectrum`, `signless_laplacian_spectrum`, `normalized_laplacian_spectrum`.
- Trees: `spanning_tree_count`, exact.
- Polynomials: `characteristic_polynomial`, `laplacian_characteristic_polynomial`, `chromatic_polynomial`, `tutte_polynomial` (at most 24 edges), `matching_polynomial`, `independence_polynomial`, `clique_polynomial`.
- Numbers: `chromatic_number`, `perfect_matching_count`, `independence_number`, `clique_number`.
- Counts of graph families: `labeled_graph_count`, `connected_labeled_graph_count`, `labeled_tree_count`, `unlabeled_graph_count`, `unlabeled_tree_count`.
- Distances and cycles: `component_count`, `diameter`, `radius`, `wiener_index`, `girth`, `triangle_count`.
- All 27 functions are at the crate root. The crate does not allocate memory, has no unsafe code, works with `no_std`, and checks integer arithmetic.
- Dual licence: MIT or Apache-2.0.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-graph-invariants/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on [the issues page](https://github.com/ricemath/ricemath-graph-invariants/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
