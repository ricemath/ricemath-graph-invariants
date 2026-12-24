# pyrmathgraphinvariants

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-graph-invariants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-graph-invariants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-graph-invariants/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-graph-invariants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. Roads and towns, computers and cables, or people and friendships are all graphs. The library counts and measures things in a graph. Engineers, scientists and students use it. Most answers are exact whole numbers, with no rounding. Here is one example. Take 4 towns in a ring, joined by 4 roads. The library tells you that there are 4 ways to keep all towns joined with only 3 roads. It also tells you that the two farthest towns are 2 roads apart.

## Install

```sh
pip install pyrmathgraphinvariants
```

The package needs Python 3.11 or later.
A wheel has no runtime dependency.
The wheels cover Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64).
Each wheel holds all it needs. You do not need Rust.

Import the package like this:

```python
import pyrmathgraphinvariants as gi
```

See also [Install](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/python-install.md), [Wheels](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/python-wheels.md) and [Python notes](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/python-notes.md).
How the package works inside is in [the Python document](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/python.md).

## Quick start

This program gets a result. It uses the Petersen graph, a well known graph with 10 vertices.

```python
import pyrmathgraphinvariants as gi

graph = gi.petersen()
print("spanning_tree_count:", gi.spanning_tree_count(graph))
print("chromatic_number:", gi.chromatic_number(graph))
print("girth:", gi.girth(graph))
```

```text
spanning_tree_count: 2000
chromatic_number: 3
girth: 5
```

This program shows an error. An empty graph has no diameter, so the call fails.

```python
import pyrmathgraphinvariants as gi

try:
    gi.diameter(gi.empty(0))
except gi.NoValueError as error:
    print("diameter(empty):", error.kind_name, error.reason)
```

```text
diameter(empty): no_value the graph has no vertices
```

## Functions

The package has these functions. Click a name to read its section.
Each function takes a `Graph` of at most 32 vertices. Make a `Graph` with a builder function.

