# ricemath-graph-invariants, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. Roads and towns, computers and cables, or people and friendships are all graphs. The library counts and measures things in a graph. Engineers, scientists and students use it. Most answers are exact whole numbers, with no rounding.

In Excel you use the library as worksheet formulas. Every formula name starts with `GRAPHINV.`, for example `=GRAPHINV.SPANNING_TREE_COUNT(g)`.

## Install

Nothing is in a package registry or in the Office store for this language. Build from a checkout of the repository. Two routes give the same formulas:

- **Office add-in** (this page). It works in Excel on the web, on Mac and on Windows. It runs the library as WebAssembly, and a small web server on your computer sends it to Excel. Choose it when you use Mac or Excel on the web, or when you want to try the formulas.
- **XLL** (a native file for Windows). It works in 64-bit Excel for Windows only, and needs no web server. Choose it for large sheets on Windows. The install steps are on the [XLL page](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel-xll.md).

Load only one route at a time, or the formula names clash.

Build the Office add-in from the repository root. You need Rust with the `wasm32-unknown-unknown` target and Node:

```sh
rustup target add wasm32-unknown-unknown
cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-graph-invariants-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_graph_invariants_wasm.wasm target/wasm/
node excel/tools/addin.mjs build target/excel/dist
```

Serve `target/excel/dist` over HTTPS on `localhost:3000` with a certificate that your browser and Excel trust. In Excel, choose **Insert > Add-ins > Upload My Add-in** and select `target/excel/dist/manifest.xml`. Your Excel host and your organisation can limit this step.

**Supported:** Excel with custom functions and a shared runtime (Microsoft 365). **Import:** there is none. The formulas appear in the cell after the add-in loads.

## Quick start

In the examples, `g` is the path graph with 3 vertices, and `empty` is the graph with no vertex. Each line shows the formula, then `|`, then the cell value.

**A result.** Type this formula in a cell. A count needs only a number:

```text
=GRAPHINV.LABELED_TREE_COUNT(10) | 100000000
```

**An error.** The diameter of a graph with no vertex has no value. The cell shows `#NUM!`, and the hover text gives the cause:

```text
=GRAPHINV.DIAMETER(empty) | #NUM!: the graph has no vertices
```

**A graph input.** In the Office add-in, a graph argument is a graph object from the WebAssembly wrapper, not a cell range yet. In the XLL, a graph argument is a square range of 0 and 1 that holds the adjacency matrix. See the [XLL page](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel-xll.md).

## Functions

Each name links to its section. Excel has double precision only: there is no single-precision formula.