- Eigenvalues (spectra): [`adjacency_spectrum`](#adjacency_spectrum), [`laplacian_spectrum`](#laplacian_spectrum), [`signless_laplacian_spectrum`](#signless_laplacian_spectrum), [`normalized_laplacian_spectrum`](#normalized_laplacian_spectrum)
- Spanning trees: [`spanning_tree_count`](#spanning_tree_count)
- Characteristic polynomials: [`characteristic_polynomial`](#characteristic_polynomial), [`laplacian_characteristic_polynomial`](#laplacian_characteristic_polynomial)
- Colouring: [`chromatic_polynomial`](#chromatic_polynomial), [`chromatic_number`](#chromatic_number)
- Tutte polynomial: [`tutte_polynomial`](#tutte_polynomial)
- Matchings: [`matching_polynomial`](#matching_polynomial), [`perfect_matching_count`](#perfect_matching_count)
- Independent sets and cliques: [`independence_polynomial`](#independence_polynomial), [`clique_polynomial`](#clique_polynomial), [`independence_number`](#independence_number), [`clique_number`](#clique_number)
- Counting families of graphs: [`labeled_graph_count`](#labeled_graph_count), [`connected_labeled_graph_count`](#connected_labeled_graph_count), [`labeled_tree_count`](#labeled_tree_count), [`unlabeled_graph_count`](#unlabeled_graph_count), [`unlabeled_tree_count`](#unlabeled_tree_count)
- Distances and cycles: [`component_count`](#component_count), [`diameter`](#diameter), [`radius`](#radius), [`wiener_index`](#wiener_index), [`girth`](#girth), [`triangle_count`](#triangle_count)
- More invariants: [`acyclic_orientation_count`](#acyclic_orientation_count), [`center`](#center), [`chromatic_index`](#chromatic_index), [`closed_walk_count`](#closed_walk_count), [`degree_distance`](#degree_distance), [`distance_characteristic_polynomial`](#distance_characteristic_polynomial), [`domination_number`](#domination_number), [`domination_polynomial`](#domination_polynomial), [`eccentricity`](#eccentricity), [`edge_cover_number`](#edge_cover_number), [`flow_polynomial`](#flow_polynomial), [`gutman_index`](#gutman_index), [`hosoya_index`](#hosoya_index), [`hyper_wiener_index`](#hyper_wiener_index), [`independent_domination_number`](#independent_domination_number), [`is_bipartite`](#is_bipartite), [`labeled_bicoloured_graph_count`](#labeled_bicoloured_graph_count), [`labeled_even_graph_count`](#labeled_even_graph_count), [`labeled_forest_count`](#labeled_forest_count), [`labeled_rooted_tree_count`](#labeled_rooted_tree_count), [`line_graph`](#line_graph), [`matching_number`](#matching_number), [`maximum_matching`](#maximum_matching), [`odd_girth`](#odd_girth), [`periphery`](#periphery), [`proper_colouring_count`](#proper_colouring_count), [`reliability_polynomial`](#reliability_polynomial), [`seidel_characteristic_polynomial`](#seidel_characteristic_polynomial), [`signless_laplacian_characteristic_polynomial`](#signless_laplacian_characteristic_polynomial), [`unlabeled_connected_graph_count`](#unlabeled_connected_graph_count), [`unlabeled_forest_count`](#unlabeled_forest_count), [`unlabeled_rooted_tree_count`](#unlabeled_rooted_tree_count), [`vertex_cover_number`](#vertex_cover_number), [`walk_count`](#walk_count)
- Building graphs: [`empty`](#empty), [`path`](#path), [`cycle`](#cycle), [`complete`](#complete), [`star`](#star), [`wheel`](#wheel), [`hypercube`](#hypercube), [`complete_bipartite`](#complete_bipartite), [`grid`](#grid), [`petersen`](#petersen), [`from_edges`](#from_edges)

A `Graph` is a frozen value with two fields. `n` is the number of vertices, an `int`. `adjacency` is a tuple of 32 `int` values. Bit j of item i is 1 when vertices i and j are joined.

### `adjacency_spectrum`

- **In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

- **Call:** `adjacency_spectrum(g: Graph) -> tuple[float, ...]`. The form `adjacency_spectrum_f32(g: Graph) -> tuple[float, ...]` uses 32-bit floats.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 1 to 32 vertices. |
- **Result:** `tuple[float, ...]`. The eigenvalues, from low to high. One `float` for each vertex.
- **Errors:**
  - `GraphInvariantsError`: the method does not settle after 64 sweeps. This does not happen for a valid graph that has at most 32 vertices.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print([round(x, 6) for x in gi.adjacency_spectrum(gi.cycle(4))])
```

```text
[-2.0, 0.0, 0.0, 2.0]
```

- **Method:** Cyclic Jacobi iteration.

### `laplacian_spectrum`

- **In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

- **Call:** `laplacian_spectrum(g: Graph) -> tuple[float, ...]`. The form `laplacian_spectrum_f32(g: Graph) -> tuple[float, ...]` uses 32-bit floats.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 1 to 32 vertices. |
- **Result:** `tuple[float, ...]`. The eigenvalues, from low to high. One `float` for each vertex.
- **Errors:**
  - `GraphInvariantsError`: the method does not settle after 64 sweeps. This does not happen for a valid graph that has at most 32 vertices.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print([round(x, 6) for x in gi.laplacian_spectrum(gi.path(3))])
```

```text
[0.0, 1.0, 3.0]
```

- **Method:** Cyclic Jacobi iteration.

### `signless_laplacian_spectrum`

- **In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

- **Call:** `signless_laplacian_spectrum(g: Graph) -> tuple[float, ...]`. The form `signless_laplacian_spectrum_f32(g: Graph) -> tuple[float, ...]` uses 32-bit floats.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 1 to 32 vertices. |
- **Result:** `tuple[float, ...]`. The eigenvalues, from low to high. One `float` for each vertex.
- **Errors:**
  - `GraphInvariantsError`: the method does not settle after 64 sweeps. This does not happen for a valid graph that has at most 32 vertices.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print([round(x, 6) for x in gi.signless_laplacian_spectrum(gi.cycle(4))])
```

```text
[-0.0, 2.0, 2.0, 4.0]
```

- **Method:** Cyclic Jacobi iteration.

### `normalized_laplacian_spectrum`

- **In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

- **Call:** `normalized_laplacian_spectrum(g: Graph) -> tuple[float, ...]`. The form `normalized_laplacian_spectrum_f32(g: Graph) -> tuple[float, ...]` uses 32-bit floats.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 1 to 32 vertices. |
- **Result:** `tuple[float, ...]`. The eigenvalues, from low to high. One `float` for each vertex.
- **Errors:**
  - `GraphInvariantsError`: the method does not settle after 64 sweeps. This does not happen for a valid graph that has at most 32 vertices.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print([round(x, 6) for x in gi.normalized_laplacian_spectrum(gi.complete(3))])
```

```text
[0.0, 1.5, 1.5]
```

- **Method:** Cyclic Jacobi iteration.

### `spanning_tree_count`

- **In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

- **Call:** `spanning_tree_count(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `int`. The number of spanning trees. A graph with no vertices gives 0.
- **Errors:**
  - `NoValueError` (also an `ArithmeticError`): the count is above the largest 128-bit whole number, for example for `complete(32)`. Use a smaller graph.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.spanning_tree_count(gi.complete(5)))
```

```text
125
```

- **Method:** Determinant of a reduced Laplacian matrix, with three prime moduli (the matrix-tree theorem).

### `characteristic_polynomial`

- **In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

- **Call:** `characteristic_polynomial(g: Graph) -> tuple[int, ...]`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `tuple[int, ...]`. A polynomial. The tuple holds the coefficients. The first item is the constant term. Each item is a Python `int`.
- **Errors:**
  - `NoValueError` (also an `ArithmeticError`): a coefficient is too big for a 128-bit whole number. The cause is the size of the graph. Use a smaller graph.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.characteristic_polynomial(gi.cycle(4)))
```

```text
(0, 0, -4, 0, 1)
```

- **Method:** Faddeev-LeVerrier recursion.

### `laplacian_characteristic_polynomial`

- **In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

- **Call:** `laplacian_characteristic_polynomial(g: Graph) -> tuple[int, ...]`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `tuple[int, ...]`. A polynomial. The tuple holds the coefficients. The first item is the constant term. Each item is a Python `int`.
- **Errors:**
  - `NoValueError` (also an `ArithmeticError`): a coefficient is too big for a 128-bit whole number. The cause is the size of the graph. Use a smaller graph.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.laplacian_characteristic_polynomial(gi.path(3)))
```

```text
(0, 3, -4, 1)
```

- **Method:** Faddeev-LeVerrier recursion.

### `chromatic_polynomial`

- **In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

- **Call:** `chromatic_polynomial(g: Graph) -> tuple[int, ...]`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `tuple[int, ...]`. A polynomial. The tuple holds the coefficients. The first item is the constant term. Each item is a Python `int`.
- **Errors:**
  - None for a valid `Graph`.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.chromatic_polynomial(gi.cycle(3)))
```

```text
(0, 2, -3, 1)
```

- **Method:** Deletion and contraction of edges.

### `chromatic_number`

- **In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

- **Call:** `chromatic_number(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `int`. The smallest number of colours. An empty graph with 0 vertices gives 0.
- **Errors:**
  - None for a valid `Graph`.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.chromatic_number(gi.petersen()))
```

```text
3
```

- **Method:** Search for the smallest number of colours that works.

### `tutte_polynomial`

- **In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

- **Call:** `tutte_polynomial(g: Graph) -> Tutte`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: at most 24 edges and 32 vertices. |
- **Result:** `Tutte`. A frozen object with three fields. `x_degree` is the largest power of x, a `int`. `y_degree` is the largest power of y, a `int`. `coefficients` is a tuple of rows: the item `coefficients[i][j]` is the coefficient of x to the power i and y to the power j.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the graph has more than 24 edges. Use a graph with at most 24 edges.
- **Example:**

```python
import pyrmathgraphinvariants as gi

t = gi.tutte_polynomial(gi.cycle(3))
print(t.x_degree, t.y_degree)
print(t.coefficients)
```

```text
2 1
((0, 1), (1, 0), (1, 0))
```

- **Method:** Deletion and contraction of edges.

### `matching_polynomial`

- **In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

- **Call:** `matching_polynomial(g: Graph) -> tuple[int, ...]`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `tuple[int, ...]`. A polynomial. The tuple holds the coefficients. The first item is the constant term. Each item is a Python `int`.
- **Errors:**
  - None for a valid `Graph`.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.matching_polynomial(gi.path(4)))
```

```text
(1, 0, -3, 0, 1)
```

- **Method:** Recursion on edges and vertices.

### `perfect_matching_count`

- **In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

- **Call:** `perfect_matching_count(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `int`. The number of perfect matchings. A perfect matching uses every vertex once.
- **Errors:**
  - None for a valid `Graph`.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.perfect_matching_count(gi.cycle(4)))
```

```text
2
```

- **Method:** Recursion on sets of vertices.

### `independence_polynomial`

- **In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

- **Call:** `independence_polynomial(g: Graph) -> tuple[int, ...]`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `tuple[int, ...]`. A polynomial. The tuple holds the coefficients. The first item is the constant term. Each item is a Python `int`.
- **Errors:**
  - None for a valid `Graph`.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.independence_polynomial(gi.cycle(4)))
```

```text
(1, 4, 2)
```

- **Method:** Recursion on vertices.

### `clique_polynomial`

- **In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

- **Call:** `clique_polynomial(g: Graph) -> tuple[int, ...]`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `tuple[int, ...]`. A polynomial. The tuple holds the coefficients. The first item is the constant term. Each item is a Python `int`.
- **Errors:**
  - None for a valid `Graph`.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.clique_polynomial(gi.complete(3)))
```

```text
(1, 3, 3, 1)
```

- **Method:** Recursion on vertices.

### `independence_number`

- **In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

- **Call:** `independence_number(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `int`. The size of the largest independent set.
- **Errors:**
  - None for a valid `Graph`.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.independence_number(gi.petersen()))
```

```text
4
```

- **Method:** Search over sets of vertices.

### `clique_number`

- **In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

- **Call:** `clique_number(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `int`. The size of the largest clique.
- **Errors:**
  - None for a valid `Graph`.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.clique_number(gi.complete(4)))
```

```text
4
```

- **Method:** Search over sets of vertices.

### `labeled_graph_count`

- **In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

- **Call:** `labeled_graph_count(n: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | vertices | The number of vertices. Limit: 0 to 16. |
- **Result:** `int`. A whole number of graphs or trees. Python `int`, exact.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above 16. Use `n` from 0 to 16.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.labeled_graph_count(4))
```

```text
64
```

- **Method:** The formula 2 to the power of n(n-1)/2.

### `connected_labeled_graph_count`

- **In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

- **Call:** `connected_labeled_graph_count(n: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | vertices | The number of vertices. Limit: 0 to 16. |
- **Result:** `int`. A whole number of graphs or trees. Python `int`, exact.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above 16. Use `n` from 0 to 16.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.connected_labeled_graph_count(4))
```

```text
38
```

- **Method:** A recurrence over the sizes of the pieces.

### `labeled_tree_count`

- **In plain words:** Tells you how many trees you can build on `n` named vertices.

- **Call:** `labeled_tree_count(n: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | vertices | The number of vertices. Limit: 0 to 28. |
- **Result:** `int`. A whole number of graphs or trees. Python `int`, exact.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above 28. Use `n` from 0 to 28.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.labeled_tree_count(5))
```

```text
125
```

- **Method:** Cayley's formula: n to the power of n-2.

### `unlabeled_graph_count`

- **In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

- **Call:** `unlabeled_graph_count(n: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | vertices | The number of vertices. Limit: 0 to 16. |
- **Result:** `int`. A whole number of graphs or trees. Python `int`, exact.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above 16. Use `n` from 0 to 16.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.unlabeled_graph_count(4))
```

```text
11
```

- **Method:** Counting by the cycle types of the renamings of vertices.

### `unlabeled_tree_count`

- **In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

- **Call:** `unlabeled_tree_count(n: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | vertices | The number of vertices. Limit: 0 to 84. |
- **Result:** `int`. A whole number of graphs or trees. Python `int`, exact.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above 84. Use `n` from 0 to 84.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.unlabeled_tree_count(6))
```

```text
6
```

- **Method:** Counting of rooted trees, then a correction for the root.

### `component_count`

- **In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

- **Call:** `component_count(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `int`. The number of separate pieces of the graph.
- **Errors:**
  - None for a valid `Graph`.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.component_count(gi.empty(3)))
```

```text
3
```

- **Method:** Search from each vertex that is not yet reached.

### `diameter`

- **In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

- **Call:** `diameter(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 1 to 32 vertices, connected. |
- **Result:** `int`. The longest shortest trip, as a number of edges.
- **Errors:**
  - `NoValueError` (also an `ArithmeticError`): the graph has no vertices, or it is not connected. Join the vertices, or use `component_count` first.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.diameter(gi.petersen()))
```

```text
2
```

- **Method:** Breadth-first search from each vertex.

### `radius`

- **In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

- **Call:** `radius(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 1 to 32 vertices, connected. |
- **Result:** `int`. The smallest, over all vertices, of the longest trip from that vertex. A number of edges.
- **Errors:**
  - `NoValueError` (also an `ArithmeticError`): the graph has no vertices, or it is not connected. Join the vertices, or use `component_count` first.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.radius(gi.path(5)))
```

```text
2
```

- **Method:** Breadth-first search from each vertex.

### `wiener_index`

- **In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

- **Call:** `wiener_index(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 1 to 32 vertices, connected. |
- **Result:** `int`. The sum of the shortest trips over all pairs of vertices. A number of edges.
- **Errors:**
  - `NoValueError` (also an `ArithmeticError`): the graph has no vertices, or it is not connected. Join the vertices, or use `component_count` first.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.wiener_index(gi.path(4)))
```

```text
10
```

- **Method:** Breadth-first search from each vertex.

### `girth`

- **In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

- **Call:** `girth(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `int`. The length of the shortest cycle, as a number of edges.
- **Errors:**
  - `NoValueError` (also an `ArithmeticError`): the graph has no cycle (for example a tree). Test with `component_count` and the edge count, or catch the error.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.girth(gi.petersen()))
```

```text
5
```

- **Method:** Breadth-first search from each vertex.

### `triangle_count`

- **In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

- **Call:** `triangle_count(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `int`. The number of triangles. A triangle is 3 vertices that are all joined.
- **Errors:**
  - None for a valid `Graph`.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.triangle_count(gi.complete(4)))
```

```text
4
```

- **Method:** Count of shared neighbours on each edge.

### `acyclic_orientation_count`

- **In plain words:** Counts the ways to give every edge a direction with no directed cycle. Use it to count consistent orderings.

- **Call:** `acyclic_orientation_count(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `int`. The number of acyclic orientations.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.acyclic_orientation_count(gi.cycle(4)))
```

```text
14
```

- **Method:** Evaluation of the chromatic polynomial at -1.

### `center`

- **In plain words:** Lists the vertices whose farthest vertex is as near as possible. Use it to place a hub.

- **Call:** `center(g: Graph) -> tuple[int, ...]`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 1 to 32 vertices, connected. |
- **Result:** `tuple[int, ...]`. The vertex numbers, in ascending order.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
  - `NoValueError` (also an `ArithmeticError`): the graph has no vertices, or it is not connected.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.center(gi.path(5)))
```

```text
(2,)
```

- **Method:** Breadth-first search from each vertex.

### `chromatic_index`

- **In plain words:** Gives the fewest colours that colour all edges so that edges at one vertex differ. Use it for scheduling.

- **Call:** `chromatic_index(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices, with at most 32 edges. |
- **Result:** `int`. The smallest number of edge colours.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.chromatic_index(gi.petersen()))
```

```text
4
```

- **Method:** Search for an edge colouring.

### `closed_walk_count`

- **In plain words:** Counts the walks of k steps that end where they start. Use it to study short loops.

- **Call:** `closed_walk_count(g: Graph, k: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
  | `k` | `int` | none | Limit: `k` is an integer from 0 to 4294967295. |
- **Result:** `int`. The number of closed walks of length `k`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.closed_walk_count(gi.cycle(4), 4))
```

```text
32
```

- **Method:** Trace of a power of the adjacency matrix.

### `degree_distance`

- **In plain words:** Adds, over all vertex pairs, the sum of the two degrees times the distance. Use it as a topological index.

- **Call:** `degree_distance(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 1 to 32 vertices, connected. |
- **Result:** `int`. The degree distance index.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
  - `NoValueError` (also an `ArithmeticError`): the graph has no vertices, or it is not connected.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.degree_distance(gi.path(4)))
```

```text
28
```

- **Method:** Breadth-first search from each vertex.

### `distance_characteristic_polynomial`

- **In plain words:** Gives the characteristic polynomial of the distance matrix. Use it to compare distance structures.

- **Call:** `distance_characteristic_polynomial(g: Graph) -> tuple[int, ...]`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices, connected. |
- **Result:** `tuple[int, ...]`. The coefficients, from the constant term up. The last one is 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
  - `NoValueError` (also an `ArithmeticError`): the graph is not connected.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.distance_characteristic_polynomial(gi.path(3)))
```

```text
(-4, -6, 0, 1)
```

- **Method:** Exact integer characteristic polynomial.

### `domination_number`

- **In plain words:** Gives the fewest vertices such that every vertex is in the set or next to it. Use it to place guards.

- **Call:** `domination_number(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `int`. The size of a smallest dominating set.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.domination_number(gi.cycle(6)))
```

```text
2
```

- **Method:** Exact search over vertex sets.

### `domination_polynomial`

- **In plain words:** Counts the dominating sets of each size. Use it to see how many guard sets exist.

- **Call:** `domination_polynomial(g: Graph) -> tuple[int, ...]`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `tuple[int, ...]`. The coefficient of x^k is the number of dominating sets of size k, from k = 0 up.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.domination_polynomial(gi.path(3)))
```

```text
(0, 1, 3, 1)
```

- **Method:** Exact search over vertex sets.

### `eccentricity`

- **In plain words:** Gives the distance from one vertex to the vertex farthest from it.

- **Call:** `eccentricity(g: Graph, v: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 1 to 32 vertices, connected. |
  | `v` | `int` | none | Limit: `v` is the vertex number, from 0. |
- **Result:** `int`. A number of edges.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
  - `NoValueError` (also an `ArithmeticError`): the graph is not connected.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.eccentricity(gi.path(5), 0))
```

```text
4
```

- **Method:** Breadth-first search from the vertex.

### `edge_cover_number`

- **In plain words:** Gives the fewest edges that touch every vertex. Use it for covering problems.

- **Call:** `edge_cover_number(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices, without isolated vertices. |
- **Result:** `int`. The size of a smallest edge cover.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
  - `NoValueError` (also an `ArithmeticError`): the graph has an isolated vertex.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.edge_cover_number(gi.path(5)))
```

```text
3
```

- **Method:** Gallai identity with the matching number.

### `flow_polynomial`

- **In plain words:** Gives the flow polynomial: the count of nowhere-zero flows by group size. Use it for flow questions.

- **Call:** `flow_polynomial(g: Graph) -> tuple[int, ...]`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `tuple[int, ...]`. The coefficients, from the constant term up.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.flow_polynomial(gi.cycle(3)))
```

```text
(-1, 1)
```

- **Method:** Evaluation of the Tutte polynomial.

### `gutman_index`

- **In plain words:** Adds, over all vertex pairs, the product of the two degrees times the distance. Use it as a topological index.

- **Call:** `gutman_index(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 1 to 32 vertices, connected. |
- **Result:** `int`. The Gutman index.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
  - `NoValueError` (also an `ArithmeticError`): the graph has no vertices, or it is not connected.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.gutman_index(gi.path(4)))
```

```text
19
```

- **Method:** Breadth-first search from each vertex.

### `hosoya_index`

- **In plain words:** Counts all matchings, including the empty one. Use it as a topological index.

- **Call:** `hosoya_index(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `int`. The number of matchings.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.hosoya_index(gi.path(4)))
```

```text
5
```

- **Method:** Sum of the coefficients of the matching polynomial.

### `hyper_wiener_index`

- **In plain words:** Gives the hyper-Wiener index: half the sum of d + d^2 over vertex pairs. Use it as a topological index.

- **Call:** `hyper_wiener_index(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 1 to 32 vertices, connected. |
- **Result:** `int`. The hyper-Wiener index.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
  - `NoValueError` (also an `ArithmeticError`): the graph has no vertices, or it is not connected.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.hyper_wiener_index(gi.path(4)))
```

```text
15
```

- **Method:** Breadth-first search from each vertex.

### `independent_domination_number`

- **In plain words:** Gives the fewest vertices of an independent set that also dominates the graph.

- **Call:** `independent_domination_number(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `int`. The size of a smallest independent dominating set.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.independent_domination_number(gi.cycle(6)))
```

```text
2
```

- **Method:** Exact search over vertex sets.

### `is_bipartite`

- **In plain words:** Tells you whether the graph has no odd cycle, that is, whether two colours are enough.

- **Call:** `is_bipartite(g: Graph) -> bool`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `bool`. `True` when the graph has no odd cycle.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.is_bipartite(gi.cycle(5)))
```

```text
False
```

- **Method:** Breadth-first two-colouring.

### `labeled_bicoloured_graph_count`

- **In plain words:** Counts the labelled graphs with n vertices that are given a proper two-colouring.

- **Call:** `labeled_bicoloured_graph_count(n: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | none | The size. Limit: `n` is an integer from 0. |
- **Result:** `int`. The count.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above the largest value that the function takes.
  - `OverflowError`: `n` is negative or does not fit the C integer.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.labeled_bicoloured_graph_count(3))
```

```text
26
```

- **Method:** Exact recurrence.

### `labeled_even_graph_count`

- **In plain words:** Counts the labelled graphs on n vertices in which every degree is even.

- **Call:** `labeled_even_graph_count(n: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | none | The size. Limit: `n` is an integer from 0. |
- **Result:** `int`. The count.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above the largest value that the function takes.
  - `OverflowError`: `n` is negative or does not fit the C integer.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.labeled_even_graph_count(4))
```

```text
8
```

- **Method:** Exact formula: 2 to the power (n-1)(n-2)/2.

### `labeled_forest_count`

- **In plain words:** Counts the labelled forests on n vertices.

- **Call:** `labeled_forest_count(n: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | none | The size. Limit: `n` is an integer from 0. |
- **Result:** `int`. The count.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above the largest value that the function takes.
  - `OverflowError`: `n` is negative or does not fit the C integer.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.labeled_forest_count(4))
```

```text
38
```

- **Method:** Exact recurrence.

### `labeled_rooted_tree_count`

- **In plain words:** Counts the labelled trees on n vertices with one vertex chosen as root.

- **Call:** `labeled_rooted_tree_count(n: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | none | The size. Limit: `n` is an integer from 0. |
- **Result:** `int`. The count: n to the power n-1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above the largest value that the function takes.
  - `OverflowError`: `n` is negative or does not fit the C integer.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.labeled_rooted_tree_count(4))
```

```text
64
```

- **Method:** Exact formula.

### `line_graph`

- **In plain words:** Builds the graph whose vertices are the edges of `g`; two are joined when the edges share a vertex.

- **Call:** `line_graph(g: Graph) -> Graph`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices, with at most 32 edges. |
- **Result:** `Graph`. The line graph. Its vertices are the edges of `g` in lexicographic order.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

h = gi.line_graph(gi.path(4))
print(h.n, h.adjacency[:3])
```

```text
3 (2, 5, 2)
```

- **Method:** Direct construction.

### `matching_number`

- **In plain words:** Gives the size of a largest set of edges that share no vertex.

- **Call:** `matching_number(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `int`. The size of a maximum matching.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.matching_number(gi.petersen()))
```

```text
5
```

- **Method:** Augmenting paths.

### `maximum_matching`

- **In plain words:** Gives one largest set of edges that share no vertex.

- **Call:** `maximum_matching(g: Graph) -> tuple[tuple[int, int], ...]`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `tuple[tuple[int, int], ...]`. The edges of one maximum matching, as pairs (u, v).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.maximum_matching(gi.path(4)))
```

```text
((0, 1), (2, 3))
```

- **Method:** Augmenting paths.

### `odd_girth`

- **In plain words:** Gives the length of the shortest odd cycle.

- **Call:** `odd_girth(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `int`. The length of the shortest odd cycle, as a number of edges.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
  - `NoValueError` (also an `ArithmeticError`): the graph has no odd cycle (it is bipartite).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.odd_girth(gi.petersen()))
```

```text
5
```

- **Method:** Breadth-first search from each vertex.

### `periphery`

- **In plain words:** Lists the vertices whose farthest vertex is as far as possible.

- **Call:** `periphery(g: Graph) -> tuple[int, ...]`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 1 to 32 vertices, connected. |
- **Result:** `tuple[int, ...]`. The vertex numbers, in ascending order.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
  - `NoValueError` (also an `ArithmeticError`): the graph has no vertices, or it is not connected.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.periphery(gi.path(5)))
```

```text
(0, 4)
```

- **Method:** Breadth-first search from each vertex.

### `proper_colouring_count`

- **In plain words:** Counts the ways to colour the vertices with k colours so that joined vertices differ.

- **Call:** `proper_colouring_count(g: Graph, k: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
  | `k` | `int` | none | Limit: `k` is an integer from 0 to 4294967295. |
- **Result:** `int`. The number of proper colourings.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.proper_colouring_count(gi.cycle(4), 3))
```

```text
18
```

- **Method:** Evaluation of the chromatic polynomial.

### `reliability_polynomial`

- **In plain words:** Gives the chance that the graph stays connected when each edge works with probability p, as a polynomial in p.

- **Call:** `reliability_polynomial(g: Graph) -> tuple[int, ...]`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `tuple[int, ...]`. The coefficients, from the constant term up.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.reliability_polynomial(gi.cycle(3)))
```

```text
(0, 0, 3, -2)
```

- **Method:** Evaluation of the Tutte polynomial.

### `seidel_characteristic_polynomial`

- **In plain words:** Gives the characteristic polynomial of the Seidel matrix (-1 for an edge, +1 for a non-edge).

- **Call:** `seidel_characteristic_polynomial(g: Graph) -> tuple[int, ...]`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `tuple[int, ...]`. The coefficients, from the constant term up. The last one is 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.seidel_characteristic_polynomial(gi.cycle(4)))
```

```text
(-3, -8, -6, 0, 1)
```

- **Method:** Exact integer characteristic polynomial.

### `signless_laplacian_characteristic_polynomial`

- **In plain words:** Gives the characteristic polynomial of the signless Laplacian matrix.

- **Call:** `signless_laplacian_characteristic_polynomial(g: Graph) -> tuple[int, ...]`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `tuple[int, ...]`. The coefficients, from the constant term up. The last one is 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.signless_laplacian_characteristic_polynomial(gi.path(3)))
```

```text
(0, 3, -4, 1)
```

- **Method:** Exact integer characteristic polynomial.

### `unlabeled_connected_graph_count`

- **In plain words:** Counts the connected graphs on n vertices, up to renaming of the vertices.

- **Call:** `unlabeled_connected_graph_count(n: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | none | The size. Limit: `n` is an integer from 0. |
- **Result:** `int`. The count.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above the largest value that the function takes.
  - `OverflowError`: `n` is negative or does not fit the C integer.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.unlabeled_connected_graph_count(4))
```

```text
6
```

- **Method:** Table of exact counts.

### `unlabeled_forest_count`

- **In plain words:** Counts the forests on n vertices, up to renaming of the vertices.

- **Call:** `unlabeled_forest_count(n: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | none | The size. Limit: `n` is an integer from 0. |
- **Result:** `int`. The count.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above the largest value that the function takes.
  - `OverflowError`: `n` is negative or does not fit the C integer.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.unlabeled_forest_count(5))
```

```text
10
```

- **Method:** Table of exact counts.

### `unlabeled_rooted_tree_count`

- **In plain words:** Counts the rooted trees on n vertices, up to renaming of the vertices.

- **Call:** `unlabeled_rooted_tree_count(n: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | none | The size. Limit: `n` is an integer from 0. |
- **Result:** `int`. The count.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above the largest value that the function takes.
  - `OverflowError`: `n` is negative or does not fit the C integer.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.unlabeled_rooted_tree_count(5))
```

```text
9
```

- **Method:** Table of exact counts.

### `vertex_cover_number`

- **In plain words:** Gives the fewest vertices that touch every edge.

- **Call:** `vertex_cover_number(g: Graph) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
- **Result:** `int`. The size of a smallest vertex cover.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.vertex_cover_number(gi.petersen()))
```

```text
6
```

- **Method:** Gallai identity with the independence number.

### `walk_count`

- **In plain words:** Counts the walks of k steps. Use it to study how paths grow.

- **Call:** `walk_count(g: Graph, k: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `g` | `Graph` | none | The graph to measure. Limit: 0 to 32 vertices. |
  | `k` | `int` | none | Limit: `k` is an integer from 0 to 4294967295. |
- **Result:** `int`. The number of walks of length `k`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a graph has more than 32 vertices, a vertex number is out of range, or the line graph would have more than 32 vertices (for `line_graph` and `chromatic_index`).
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.walk_count(gi.path(3), 2))
```

```text
6
```

- **Method:** Power of the adjacency matrix.

### `empty`

- **In plain words:** Makes a graph with `n` vertices and no edge. Use it as a start, then add edges.

- **Call:** `empty(n: int) -> Graph`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | vertices | The number of vertices. Limit: 0 to 32. |
- **Result:** `Graph`. A `Graph`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above 32. Use `n` from 0 to 32.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.empty(3))
```

```text
Graph(n=3, adjacency=(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0))
```

- **Method:** Checks `n`, then fills a fixed table with no edge.

### `path`

- **In plain words:** Makes a path: the vertices 0 to n-1 in a line. Each vertex joins the next one.

- **Call:** `path(n: int) -> Graph`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | vertices | The number of vertices. Limit: 0 to 32. |
- **Result:** `Graph`. A `Graph`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above 32. Use a smaller `n`.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.path(3).adjacency[:3])
```

```text
(2, 5, 2)
```

- **Method:** Sets the edge (i, i+1) for each i.

### `cycle`

- **In plain words:** Makes a cycle: a path whose last vertex joins the first one.

- **Call:** `cycle(n: int) -> Graph`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | vertices | The number of vertices. Limit: 3 to 32. |
- **Result:** `Graph`. A `Graph`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is below 3 or above 32. Use `n` from 3 to 32.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.cycle(4).adjacency[:4])
```

```text
(10, 5, 10, 5)
```

- **Method:** A path plus the edge from the last vertex to the first.

### `complete`

- **In plain words:** Makes a graph in which each vertex joins each other vertex.

- **Call:** `complete(n: int) -> Graph`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | vertices | The number of vertices. Limit: 0 to 32. |
- **Result:** `Graph`. A `Graph`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above 32. Use a smaller `n`.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.complete(3).adjacency[:3])
```

```text
(6, 5, 3)
```

- **Method:** Sets every edge.

### `star`

- **In plain words:** Makes a star: vertex 0 joins each other vertex, and no other edge exists.

- **Call:** `star(n: int) -> Graph`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | vertices | The number of vertices, with one centre. Limit: 1 to 32. |
- **Result:** `Graph`. A `Graph`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is 0 or above 32. Use `n` from 1 to 32.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.star(4).adjacency[:4])
```

```text
(14, 1, 1, 1)
```

- **Method:** Joins vertex 0 to each other vertex.

### `wheel`

- **In plain words:** Makes a wheel: a cycle of n-1 vertices and one centre that joins all of them.

- **Call:** `wheel(n: int) -> Graph`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | vertices | The number of vertices, with one centre. Limit: 4 to 32. |
- **Result:** `Graph`. A `Graph`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is below 4 or above 32. Use `n` from 4 to 32.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.wheel(4).adjacency[:4])
```

```text
(14, 13, 11, 7)
```

- **Method:** A cycle on n-1 vertices plus a centre that joins all of them.

### `hypercube`

- **In plain words:** Makes a hypercube: the vertices are the numbers 0 to 2^d - 1, and two vertices join when their binary forms differ in one bit.

- **Call:** `hypercube(d: int) -> Graph`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | `int` | dimensions | The number of dimensions. The graph has 2 to the power d vertices. Limit: 0 to 5. |
- **Result:** `Graph`. A `Graph`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is above 5. Use `d` from 0 to 5.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.hypercube(2).n)
```