- [`ACYCLIC_ORIENTATION_COUNT`](#acyclic_orientation_count)
- [`ADJACENCY_SPECTRUM`](#adjacency_spectrum)
- [`CENTER`](#center)
- [`CHARACTERISTIC_POLYNOMIAL`](#characteristic_polynomial)
- [`CHROMATIC_INDEX`](#chromatic_index)
- [`CHROMATIC_NUMBER`](#chromatic_number)
- [`CHROMATIC_POLYNOMIAL`](#chromatic_polynomial)
- [`CLIQUE_NUMBER`](#clique_number)
- [`CLIQUE_POLYNOMIAL`](#clique_polynomial)
- [`CLOSED_WALK_COUNT`](#closed_walk_count)
- [`COMPONENT_COUNT`](#component_count)
- [`CONNECTED_LABELED_GRAPH_COUNT`](#connected_labeled_graph_count)
- [`DEGREE_DISTANCE`](#degree_distance)
- [`DIAMETER`](#diameter)
- [`DISTANCE_CHARACTERISTIC_POLYNOMIAL`](#distance_characteristic_polynomial)
- [`DOMINATION_NUMBER`](#domination_number)
- [`DOMINATION_POLYNOMIAL`](#domination_polynomial)
- [`ECCENTRICITY`](#eccentricity)
- [`EDGE_COVER_NUMBER`](#edge_cover_number)
- [`FLOW_POLYNOMIAL`](#flow_polynomial)
- [`GIRTH`](#girth)
- [`GUTMAN_INDEX`](#gutman_index)
- [`HOSOYA_INDEX`](#hosoya_index)
- [`HYPER_WIENER_INDEX`](#hyper_wiener_index)
- [`INDEPENDENCE_NUMBER`](#independence_number)
- [`INDEPENDENCE_POLYNOMIAL`](#independence_polynomial)
- [`INDEPENDENT_DOMINATION_NUMBER`](#independent_domination_number)
- [`IS_BIPARTITE`](#is_bipartite)
- [`LABELED_BICOLOURED_GRAPH_COUNT`](#labeled_bicoloured_graph_count)
- [`LABELED_EVEN_GRAPH_COUNT`](#labeled_even_graph_count)
- [`LABELED_FOREST_COUNT`](#labeled_forest_count)
- [`LABELED_GRAPH_COUNT`](#labeled_graph_count)
- [`LABELED_ROOTED_TREE_COUNT`](#labeled_rooted_tree_count)
- [`LABELED_TREE_COUNT`](#labeled_tree_count)
- [`LAPLACIAN_CHARACTERISTIC_POLYNOMIAL`](#laplacian_characteristic_polynomial)
- [`LAPLACIAN_SPECTRUM`](#laplacian_spectrum)
- [`LINE_GRAPH`](#line_graph)
- [`MATCHING_NUMBER`](#matching_number)
- [`MATCHING_POLYNOMIAL`](#matching_polynomial)
- [`MAXIMUM_MATCHING`](#maximum_matching)
- [`NORMALIZED_LAPLACIAN_SPECTRUM`](#normalized_laplacian_spectrum)
- [`ODD_GIRTH`](#odd_girth)
- [`PERFECT_MATCHING_COUNT`](#perfect_matching_count)
- [`PERIPHERY`](#periphery)
- [`PROPER_COLOURING_COUNT`](#proper_colouring_count)
- [`RADIUS`](#radius)
- [`RELIABILITY_POLYNOMIAL`](#reliability_polynomial)
- [`SEIDEL_CHARACTERISTIC_POLYNOMIAL`](#seidel_characteristic_polynomial)
- [`SIGNLESS_LAPLACIAN_CHARACTERISTIC_POLYNOMIAL`](#signless_laplacian_characteristic_polynomial)
- [`SIGNLESS_LAPLACIAN_SPECTRUM`](#signless_laplacian_spectrum)
- [`SPANNING_TREE_COUNT`](#spanning_tree_count)
- [`TRIANGLE_COUNT`](#triangle_count)
- [`TUTTE_POLYNOMIAL`](#tutte_polynomial)
- [`UNLABELED_CONNECTED_GRAPH_COUNT`](#unlabeled_connected_graph_count)
- [`UNLABELED_FOREST_COUNT`](#unlabeled_forest_count)
- [`UNLABELED_GRAPH_COUNT`](#unlabeled_graph_count)
- [`UNLABELED_ROOTED_TREE_COUNT`](#unlabeled_rooted_tree_count)
- [`UNLABELED_TREE_COUNT`](#unlabeled_tree_count)
- [`VERTEX_COVER_NUMBER`](#vertex_cover_number)
- [`WALK_COUNT`](#walk_count)
- [`WIENER_INDEX`](#wiener_index)

### `ACYCLIC_ORIENTATION_COUNT`

**In plain words:** Counts the ways to give a direction to each edge so that no directed cycle exists.

**Call:** `GRAPHINV.ACYCLIC_ORIENTATION_COUNT(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.ACYCLIC_ORIENTATION_COUNT(g) | 4
```

**Method:** Evaluates the chromatic polynomial at -1, with its sign set by the number of vertices.

### `ADJACENCY_SPECTRUM`

**In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

**Call:** `GRAPHINV.ADJACENCY_SPECTRUM(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless eigenvalues in ascending order as a column.

**Errors:** `#NUM!` when `out` is too short, or the method does not settle after 64 sweeps. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.ADJACENCY_SPECTRUM(g) | -1.41421356237; 8.60651550138e-17; 1.41421356237
```

**Method:** Cyclic Jacobi iteration.

### `CENTER`

**In plain words:** Gives the set of vertices with the smallest eccentricity, as a bit set: bit v is 1 when vertex v is in the set.

**Call:** `GRAPHINV.CENTER(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** Dimensionless u32 bitmask of central vertices.

**Errors:** `#NUM!` when the graph has no vertex, or it is not connected. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.CENTER(g) | 2
```

**Method:** Compares the eccentricity of each vertex.

### `CHARACTERISTIC_POLYNOMIAL`

**In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

**Call:** `GRAPHINV.CHARACTERISTIC_POLYNOMIAL(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless integer coefficients from x^0 upward, as a column; large integers are digit text.

**Errors:** `#NUM!` when a middle number is too big for a 128-bit whole number. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.CHARACTERISTIC_POLYNOMIAL(g) | 0; -2; 0; 1
```

**Method:** Faddeev-LeVerrier recursion.

### `CHROMATIC_INDEX`

**In plain words:** Gives the smallest number of colours for the edges, so that two edges at the same vertex have different colours.

**Call:** `GRAPHINV.CHROMATIC_INDEX(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, at most 32 edges |

**Result:** Number of colours.

**Errors:** `#NUM!` when the graph has more than 32 edges. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.CHROMATIC_INDEX(g) | 2
```

**Method:** Colours the edges of the line graph with the chromatic-number method.

### `CHROMATIC_NUMBER`

**In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

**Call:** `GRAPHINV.CHROMATIC_NUMBER(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Number of colours.

**Errors:** `#NUM!` when it never fails for a valid graph. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.CHROMATIC_NUMBER(g) | 2
```

**Method:** Search for the smallest number of colours that works.

### `CHROMATIC_POLYNOMIAL`

**In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

**Call:** `GRAPHINV.CHROMATIC_POLYNOMIAL(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.

**Errors:** `#NUM!` when it never fails for a valid graph. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.CHROMATIC_POLYNOMIAL(g) | 0; 1; -2; 1
```

**Method:** Deletion and contraction of edges.

### `CLIQUE_NUMBER`

**In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

**Call:** `GRAPHINV.CLIQUE_NUMBER(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Number of vertices.

**Errors:** `#NUM!` when it never fails for a valid graph. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.CLIQUE_NUMBER(g) | 2
```

**Method:** Search over sets of vertices.

### `CLIQUE_POLYNOMIAL`

**In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

**Call:** `GRAPHINV.CLIQUE_POLYNOMIAL(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.

**Errors:** `#NUM!` when it never fails for a valid graph. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.CLIQUE_POLYNOMIAL(g) | 1; 3; 2
```

**Method:** Recursion on vertices.

### `CLOSED_WALK_COUNT`

**In plain words:** Counts the walks of `k` steps that end at the vertex where they started.

**Call:** `GRAPHINV.CLOSED_WALK_COUNT(g, k)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |
| `k` | number, whole | edges | Walk length in edges | integer 0 to 128 |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Or `k` is above 128. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.CLOSED_WALK_COUNT(g, 3) | 0
```

**Method:** Trace of the k-th power of the adjacency matrix.

### `COMPONENT_COUNT`

**In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

**Call:** `GRAPHINV.COMPONENT_COUNT(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Number of connected components.

**Errors:** `#NUM!` when it never fails for a valid graph. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.COMPONENT_COUNT(g) | 1
```

**Method:** Search from each vertex that is not yet reached.

### `CONNECTED_LABELED_GRAPH_COUNT`

**In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

**Call:** `GRAPHINV.CONNECTED_LABELED_GRAPH_COUNT(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, whole | vertices | Vertex count | integer 0 to 16 |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when `n` is above 16. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.CONNECTED_LABELED_GRAPH_COUNT(6) | 26704
```

**Method:** A recurrence over the sizes of the pieces.

### `DEGREE_DISTANCE`

**In plain words:** Gives the sum, over all pairs of vertices, of the distance times the sum of the two degrees.

**Call:** `GRAPHINV.DEGREE_DISTANCE(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** Dimensionless exact count or sum; large integers are digit text.

**Errors:** `#NUM!` when the graph is empty or not connected, or the result does not fit in 64 bits. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.DEGREE_DISTANCE(g) | 10
```

**Method:** Sum over the pairs of d(u,v) (deg u + deg v).

### `DIAMETER`

**In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

**Call:** `GRAPHINV.DIAMETER(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** Maximum shortest-path distance in edges.

**Errors:** `#NUM!` when the graph has no vertices, or the graph is not connected. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.DIAMETER(g) | 2
```

**Method:** Breadth-first search from each vertex.

### `DISTANCE_CHARACTERISTIC_POLYNOMIAL`

**In plain words:** Gives the characteristic polynomial of the distance matrix. This matrix holds the shortest path length between each two vertices.

**Call:** `GRAPHINV.DISTANCE_CHARACTERISTIC_POLYNOMIAL(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, connected |

**Result:** Dimensionless integer coefficients from x^0 upward, as a column; large integers are digit text.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Or the graph is not connected. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.DISTANCE_CHARACTERISTIC_POLYNOMIAL(g) | -4; -6; 0; 1
```

**Method:** Exact integer polynomial det(xI - D), with D the distance matrix.

### `DOMINATION_NUMBER`

**In plain words:** Gives the size of the smallest set of vertices such that each vertex is in the set or next to it.

**Call:** `GRAPHINV.DOMINATION_NUMBER(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 24 vertices |

**Result:** Number of vertices.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.DOMINATION_NUMBER(g) | 1
```

**Method:** The lowest power of the domination polynomial with a coefficient above 0.

### `DOMINATION_POLYNOMIAL`

**In plain words:** Gives the polynomial whose coefficient of x to the power k is the number of sets of k vertices such that each vertex is in the set or next to it.

**Call:** `GRAPHINV.DOMINATION_POLYNOMIAL(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 24 vertices |

**Result:** Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.DOMINATION_POLYNOMIAL(g) | 0; 1; 3; 1
```

**Method:** Counts the dominating sets of each size over all vertex sets.

### `ECCENTRICITY`

**In plain words:** Gives, for one vertex, the length of the longest shortest path to any other vertex.

**Call:** `GRAPHINV.ECCENTRICITY(g, v)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, connected |
| `v` | number, whole | none | Vertex index | integer 0 to g.n - 1 |

**Result:** Greatest distance from v in edges.

**Errors:** `#NUM!` when `v` is not a vertex of the graph, or the graph is not connected. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.ECCENTRICITY(g, 0) | 2
```

**Method:** Breadth-first search from the vertex.

### `EDGE_COVER_NUMBER`

**In plain words:** Gives the size of the smallest set of edges that touches every vertex.

**Call:** `GRAPHINV.EDGE_COVER_NUMBER(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, with no isolated vertices |

**Result:** Number of covering edges.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Or a vertex has no edge. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.EDGE_COVER_NUMBER(g) | 2
```

**Method:** The number of vertices minus the matching number.

### `FLOW_POLYNOMIAL`

**In plain words:** Gives the polynomial that counts the nowhere-zero flows of the graph.

**Call:** `GRAPHINV.FLOW_POLYNOMIAL(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, at most 24 edges |

**Result:** Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.

**Errors:** `#NUM!` when the graph has more than 24 edges. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.FLOW_POLYNOMIAL(g) | 0
```

**Method:** Evaluates the Tutte polynomial with a sign and a power of x.

### `GIRTH`

**In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

**Call:** `GRAPHINV.GIRTH(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, containing a cycle |

**Result:** Shortest cycle length in edges.

**Errors:** `#NUM!` when the graph has no cycle. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.GIRTH(g) | #NUM!: the graph has no cycle
```

**Method:** Breadth-first search from each vertex.

### `GUTMAN_INDEX`

**In plain words:** Gives the sum, over all pairs of vertices, of the distance times the product of the two degrees.

**Call:** `GRAPHINV.GUTMAN_INDEX(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** Dimensionless exact count or sum; large integers are digit text.

**Errors:** `#NUM!` when the graph is empty or not connected, or the result does not fit in 64 bits. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.GUTMAN_INDEX(g) | 6
```

**Method:** Sum over the pairs of d(u,v) deg u deg v.

### `HOSOYA_INDEX`

**In plain words:** Gives the number of matchings of the graph, with the empty matching included.

**Call:** `GRAPHINV.HOSOYA_INDEX(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless exact count or sum; large integers are digit text.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.HOSOYA_INDEX(g) | 3
```

**Method:** Sum of the matching counts over all sizes.

### `HYPER_WIENER_INDEX`

**In plain words:** Gives a distance sum: half the sum, over all pairs of vertices, of the distance plus the distance squared.

**Call:** `GRAPHINV.HYPER_WIENER_INDEX(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** Dimensionless exact count or sum; large integers are digit text.

**Errors:** `#NUM!` when the graph is empty or not connected, or the result does not fit in 64 bits. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.HYPER_WIENER_INDEX(g) | 5
```

**Method:** Sum over the pairs of (d + d squared) / 2.

### `INDEPENDENCE_NUMBER`

**In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

**Call:** `GRAPHINV.INDEPENDENCE_NUMBER(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Number of vertices.

**Errors:** `#NUM!` when it never fails for a valid graph. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.INDEPENDENCE_NUMBER(g) | 2
```

**Method:** Search over sets of vertices.

### `INDEPENDENCE_POLYNOMIAL`

**In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

**Call:** `GRAPHINV.INDEPENDENCE_POLYNOMIAL(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.

**Errors:** `#NUM!` when it never fails for a valid graph. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.INDEPENDENCE_POLYNOMIAL(g) | 1; 3; 1
```

**Method:** Recursion on vertices.

### `INDEPENDENT_DOMINATION_NUMBER`

**In plain words:** Gives the size of the smallest set of vertices that has no edge inside it and that touches each other vertex.

**Call:** `GRAPHINV.INDEPENDENT_DOMINATION_NUMBER(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Number of vertices.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.INDEPENDENT_DOMINATION_NUMBER(g) | 1
```

**Method:** Searches the independent sets that dominate, and keeps the smallest.

### `IS_BIPARTITE`

**In plain words:** Tells if the vertices can be split into two groups with no edge inside a group.

**Call:** `GRAPHINV.IS_BIPARTITE(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** TRUE if bipartite, otherwise FALSE.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.IS_BIPARTITE(g) | true
```

**Method:** Two-colours the graph by breadth-first search.

### `LABELED_BICOLOURED_GRAPH_COUNT`

**In plain words:** Counts the graphs on `n` numbered vertices whose vertices can be split into two groups with no edge inside a group.

**Call:** `GRAPHINV.LABELED_BICOLOURED_GRAPH_COUNT(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, whole | vertices | Vertex count | integer 0 to 20 |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when `n` is too large, or the exact result does not fit in 128 bits. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.LABELED_BICOLOURED_GRAPH_COUNT(6) | 18306
```

**Method:** Sums over the group sizes with a binomial factor and a power of 2.

### `LABELED_EVEN_GRAPH_COUNT`

**In plain words:** Counts the graphs on `n` numbered vertices in which each vertex has an even degree.

**Call:** `GRAPHINV.LABELED_EVEN_GRAPH_COUNT(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, whole | vertices | Vertex count | integer 0 to 17 |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when `n` is too large, or the exact result does not fit in 128 bits. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.LABELED_EVEN_GRAPH_COUNT(6) | 1024
```

**Method:** The formula 2 to the power (n minus 1)(n minus 2)/2.

### `LABELED_FOREST_COUNT`

**In plain words:** Counts the forests on `n` numbered vertices. A forest is a graph with no cycle.

**Call:** `GRAPHINV.LABELED_FOREST_COUNT(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, whole | vertices | Vertex count | integer 0 to 28 |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when `n` is too large, or the exact result does not fit in 128 bits. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.LABELED_FOREST_COUNT(6) | 2932
```

**Method:** Sums over the size of the part that holds vertex 1, with the tree counts.

### `LABELED_GRAPH_COUNT`

**In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

**Call:** `GRAPHINV.LABELED_GRAPH_COUNT(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, whole | vertices | Vertex count | integer 0 to 16 |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when `n` is above 16. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.LABELED_GRAPH_COUNT(6) | 32768
```

**Method:** The formula 2 to the power of n(n-1)/2.

### `LABELED_ROOTED_TREE_COUNT`

**In plain words:** Counts the trees on `n` numbered vertices where one vertex is the root.

**Call:** `GRAPHINV.LABELED_ROOTED_TREE_COUNT(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, whole | vertices | Vertex count | integer 0 to 27 |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when `n` is too large, or the exact result does not fit in 128 bits. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.LABELED_ROOTED_TREE_COUNT(6) | 7776
```

**Method:** The formula n to the power n minus 1.

### `LABELED_TREE_COUNT`

**In plain words:** Tells you how many trees you can build on `n` named vertices.

**Call:** `GRAPHINV.LABELED_TREE_COUNT(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, whole | vertices | Vertex count | integer 0 to 28 |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when `n` is above 28. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.LABELED_TREE_COUNT(6) | 1296
```

**Method:** Cayley's formula: n to the power of n-2.

### `LAPLACIAN_CHARACTERISTIC_POLYNOMIAL`

**In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

**Call:** `GRAPHINV.LAPLACIAN_CHARACTERISTIC_POLYNOMIAL(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless integer coefficients from x^0 upward, as a column; large integers are digit text.

**Errors:** `#NUM!` when a middle number is too big for a 128-bit whole number. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.LAPLACIAN_CHARACTERISTIC_POLYNOMIAL(g) | 0; 3; -4; 1
```

**Method:** Faddeev-LeVerrier recursion.

### `LAPLACIAN_SPECTRUM`

**In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

**Call:** `GRAPHINV.LAPLACIAN_SPECTRUM(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless eigenvalues in ascending order as a column.

**Errors:** `#NUM!` when `out` is too short, or the method does not settle after 64 sweeps. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.LAPLACIAN_SPECTRUM(g) | 1.62245288148e-16; 1; 3
```

**Method:** Cyclic Jacobi iteration.

### `LINE_GRAPH`

**In plain words:** Makes the line graph. Each edge of your graph becomes a vertex, and two such vertices are joined when the two edges share an end.

**Call:** `GRAPHINV.LINE_GRAPH(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, at most 32 edges |

**Result:** One row: vertex count n, then 32 dimensionless adjacency bitsets.

**Errors:** `#NUM!` when the graph has more than 32 edges. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.LINE_GRAPH(g) | 2; 2; 1; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0
```

**Method:** Numbers the edges, then joins the edges that share a vertex.

### `MATCHING_NUMBER`

**In plain words:** Gives the size of the largest set of edges that share no vertex.

**Call:** `GRAPHINV.MATCHING_NUMBER(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Number of matching edges.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.MATCHING_NUMBER(g) | 1
```

**Method:** The largest size of a matching.

### `MATCHING_POLYNOMIAL`

**In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

**Call:** `GRAPHINV.MATCHING_POLYNOMIAL(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.

**Errors:** `#NUM!` when it never fails for a valid graph. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.MATCHING_POLYNOMIAL(g) | 0; -2; 0; 1
```

**Method:** Recursion on edges and vertices.

### `MAXIMUM_MATCHING`

**In plain words:** Gives a largest set of edges that share no vertex, as pairs of vertices.

**Call:** `GRAPHINV.MAXIMUM_MATCHING(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Rows of vertex indices u, v with u < v, one row per matching edge.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.MAXIMUM_MATCHING(g) | 1; 2
```

**Method:** Augmenting paths on the graph.

### `NORMALIZED_LAPLACIAN_SPECTRUM`

**In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

**Call:** `GRAPHINV.NORMALIZED_LAPLACIAN_SPECTRUM(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless eigenvalues in ascending order as a column.

**Errors:** `#NUM!` when `out` is too short, or the method does not settle after 64 sweeps. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.NORMALIZED_LAPLACIAN_SPECTRUM(g) | 1.76886097997e-16; 1; 2
```

**Method:** Cyclic Jacobi iteration.

### `ODD_GIRTH`

**In plain words:** Gives the length of the shortest cycle with an odd number of edges.

**Call:** `GRAPHINV.ODD_GIRTH(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, containing an odd cycle |

**Result:** Shortest odd cycle length in edges.

**Errors:** `#NUM!` when the graph has no odd cycle. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.ODD_GIRTH(g) | #NUM!: the graph has no odd cycle
```

**Method:** Breadth-first search for the shortest odd closed walk.

### `PERFECT_MATCHING_COUNT`

**In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

**Call:** `GRAPHINV.PERFECT_MATCHING_COUNT(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless exact count or sum; large integers are digit text.

**Errors:** `#NUM!` when it never fails for a valid graph. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.PERFECT_MATCHING_COUNT(g) | 0
```

**Method:** Recursion on sets of vertices.

### `PERIPHERY`

**In plain words:** Gives the set of vertices with the largest eccentricity, as a bit set: bit v is 1 when vertex v is in the set.

**Call:** `GRAPHINV.PERIPHERY(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** Dimensionless u32 bitmask of peripheral vertices.

**Errors:** `#NUM!` when the graph has no vertex, or it is not connected. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.PERIPHERY(g) | 5
```

**Method:** Compares the eccentricity of each vertex.

### `PROPER_COLOURING_COUNT`

**In plain words:** Counts the ways to give each vertex one of `k` colours so that joined vertices have different colours.

**Call:** `GRAPHINV.PROPER_COLOURING_COUNT(g, k)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |
| `k` | number, whole | edges | Number of labelled colours | integer 0 to 4294967295 |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.PROPER_COLOURING_COUNT(g, 3) | 12
```

**Method:** Evaluates the chromatic polynomial at `k`.

### `RADIUS`

**In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

**Call:** `GRAPHINV.RADIUS(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** Minimum eccentricity in edges.

**Errors:** `#NUM!` when the graph has no vertices, or the graph is not connected. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.RADIUS(g) | 1
```

**Method:** Breadth-first search from each vertex.

### `RELIABILITY_POLYNOMIAL`

**In plain words:** Gives the chance that the graph stays connected when each edge works with a chance p, as a polynomial in p.

**Call:** `GRAPHINV.RELIABILITY_POLYNOMIAL(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, at most 24 edges |

**Result:** Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.

**Errors:** `#NUM!` when the graph has more than 24 edges. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.RELIABILITY_POLYNOMIAL(g) | 0; 0; 1
```

**Method:** Evaluates the Tutte polynomial at the point that gives the all-terminal reliability.

### `SEIDEL_CHARACTERISTIC_POLYNOMIAL`

**In plain words:** Gives the characteristic polynomial of the Seidel matrix. This matrix has -1 for a joined pair, 1 for a pair that is not joined, and 0 on the diagonal.

**Call:** `GRAPHINV.SEIDEL_CHARACTERISTIC_POLYNOMIAL(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless integer coefficients from x^0 upward as a column; large integers are digit text.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.SEIDEL_CHARACTERISTIC_POLYNOMIAL(g) | -2; -3; 0; 1
```

**Method:** Exact integer polynomial det(xI - S), with S the Seidel matrix.

### `SIGNLESS_LAPLACIAN_CHARACTERISTIC_POLYNOMIAL`

**In plain words:** Gives the characteristic polynomial of the signless Laplacian matrix. This matrix is the degrees on the diagonal plus the adjacency matrix.

**Call:** `GRAPHINV.SIGNLESS_LAPLACIAN_CHARACTERISTIC_POLYNOMIAL(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless integer coefficients from x^0 upward, as a column; large integers are digit text.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.SIGNLESS_LAPLACIAN_CHARACTERISTIC_POLYNOMIAL(g) | 0; 3; -4; 1
```

**Method:** Exact integer polynomial det(xI - Q), with Q the signless Laplacian matrix.

### `SIGNLESS_LAPLACIAN_SPECTRUM`

**In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

**Call:** `GRAPHINV.SIGNLESS_LAPLACIAN_SPECTRUM(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless eigenvalues in ascending order as a column.

**Errors:** `#NUM!` when `out` is too short, or the method does not settle after 64 sweeps. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.SIGNLESS_LAPLACIAN_SPECTRUM(g) | 1.62245288148e-16; 1; 3
```

**Method:** Cyclic Jacobi iteration.

### `SPANNING_TREE_COUNT`

**In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

**Call:** `GRAPHINV.SPANNING_TREE_COUNT(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless exact count or sum; large integers are digit text.

**Errors:** `#NUM!` when the count is above the largest 128-bit whole number (for example, the complete graph on 32 vertices). Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.SPANNING_TREE_COUNT(g) | 1
```

**Method:** Determinant of a reduced Laplacian matrix, with three prime moduli (the matrix-tree theorem).

### `TRIANGLE_COUNT`

**In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

**Call:** `GRAPHINV.TRIANGLE_COUNT(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Dimensionless exact count or sum; large integers are digit text.

**Errors:** `#NUM!` when it never fails for a valid graph. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.TRIANGLE_COUNT(g) | 0
```

**Method:** Count of shared neighbours on each edge.

### `TUTTE_POLYNOMIAL`

**In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

**Call:** `GRAPHINV.TUTTE_POLYNOMIAL(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, at most 24 edges |

**Result:** One row: xDegree, yDegree, then dimensionless coefficients by x power then y power; large integers are digit text.

**Errors:** `#NUM!` when the graph has more than 24 edges. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.TUTTE_POLYNOMIAL(g) | 2; 0; 0; 0; 1
```

**Method:** Deletion and contraction of edges.

### `UNLABELED_CONNECTED_GRAPH_COUNT`

**In plain words:** Counts the connected graphs on `n` vertices, where vertex numbers do not matter.

**Call:** `GRAPHINV.UNLABELED_CONNECTED_GRAPH_COUNT(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, whole | vertices | Vertex count | integer 0 to 16 |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when `n` is too large, or the exact result does not fit in 128 bits. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.UNLABELED_CONNECTED_GRAPH_COUNT(6) | 112
```

**Method:** Counts all graphs, then takes away the graphs that are not connected.

### `UNLABELED_FOREST_COUNT`

**In plain words:** Counts the forests on `n` vertices, where vertex numbers do not matter.

**Call:** `GRAPHINV.UNLABELED_FOREST_COUNT(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, whole | vertices | Vertex count | integer 0 to 84 |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when `n` is too large, or the exact result does not fit in 128 bits. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.UNLABELED_FOREST_COUNT(6) | 20
```

**Method:** Euler transform of the count of trees.

### `UNLABELED_GRAPH_COUNT`

**In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

**Call:** `GRAPHINV.UNLABELED_GRAPH_COUNT(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, whole | vertices | Vertex count | integer 0 to 16 |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when `n` is above 16. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.UNLABELED_GRAPH_COUNT(6) | 156
```

**Method:** Counting by the cycle types of the renamings of vertices.

### `UNLABELED_ROOTED_TREE_COUNT`

**In plain words:** Counts the rooted trees on `n` vertices, where vertex numbers do not matter.

**Call:** `GRAPHINV.UNLABELED_ROOTED_TREE_COUNT(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, whole | vertices | Vertex count | integer 0 to 84 |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when `n` is too large, or the exact result does not fit in 128 bits. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.UNLABELED_ROOTED_TREE_COUNT(6) | 20
```

**Method:** Recurrence of the Euler transform for rooted trees.

### `UNLABELED_TREE_COUNT`

**In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

**Call:** `GRAPHINV.UNLABELED_TREE_COUNT(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, whole | vertices | Vertex count | integer 0 to 84 |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when `n` is above 84. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.UNLABELED_TREE_COUNT(6) | 6
```

**Method:** Counting of rooted trees, then a correction for the root.

### `VERTEX_COVER_NUMBER`

**In plain words:** Gives the size of the smallest set of vertices that touches every edge.

**Call:** `GRAPHINV.VERTEX_COVER_NUMBER(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Number of vertices.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.VERTEX_COVER_NUMBER(g) | 1
```

**Method:** The number of vertices minus the independence number.

### `WALK_COUNT`

**In plain words:** Counts the walks of `k` steps along edges. A walk may use an edge again.

**Call:** `GRAPHINV.WALK_COUNT(g, k)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices |
| `k` | number, whole | edges | Walk length in edges | integer 0 to 128 |

**Result:** Dimensionless exact count; large integers are digit text.

**Errors:** `#NUM!` when the graph is not valid, or it has more than 32 vertices. Or `k` is above 128. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.WALK_COUNT(g, 3) | 8
```

**Method:** Sums the entries of the k-th power of the adjacency matrix.

### `WIENER_INDEX`

**In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

**Call:** `GRAPHINV.WIENER_INDEX(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | graph object (Office add-in) or square range of 0 and 1 (XLL) | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** Dimensionless exact count or sum; large integers are digit text.

**Errors:** `#NUM!` when the graph has no vertices, or the graph is not connected. Correct the input. `#VALUE!` when the argument is not a graph or a number. The hover text of the cell gives the cause.

**Example:**

```text
=GRAPHINV.WIENER_INDEX(g) | 4
```

**Method:** Breadth-first search from each vertex.

## Errors

When a formula fails, the cell shows an Excel error. The hover text gives the field and the reason.

| Cell error | Cause | What to correct |
|---|---|---|
| `#NUM!` | The input is not valid (for example a graph with more than 32 vertices, or a number out of range), or no result exists (for example the diameter of an empty graph), or the exact result is too large. | Check the limits in the section of the function. |
| `#VALUE!` | The argument has the wrong kind (for example text where a graph or a number is needed), or an internal fault. | Give a graph object or range, or a number. |

## Number types

- All numbers are dimensionless counts or graph measures. Distances and walk lengths count edges.
- Size and index arguments must be whole numbers.
- An exact whole result up to 9007199254740991 is an Excel number. A larger result is a text of digits that keeps every digit. Keep such cells as text.
- Spectra and polynomial coefficients spill down a column. Coefficients start with the constant term.
- `TUTTE_POLYNOMIAL` gives one row: the x degree, the y degree, then the coefficients. `LINE_GRAPH` gives one row: the vertex count, then 32 adjacency bit sets. `MAXIMUM_MATCHING` spills rows of vertex pairs.
- `CENTER` and `PERIPHERY` give a number whose bit v is 1 when vertex v is in the set. `IS_BIPARTITE` gives TRUE or FALSE.

## Accuracy

Counts and polynomial coefficients are exact. A result that does not fit gives an error, not a wrong number. Spectra are decimal numbers in double precision. The formulas call the same code as the other languages. A test replayed every function of the add-in against the WebAssembly module and against the reference results of the Rust library, and the values agree bit for bit. The largest spectrum error of the Rust library is on the page of the Rust library.

## Release notes

Newest first. Only changes that an Excel user can see are listed. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-graph-invariants/blob/main/CHANGELOG.md).

**Unreleased** (in the repository, in no package registry)

- The Office add-in gives the `GRAPHINV` formulas of this page.
- The native XLL for Windows gives the same names. Build either one from a checkout.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-graph-invariants/issues).

## Technical notes

These notes are for people who maintain the add-in.

`excel/` exposes graph invariants as custom functions in the `GRAPHINV` namespace,
using the [WebAssembly wrapper](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/wasm.md). It has no runtime npm dependency.

### Status

Nothing is published: no AppSource listing or npm package. The Office.js chain
provides functions, generated metadata, a manifest, a shared runtime and a local
build. The separate native XLL chain follows this Office.js chain.

The Node checks exercise the custom functions without Excel. Sideloading and an
actual workbook check remain owner steps. In particular, graph arguments currently
require the wrapper's JavaScript `Graph` object (`{ n, adjacency }`, with 32 u32
adjacency bitsets). The registration passes inputs straight through: it does not
convert a worksheet range to this object. Although metadata describes `g` as a
numeric matrix, an ordinary adjacency-matrix range is not yet a working graph input.
The graph formulas in the example label Node calls; they are not a workbook setup
recipe. Scalar family-count formulas can take ordinary numeric Excel arguments.

### Functions

All Excel names below use namespace `GRAPHINV`. Double precision only: spectra
use the wrapper's `f64` methods; there are no single precision Excel functions.
Graphs are simple, undirected and unweighted, with vertex indices `0..n-1` and
`0 <= n <= 32`. No loops or repeated edges are allowed. Graphs, eigenvalues,
polynomial variables and coefficients are dimensionless. Counts have no physical
units; distances and walk lengths count edges. All numeric size/index arguments
must be integers. The table lists any tighter ranges or graph requirements.

Exact integer results with magnitude at most `9007199254740991` are Excel numbers;
larger results are decimal digit text, preserving the exact integer. Keep those
cells as text to avoid rounding. Spectra and univariate polynomial coefficients
spill as columns, with coefficients in ascending powers from the constant term.
`MAXIMUM_MATCHING` spills rows of vertex pairs. `LINE_GRAPH` returns one row:
vertex count followed by 32 adjacency bitsets. `TUTTE_POLYNOMIAL` returns one row:
x degree, y degree, then coefficients ordered by x power and within that by y
power. `CENTER` and `PERIPHERY` return u32 vertex bitmasks; `IS_BIPARTITE` returns
a Boolean. Other scalar results give counts, sizes or distances as described.

The Rust function column names the core function called through the C and wasm
layers; see the module docs in [`src/`](https://github.com/ricemath/ricemath-graph-invariants/blob/main/src) for methods and input rules.
Exponential algorithms (including colouring, Tutte and vertex-set recursions)
can take substantial time before reaching the input limits. Limits do not promise
interactive performance. Checked integer overflow, including intermediate overflow,
can prevent an exact result.

| Excel name | Arguments (units and ranges) | Rust function |
|---|---|---|
| `GRAPHINV.ACYCLIC_ORIENTATION_COUNT(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `acyclic_orientation_count` |
| `GRAPHINV.ADJACENCY_SPECTRUM(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `adjacency_spectrum` |
| `GRAPHINV.CENTER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `center` |
| `GRAPHINV.CHARACTERISTIC_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `characteristic_polynomial` |
| `GRAPHINV.CHROMATIC_INDEX(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, at most 32 edges. | `chromatic_index` |
| `GRAPHINV.CHROMATIC_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `chromatic_number` |
| `GRAPHINV.CHROMATIC_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `chromatic_polynomial` |
| `GRAPHINV.CLIQUE_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `clique_number` |
| `GRAPHINV.CLIQUE_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `clique_polynomial` |
| `GRAPHINV.CLOSED_WALK_COUNT(g, k)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices; `k`: Walk length in edges, integer 0 to 128. | `closed_walk_count` |
| `GRAPHINV.COMPONENT_COUNT(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `component_count` |
| `GRAPHINV.CONNECTED_LABELED_GRAPH_COUNT(n)` | `n`: Vertex count, integer 0 to 16. | `connected_labeled_graph_count` |
| `GRAPHINV.DEGREE_DISTANCE(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `degree_distance` |
| `GRAPHINV.DIAMETER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `diameter` |
| `GRAPHINV.DISTANCE_CHARACTERISTIC_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, connected. | `distance_characteristic_polynomial` |
| `GRAPHINV.DOMINATION_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 24 vertices. | `domination_number` |
| `GRAPHINV.DOMINATION_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 24 vertices. | `domination_polynomial` |
| `GRAPHINV.ECCENTRICITY(g, v)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, connected; `v`: Vertex index, integer 0 to g.n - 1. | `eccentricity` |
| `GRAPHINV.EDGE_COVER_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, with no isolated vertices. | `edge_cover_number` |
| `GRAPHINV.FLOW_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, at most 24 edges. | `flow_polynomial` |
| `GRAPHINV.GIRTH(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, containing a cycle. | `girth` |
| `GRAPHINV.GUTMAN_INDEX(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `gutman_index` |
| `GRAPHINV.HOSOYA_INDEX(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `hosoya_index` |
| `GRAPHINV.HYPER_WIENER_INDEX(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `hyper_wiener_index` |
| `GRAPHINV.INDEPENDENCE_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `independence_number` |
| `GRAPHINV.INDEPENDENCE_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `independence_polynomial` |
| `GRAPHINV.INDEPENDENT_DOMINATION_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `independent_domination_number` |
| `GRAPHINV.IS_BIPARTITE(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `is_bipartite` |
| `GRAPHINV.LABELED_BICOLOURED_GRAPH_COUNT(n)` | `n`: Vertex count, integer 0 to 20. | `labeled_bicoloured_graph_count` |
| `GRAPHINV.LABELED_EVEN_GRAPH_COUNT(n)` | `n`: Vertex count, integer 0 to 17. | `labeled_even_graph_count` |
| `GRAPHINV.LABELED_FOREST_COUNT(n)` | `n`: Vertex count, integer 0 to 28. | `labeled_forest_count` |
| `GRAPHINV.LABELED_GRAPH_COUNT(n)` | `n`: Vertex count, integer 0 to 16. | `labeled_graph_count` |
| `GRAPHINV.LABELED_ROOTED_TREE_COUNT(n)` | `n`: Vertex count, integer 0 to 27. | `labeled_rooted_tree_count` |
| `GRAPHINV.LABELED_TREE_COUNT(n)` | `n`: Vertex count, integer 0 to 28. | `labeled_tree_count` |
| `GRAPHINV.LAPLACIAN_CHARACTERISTIC_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `laplacian_characteristic_polynomial` |
| `GRAPHINV.LAPLACIAN_SPECTRUM(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `laplacian_spectrum` |
| `GRAPHINV.LINE_GRAPH(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, at most 32 edges. | `line_graph` |
| `GRAPHINV.MATCHING_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `matching_number` |
| `GRAPHINV.MATCHING_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `matching_polynomial` |
| `GRAPHINV.MAXIMUM_MATCHING(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `maximum_matching` |
| `GRAPHINV.NORMALIZED_LAPLACIAN_SPECTRUM(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `normalized_laplacian_spectrum` |
| `GRAPHINV.ODD_GIRTH(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, containing an odd cycle. | `odd_girth` |
| `GRAPHINV.PERFECT_MATCHING_COUNT(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `perfect_matching_count` |
| `GRAPHINV.PERIPHERY(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `periphery` |
| `GRAPHINV.PROPER_COLOURING_COUNT(g, k)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices; `k`: Number of labelled colours, integer 0 to 4294967295. | `proper_colouring_count` |
| `GRAPHINV.RADIUS(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `radius` |
| `GRAPHINV.RELIABILITY_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, at most 24 edges. | `reliability_polynomial` |
| `GRAPHINV.SEIDEL_CHARACTERISTIC_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `seidel_characteristic_polynomial` |
| `GRAPHINV.SIGNLESS_LAPLACIAN_CHARACTERISTIC_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `signless_laplacian_characteristic_polynomial` |
| `GRAPHINV.SIGNLESS_LAPLACIAN_SPECTRUM(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `signless_laplacian_spectrum` |
| `GRAPHINV.SPANNING_TREE_COUNT(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `spanning_tree_count` |
| `GRAPHINV.TRIANGLE_COUNT(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `triangle_count` |
| `GRAPHINV.TUTTE_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, at most 24 edges. | `tutte_polynomial` |
| `GRAPHINV.UNLABELED_CONNECTED_GRAPH_COUNT(n)` | `n`: Vertex count, integer 0 to 16. | `unlabeled_connected_graph_count` |
| `GRAPHINV.UNLABELED_FOREST_COUNT(n)` | `n`: Vertex count, integer 0 to 84. | `unlabeled_forest_count` |
| `GRAPHINV.UNLABELED_GRAPH_COUNT(n)` | `n`: Vertex count, integer 0 to 16. | `unlabeled_graph_count` |
| `GRAPHINV.UNLABELED_ROOTED_TREE_COUNT(n)` | `n`: Vertex count, integer 0 to 84. | `unlabeled_rooted_tree_count` |
| `GRAPHINV.UNLABELED_TREE_COUNT(n)` | `n`: Vertex count, integer 0 to 84. | `unlabeled_tree_count` |
| `GRAPHINV.VERTEX_COVER_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `vertex_cover_number` |
| `GRAPHINV.WALK_COUNT(g, k)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices; `k`: Walk length in edges, integer 0 to 128. | `walk_count` |
| `GRAPHINV.WIENER_INDEX(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `wiener_index` |

### Errors

| Condition | Excel cell |
|---|---|
| `GraphError` kind `INVALID_INPUT`: unsupported range, malformed graph or other invalid core input | `#NUM!` |
| `GraphError` kind `NO_VALUE`: result absent, overflow or failed convergence | `#NUM!` |
| Other `GraphError` kinds, including `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` and wrapper `BAD_CALL` | `#VALUE!` |

The hover message joins the nonempty input field and reason with `: `; if there
is no reason, it uses the kind name. The runtime makes a `CustomFunctions.Error`
with that code and message. Node's default error factory prints the code followed
by the same message. `#N/A` is available in the runtime's code table but no current
`GraphError` maps to it. Non-`GraphError` exceptions pass through unchanged; a wasm
trap is not a returned status and is not mapped by this layer.

For example, diameter of a graph with no vertices has no value. A graph object
whose vertex count cannot be serialized as u32 is a wrapper `BAD_CALL`, giving
`#VALUE!`. These are the two error cells printed below. In ordinary use, invalid
scalar family counts are checked as named inputs and give `#NUM!`.

### How it works

The manifest points to the shared runtime page `excel/src/functions.html`.
That page loads Office.js and `register.js`. On `Office.onReady`, registration
fetches the adjacent `ricemath_graph_invariants_wasm.wasm`, calls `load`, installs
the engine with `setEngine`, installs the Office error factory and associates
every ID with its implementation through `CustomFunctions.associate`.

`excel/tools/addin.mjs` generates `excel/generated/functions.json` from the
custom-function JSDoc in `excel/src/functions.ts`. The manifest's namespace is
`GRAPHINV`; the IDs and argument descriptions in that JSON determine Excel names
and help text. The build copies the runtime HTML, metadata, manifest, compiled
JavaScript, wrapper and the wasm module if it has already been built. The Rust
core computes the invariants through the C ABI and plain wasm dispatcher. The
core allocates nothing; the JavaScript wrapper copies results and converts exact
integer words to BigInt before the Excel layer converts them to numbers or text.
Spectrum square roots use `libm` through the Rust float trait.

### Build and sideload

These are **owner steps**, not actions run by the gate in Excel. Run commands
from the repository root. Install the Rust wasm target if needed, then build and
stage the module before the add-in build:

```sh
rustup target add wasm32-unknown-unknown
cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-graph-invariants-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_graph_invariants_wasm.wasm target/wasm/
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
node excel/tools/addin.mjs build target/excel/dist
```

Serve `target/excel/dist` over HTTPS on `localhost:3000` with a local certificate
trusted by the browser and Excel host. The manifest URLs beginning
`https://localhost:3000/` are sideload placeholders, not a deployed service.
Serve the directory as the URL root, preserving paths such as
`/excel/src/functions.html`, `/excel/generated/functions.json` and
`/excel/src/ricemath_graph_invariants_wasm.wasm`.

In an Excel host that supports custom functions and shared runtime, use
**Insert > Add-ins > Upload My Add-in** and select
`target/excel/dist/manifest.xml`. The upload entry can depend on host and tenant
policy. Check a scalar formula such as `=GRAPHINV.LABELED_TREE_COUNT(10)`; graph
range conversion has the limitation described under Status. The gate does not
open Excel, start an HTTPS server, trust a certificate or upload a manifest.

Online `office-addin-manifest validate target/excel/dist/manifest.xml` is a
separate owner check using an owner-installed tool and network access. The gate
uses only the repository's local manifest check; it does not run this online
validation or publish to AppSource or npm.

### Lint and tests

Host tools live outside the repository. Owner installation command:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

`RICEMATH_JS_TOOLS` can override that prefix. Use a Node version that supports
`--experimental-strip-types` and a TypeScript version that supports erasable
syntax and relative import extension rewriting. No npm install runs in the gate.

Run `tools/gate.sh` from the root. After the native and wasm checks, the Excel
steps check that `functions.json` matches JSDoc, run `tsc --strict --noEmit`,
check source and test types, run the strict type-aware ESLint configuration and
`prettier --check excel`, validate the manifest locally, replay custom functions
under Node against wasm/native results, and build `target/excel/dist`.
The gate reports missing optional tools or wasm target as `SKIPPED:` and ends
with `GATE GREEN` on success. Its ESLint paths are `excel/src` and `excel/tests`;
the docs test imports the example formatter so the example is also type checked.
Lint exceptions must use `// eslint-disable-next-line <rule> -- <reason>` on the
smallest necessary line. This example and its tests need no exceptions.

With the wasm module staged, run the focused documentation checks without Excel:

```sh
RICEMATH_GRAPH_INVARIANTS_WASM="$PWD/target/wasm/ricemath_graph_invariants_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

`excel/tests/docs.test.ts` runs the example, compares every output line with the
text block below and checks the source block against the example file. It also
changes each expected output line in memory and verifies that the comparison
fails with that line number, checks every generated ID appears in the document,
and checks required sections and formatting. The documentation tests run in under
one minute and require no Excel or network access.

### Example

[`excel/examples/example.ts`](https://github.com/ricemath/ricemath-graph-invariants/blob/main/excel/examples/example.ts) loads the module
from its first argument and prints five formulas from different Rust modules,
then two error cells and their hover messages. Numeric results use 12 significant
digits with trailing zeros removed; exact digit text remains unchanged. Semicolons
separate rows of column spills. In the Node example, `g` is the three-vertex path,
`empty` has no vertices and `bad` has an invalid u32 vertex count. These graph
names describe JavaScript objects, not defined workbook names.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_graph_invariants_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result (column spills separated by ;) / hover message
=GRAPHINV.CHARACTERISTIC_POLYNOMIAL(g) | 0; -2; 0; 1
=GRAPHINV.ADJACENCY_SPECTRUM(g) | -1.41421356237; 8.60651550138e-17; 1.41421356237
=GRAPHINV.SPANNING_TREE_COUNT(g) | 1
=GRAPHINV.CHROMATIC_NUMBER(g) | 2
=GRAPHINV.LABELED_TREE_COUNT(10) | 100000000
=GRAPHINV.DIAMETER(empty) | #NUM!: the graph has no vertices
=GRAPHINV.CHARACTERISTIC_POLYNOMIAL(bad) | #VALUE!: arguments must be u32 words
```

```ts
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/graph-invariants.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

export function display(value: unknown): string {
  if (typeof value === "number") return Number(value.toPrecision(12)).toString();
  if (Array.isArray(value)) return value.map(display).join("; ");
  return String(value);
}

function cell(formula: string, calculate: () => unknown): void {
  try {
    console.log(`${formula} | ${display(calculate())}`);
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

async function main(): Promise<void> {
  const path = process.argv[2];
  if (!path) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
  const module = await load(readFileSync(path));
  setEngine(module);
  const g = module.graphs.path(3);
  const empty = module.graphs.empty(0);
  const bad = { n: -1, adjacency: new Uint32Array(32) };
  console.log("Formula | Result (column spills separated by ;) / hover message");
  cell("=GRAPHINV.CHARACTERISTIC_POLYNOMIAL(g)", (): unknown =>
    functions.characteristic_polynomial(g),
  );
  cell("=GRAPHINV.ADJACENCY_SPECTRUM(g)", (): unknown => functions.adjacency_spectrum(g));
  cell("=GRAPHINV.SPANNING_TREE_COUNT(g)", (): unknown => functions.spanning_tree_count(g));
  cell("=GRAPHINV.CHROMATIC_NUMBER(g)", (): unknown => functions.chromatic_number(g));
  cell("=GRAPHINV.LABELED_TREE_COUNT(10)", (): unknown => functions.labeled_tree_count(10));
  cell("=GRAPHINV.DIAMETER(empty)", (): unknown => functions.diameter(empty));
  cell("=GRAPHINV.CHARACTERISTIC_POLYNOMIAL(bad)", (): unknown =>
    functions.characteristic_polynomial(bad),
  );
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main();
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