```text
4
```

- **Method:** Joins two numbers that differ in one bit.

### `complete_bipartite`

- **In plain words:** Makes two groups of vertices, a and b in size. Each vertex of one group joins each vertex of the other group.

- **Call:** `complete_bipartite(a: int, b: int) -> Graph`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `a` | `int` | vertices | The size of the first group. |
  | `b` | `int` | vertices | The size of the second group. Limit: a + b is at most 32. |
- **Result:** `Graph`. A `Graph`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `a` + `b` is above 32. Use smaller groups.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.complete_bipartite(2, 3).n)
```

```text
5
```

- **Method:** Joins each vertex of group a to each vertex of group b.

### `grid`

- **In plain words:** Makes a grid of r rows and c columns. Each vertex joins its neighbours to the left, right, above and below.

- **Call:** `grid(r: int, c: int) -> Graph`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `r` | `int` | rows | The number of rows. |
  | `c` | `int` | columns | The number of columns. Limit: r times c is at most 32. |
- **Result:** `Graph`. A `Graph`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `r` times `c` is above 32. Use a smaller grid.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.grid(2, 3).n)
```

```text
6
```

- **Method:** Joins each cell to the cell on its right and the cell below it.

### `petersen`

- **In plain words:** Makes the Petersen graph, a well known graph with 10 vertices and 15 edges.

- **Call:** `petersen() -> Graph`
- **Inputs:**

  None. The function takes no argument.
- **Result:** `Graph`. The Petersen graph: 10 vertices, 15 edges.
- **Errors:**
  - None.
- **Example:**

```python
import pyrmathgraphinvariants as gi

print(gi.petersen().n)
```

```text
10
```

- **Method:** A fixed table of 15 edges.

### `from_edges`

- **In plain words:** Makes a graph from a list of pairs of vertices. Use it to enter your own network.

- **Call:** `from_edges(n: int, edges: Sequence[tuple[int, int]]) -> Graph`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | vertices | The number of vertices. Limit: 0 to 32. |
  | `edges` | `Sequence[tuple[int, int]]` | vertex numbers | The pairs of vertices to join. Each number is from 0 to n - 1. |
- **Result:** `Graph`. A `Graph`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is above 32, a vertex number is `n` or more, or a pair joins a vertex to itself. Correct the pair that the `reason` names.
- **Example:**

```python
import pyrmathgraphinvariants as gi

g = gi.from_edges(4, [(0, 1), (1, 2), (2, 3)])
print(gi.diameter(g))
```

```text
3
```

- **Method:** Checks each pair, then sets the edge in a fixed table.

## Errors

All errors of the core are subclasses of `GraphInvariantsError`.

- `InvalidInputError` is also a `ValueError`. An argument is wrong or out of range.
- `NoValueError` is also an `ArithmeticError`. The value does not exist, or it is too big.
- `NullPointerError` means that a required pointer is null. You do not see it in normal use.
- Python can also raise `TypeError`, `ValueError` or `OverflowError` before the core runs, for example for a negative number or a text instead of a number.

Each error has these attributes:

- `kind_name`: the kind as text, for example `"invalid_input"` or `"no_value"`.
- `field`: the name of the argument that caused the error.
- `reason`: a sentence that says what is wrong.
- `code`, `kind` and `position`: numbers for the core status.
- `expected`, `found`, `index`, `expected_value` and `found_value`: extra numbers, or `None` when the core gives none.

```python
import pyrmathgraphinvariants as gi

try:
    gi.cycle(2)
except gi.InvalidInputError as error:
    print(error.kind_name, error.field, error.reason)
except gi.NoValueError as error:
    print("no value:", error.reason)
```

```text
invalid_input n a cycle needs at least 3 vertices
```

For more detail, read [the Python document](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/python.md).

## Number types

- Every exact value is a Python `int`. This is also true for a 128-bit result or a signed polynomial coefficient.
- A polynomial is a tuple of `int` values. The first item is the constant term.
- `Graph` and `Tutte` are frozen values: you cannot change them.
- A spectrum is a tuple of Python `float` values in ascending order. The `_f32` forms compute with 32-bit floats and give Python floats.

## Accuracy

The checks compare each result with a separate exact reference program.
There are 903 exact checks: 856 equal results and 47 expected errors.
Spectra have 424 checks for the two precisions.
Each spectrum check must keep the eigenvalue error within k times epsilon times max(1, the largest absolute eigenvalue).
Epsilon is the smallest step of the float type.
The largest measured normalized error is 5.971, and the largest k is 64.
These numbers come from the test set. They are not error guarantees for every graph.
Read [the validation report](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/validation-report.json) for the details.

## Release notes

Newest first. Only changes that a Python user can see are here.

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-11)

- All the invariant functions of the Rust crate, called from Python.
- Exact results are Python integers. Spectra are Python floats.
- It uses the standard library only.

The full list is in [the changelog](https://github.com/ricemath/ricemath-graph-invariants/blob/main/CHANGELOG.md).

## Help

To ask a question or report a fault, open an issue at [the issues page](https://github.com/ricemath/ricemath-graph-invariants/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
