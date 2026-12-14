# ricemath-graph-invariants, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. Roads and towns, computers and cables, or people and friendships are all graphs. The library counts and measures things in a graph. Engineers, scientists and students use it. Most answers are exact whole numbers, with no rounding.

## Install

Nothing is in a package registry for this language. Build the library from a checkout of the repository.

- **Supported:** Octave 8 or newer, and MATLAB R2018a or newer. The steps below are for Linux. For other platforms, change the native library paths and the system libraries.
- **What you need:** Rust, and a C compiler that `mkoctfile` (Octave) or `mex` (MATLAB) can call.

Build the C library, then the MEX file. In Octave, from the repository root:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-graph-invariants-capi
mkdir -p target/matlab
mkoctfile --mex -std=c99 -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_graph_invariants_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_graphinvariants_mex
```

In MATLAB, run this from the repository root after the cargo command:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_graph_invariants_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_graphinvariants_mex');
```

Then add the folders to the path. Each call uses the package name `ricemath.graphinvariants`:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Octave can also install the code as a package. Use `build_pkg` from `matlab/pkg`, then `pkg('install', '-local', archive)` and `pkg('load', 'ricemath-graphinvariants')`. The steps are in the technical notes at the end of this page.

**Differences between MATLAB and Octave:** `build_pkg` and `pkg` are only for Octave. MATLAB uses the folders directly. Octave builds the MEX file with `mkoctfile`; MATLAB builds it with `mex`. The tests of this repository run in Octave only.

## Quick start

The first program makes a graph, gets four results and shows one error. Save it as a script and run it.


The script [example.m](https://github.com/ricemath/ricemath-graph-invariants/blob/main/matlab/examples/example.m) uses graph constructors,
trees, chromatic, distance and family functions. The displayed counts fit exactly
in double; general U128 values should retain both words.

```matlab
% Typical graph invariants and the two-output error form.
% Copyright (c) 2026 Kevin J. Rice
g = ricemath.graphinvariants.graph_cycle(4);
trees = ricemath.graphinvariants.spanning_tree_count(g);
fprintf('spanning_tree_count: %.12g\n', double(trees.lo));
fprintf('chromatic_number: %.12g\n', double(ricemath.graphinvariants.chromatic_number(g)));
fprintf('diameter: %.12g\n', double(ricemath.graphinvariants.diameter(g)));
count = ricemath.graphinvariants.labeled_tree_count(10);
fprintf('labeled_tree_count(10): %.12g\n', double(count.lo));
[result, detail] = ricemath.graphinvariants.diameter(ricemath.graphinvariants.graph_empty(0));
fprintf('diameter(empty): %.12g %s %s\n', double(detail.code), ...
        detail.kind_name, detail.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
spanning_tree_count: 4
chromatic_number: 2
diameter: 2
labeled_tree_count(10): 100000000
diameter(empty): 2 no_value the graph has no vertices
```

The second program catches an error. A native error becomes a MATLAB error with the identifier `ricemath:graphinvariants:<kind>`.

```matlab
try
    ricemath.graphinvariants.diameter(ricemath.graphinvariants.graph_empty(0));
catch err
    disp(err.identifier);
end
```

```text
ricemath:graphinvariants:no_value
```

## Functions

Each name links to its section. A name with `_f32` after it also has a single-precision twin, described in the same section.

- [`version`](#version)
- [`error_kind`](#error_kind)
- [`error_kind_name`](#error_kind_name)
- [`graph_empty`](#graph_empty)
- [`graph_path`](#graph_path)
- [`graph_cycle`](#graph_cycle)
- [`graph_complete`](#graph_complete)
- [`graph_star`](#graph_star)
- [`graph_wheel`](#graph_wheel)
- [`graph_hypercube`](#graph_hypercube)
- [`graph_complete_bipartite`](#graph_complete_bipartite)
- [`graph_grid`](#graph_grid)
- [`graph_petersen`](#graph_petersen)
- [`graph_from_edges`](#graph_from_edges)
- [`adjacency_spectrum`](#adjacency_spectrum) (and `_f32`)
- [`laplacian_spectrum`](#laplacian_spectrum) (and `_f32`)
- [`signless_laplacian_spectrum`](#signless_laplacian_spectrum) (and `_f32`)
- [`normalized_laplacian_spectrum`](#normalized_laplacian_spectrum) (and `_f32`)
- [`characteristic_polynomial`](#characteristic_polynomial)
- [`laplacian_characteristic_polynomial`](#laplacian_characteristic_polynomial)
- [`chromatic_polynomial`](#chromatic_polynomial)
- [`matching_polynomial`](#matching_polynomial)
- [`independence_polynomial`](#independence_polynomial)
- [`clique_polynomial`](#clique_polynomial)
- [`tutte_polynomial`](#tutte_polynomial)
- [`chromatic_number`](#chromatic_number)
- [`independence_number`](#independence_number)
- [`clique_number`](#clique_number)
- [`component_count`](#component_count)
- [`diameter`](#diameter)
- [`radius`](#radius)
- [`girth`](#girth)
- [`triangle_count`](#triangle_count)
- [`wiener_index`](#wiener_index)
- [`perfect_matching_count`](#perfect_matching_count)
- [`spanning_tree_count`](#spanning_tree_count)
- [`labeled_graph_count`](#labeled_graph_count)
- [`connected_labeled_graph_count`](#connected_labeled_graph_count)
- [`labeled_tree_count`](#labeled_tree_count)
- [`unlabeled_graph_count`](#unlabeled_graph_count)
- [`unlabeled_tree_count`](#unlabeled_tree_count)
- [`signless_laplacian_characteristic_polynomial`](#signless_laplacian_characteristic_polynomial)
- [`distance_characteristic_polynomial`](#distance_characteristic_polynomial)
- [`seidel_characteristic_polynomial`](#seidel_characteristic_polynomial)
- [`line_graph`](#line_graph) (and `_f32`)
- [`chromatic_index`](#chromatic_index) (and `_f32`)
- [`acyclic_orientation_count`](#acyclic_orientation_count) (and `_f32`)
- [`labeled_rooted_tree_count`](#labeled_rooted_tree_count) (and `_f32`)
- [`labeled_forest_count`](#labeled_forest_count) (and `_f32`)
- [`unlabeled_rooted_tree_count`](#unlabeled_rooted_tree_count) (and `_f32`)
- [`unlabeled_connected_graph_count`](#unlabeled_connected_graph_count) (and `_f32`)
- [`unlabeled_forest_count`](#unlabeled_forest_count) (and `_f32`)
- [`labeled_even_graph_count`](#labeled_even_graph_count) (and `_f32`)
- [`labeled_bicoloured_graph_count`](#labeled_bicoloured_graph_count) (and `_f32`)
- [`domination_polynomial`](#domination_polynomial) (and `_f32`)
- [`domination_number`](#domination_number) (and `_f32`)
- [`independent_domination_number`](#independent_domination_number) (and `_f32`)
- [`vertex_cover_number`](#vertex_cover_number) (and `_f32`)
- [`matching_number`](#matching_number) (and `_f32`)
- [`hosoya_index`](#hosoya_index) (and `_f32`)
- [`edge_cover_number`](#edge_cover_number) (and `_f32`)
- [`eccentricity`](#eccentricity) (and `_f32`)
- [`proper_colouring_count`](#proper_colouring_count) (and `_f32`)
- [`walk_count`](#walk_count)
- [`closed_walk_count`](#closed_walk_count)
- [`center`](#center) (and `_f32`)
- [`periphery`](#periphery) (and `_f32`)
- [`is_bipartite`](#is_bipartite) (and `_f32`)
- [`odd_girth`](#odd_girth) (and `_f32`)
- [`hyper_wiener_index`](#hyper_wiener_index) (and `_f32`)
- [`degree_distance`](#degree_distance) (and `_f32`)
- [`gutman_index`](#gutman_index) (and `_f32`)
- [`flow_polynomial`](#flow_polynomial) (and `_f32`)
- [`reliability_polynomial`](#reliability_polynomial) (and `_f32`)

### `version`

**In plain words:** Gives the version text of the library.

**Call:** `ricemath.graphinvariants.version()`

**Inputs:** none.

**Result:** Character vector with the version text.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: It does not fail. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.version()` to get the error as a struct.

**Example:**

```matlab
disp(ricemath.graphinvariants.version())
```

```text
0.1.1
```

**Method:** Reads the version string of the native library.

### `error_kind`

**In plain words:** Turns an error code into its kind number. Use it to sort the errors you get.

**Call:** `ricemath.graphinvariants.error_kind(code)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | double or single, whole number | none | Error code | any whole number |

**Result:** `int32` kind number.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: It does not fail. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.error_kind(code)` to get the error as a struct.

**Example:**

```matlab
disp(ricemath.graphinvariants.error_kind(257))
```

```text
1
```

**Method:** Reads the kind from the code, or 255 for a code that is not known.

### `error_kind_name`

**In plain words:** Turns an error code into the name of its kind, for example `invalid_input`.

**Call:** `ricemath.graphinvariants.error_kind_name(code)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | double or single, whole number | none | Error code | any whole number |

**Result:** Character vector with the version text.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: It does not fail. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.error_kind_name(code)` to get the error as a struct.

**Example:**

```matlab
disp(ricemath.graphinvariants.error_kind_name(257))
```

```text
invalid_input
```

**Method:** Looks up the kind name of the code.

### `graph_empty`

**In plain words:** Makes a graph with `n` vertices and no edge. Use it as a start, then add edges.

**Call:** `ricemath.graphinvariants.graph_empty(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | whole number, 0 to 32 |

**Result:** Graph struct. Field `n` (`uint32`): the vertex count. Field `adjacency` (1-by-32 `uint32`): bit v of entry u is 1 when the edge {u,v} exists.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is above 32. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.graph_empty(n)` to get the error as a struct.

**Example:**

```matlab
h = ricemath.graphinvariants.graph_empty(6);
fprintf('%d: %s\n', h.n, mat2str(double(h.adjacency(1:h.n))));
```

```text
6: [0 0 0 0 0 0]
```

**Method:** Checks `n`, then fills a fixed table with no edge.

### `graph_path`

**In plain words:** Makes a path graph: `n` vertices in one line, each joined to the next.

**Call:** `ricemath.graphinvariants.graph_path(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | whole number, 0 to 32 |

**Result:** Graph struct. Field `n` (`uint32`): the vertex count. Field `adjacency` (1-by-32 `uint32`): bit v of entry u is 1 when the edge {u,v} exists.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is above 32. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.graph_path(n)` to get the error as a struct.

**Example:**

```matlab
h = ricemath.graphinvariants.graph_path(6);
fprintf('%d: %s\n', h.n, mat2str(double(h.adjacency(1:h.n))));
```

```text
6: [2 5 10 20 40 16]
```

**Method:** Sets the edges i to i+1 in a fixed table.

### `graph_cycle`

**In plain words:** Makes a cycle graph: `n` vertices in a ring.

**Call:** `ricemath.graphinvariants.graph_cycle(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | whole number, 0 to 32 |

**Result:** Graph struct. Field `n` (`uint32`): the vertex count. Field `adjacency` (1-by-32 `uint32`): bit v of entry u is 1 when the edge {u,v} exists.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is above 32. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.graph_cycle(n)` to get the error as a struct.

**Example:**

```matlab
h = ricemath.graphinvariants.graph_cycle(6);
fprintf('%d: %s\n', h.n, mat2str(double(h.adjacency(1:h.n))));
```

```text
6: [34 5 10 20 40 17]
```

**Method:** Sets the edges i to i+1 and the last vertex to the first.

### `graph_complete`

**In plain words:** Makes a complete graph: each vertex is joined to all the others.

**Call:** `ricemath.graphinvariants.graph_complete(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | whole number, 0 to 32 |

**Result:** Graph struct. Field `n` (`uint32`): the vertex count. Field `adjacency` (1-by-32 `uint32`): bit v of entry u is 1 when the edge {u,v} exists.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is above 32. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.graph_complete(n)` to get the error as a struct.

**Example:**

```matlab
h = ricemath.graphinvariants.graph_complete(6);
fprintf('%d: %s\n', h.n, mat2str(double(h.adjacency(1:h.n))));
```

```text
6: [62 61 59 55 47 31]
```

**Method:** Sets every pair of vertices as an edge.

### `graph_star`

**In plain words:** Makes a star graph: one centre vertex joined to the other `n` minus 1 vertices.

**Call:** `ricemath.graphinvariants.graph_star(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | whole number, 0 to 32 |

**Result:** Graph struct. Field `n` (`uint32`): the vertex count. Field `adjacency` (1-by-32 `uint32`): bit v of entry u is 1 when the edge {u,v} exists.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is above 32. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.graph_star(n)` to get the error as a struct.

**Example:**

```matlab
h = ricemath.graphinvariants.graph_star(6);
fprintf('%d: %s\n', h.n, mat2str(double(h.adjacency(1:h.n))));
```

```text
6: [62 1 1 1 1 1]
```

**Method:** Joins vertex 0 to each other vertex.

### `graph_wheel`

**In plain words:** Makes a wheel graph: a ring of `n` minus 1 vertices and a centre joined to each of them.

**Call:** `ricemath.graphinvariants.graph_wheel(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | whole number, 0 to 32 |

**Result:** Graph struct. Field `n` (`uint32`): the vertex count. Field `adjacency` (1-by-32 `uint32`): bit v of entry u is 1 when the edge {u,v} exists.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is above 32. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.graph_wheel(n)` to get the error as a struct.

**Example:**

```matlab
h = ricemath.graphinvariants.graph_wheel(6);
fprintf('%d: %s\n', h.n, mat2str(double(h.adjacency(1:h.n))));
```

```text
6: [62 37 11 21 41 19]
```

**Method:** Joins vertex 0 to each vertex of a ring of the others.

### `graph_hypercube`

**In plain words:** Makes a hypercube graph with `d` dimensions. It has 2 to the power `d` vertices.

**Call:** `ricemath.graphinvariants.graph_hypercube(d)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single, whole number | none | Dimension | whole number, 0 to 5 |

**Result:** Graph struct. Field `n` (`uint32`): the vertex count. Field `adjacency` (1-by-32 `uint32`): bit v of entry u is 1 when the edge {u,v} exists.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `d` is above 5. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.graph_hypercube(d)` to get the error as a struct.

**Example:**

```matlab
h = ricemath.graphinvariants.graph_hypercube(3);
fprintf('%d: %s\n', h.n, mat2str(double(h.adjacency(1:h.n))));
```

```text
8: [22 41 73 134 97 146 148 104]
```

**Method:** Joins two vertices when their numbers differ in one bit.

### `graph_complete_bipartite`

**In plain words:** Makes a graph with two groups of `a` and `b` vertices. Each vertex is joined to all the vertices of the other group, and to none of its own group.

**Call:** `ricemath.graphinvariants.graph_complete_bipartite(a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | double or single, whole number | none | Size of the first group | whole number; a + b at most 32 |
| `b` | double or single, whole number | none | Size of the second group | whole number |

**Result:** Graph struct. Field `n` (`uint32`): the vertex count. Field `adjacency` (1-by-32 `uint32`): bit v of entry u is 1 when the edge {u,v} exists.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `a` plus `b` is above 32. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.graph_complete_bipartite(a, b)` to get the error as a struct.

**Example:**

```matlab
h = ricemath.graphinvariants.graph_complete_bipartite(2, 3);
fprintf('%d: %s\n', h.n, mat2str(double(h.adjacency(1:h.n))));
```

```text
5: [28 28 3 3 3]
```

**Method:** Joins each vertex of the first group to each vertex of the second group.

### `graph_grid`

**In plain words:** Makes a grid graph with `r` rows and `c` columns.

**Call:** `ricemath.graphinvariants.graph_grid(r, c)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | double or single, whole number | none | Number of rows | whole number; r times c at most 32 |
| `c` | double or single, whole number | none | Number of columns | whole number |

**Result:** Graph struct. Field `n` (`uint32`): the vertex count. Field `adjacency` (1-by-32 `uint32`): bit v of entry u is 1 when the edge {u,v} exists.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `r` times `c` is above 32. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.graph_grid(r, c)` to get the error as a struct.

**Example:**

```matlab
h = ricemath.graphinvariants.graph_grid(2, 3);
fprintf('%d: %s\n', h.n, mat2str(double(h.adjacency(1:h.n))));
```

```text
6: [10 21 34 17 42 20]
```

**Method:** Joins each vertex to its right and lower neighbour.

### `graph_petersen`

**In plain words:** Makes the Petersen graph, a well-known graph with 10 vertices and 15 edges.

**Call:** `ricemath.graphinvariants.graph_petersen()`

**Inputs:** none.

**Result:** Graph struct. Field `n` (`uint32`): the vertex count. Field `adjacency` (1-by-32 `uint32`): bit v of entry u is 1 when the edge {u,v} exists.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: It does not fail. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.graph_petersen()` to get the error as a struct.

**Example:**

```matlab
h = ricemath.graphinvariants.graph_petersen();
fprintf('%d: %s\n', h.n, mat2str(double(h.adjacency(1:h.n))));
```

```text
10: [50 69 138 276 521 385 770 548 104 208]
```

**Method:** Builds the fixed table of the graph.

### `graph_from_edges`

**In plain words:** Makes a graph from a list of pairs of vertices. Use it to enter your own network.

**Call:** `ricemath.graphinvariants.graph_from_edges(n, edges)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | whole number, 0 to 32 |
| `edges` | double row or column | none | Vertex pairs, as [u0 v0 u1 v1 ...] | each number 0 to n - 1; no loop; no repeat |

**Result:** Graph struct. Field `n` (`uint32`): the vertex count. Field `adjacency` (1-by-32 `uint32`): bit v of entry u is 1 when the edge {u,v} exists.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is above 32, a vertex number is `n` or more, or a pair joins a vertex to itself. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.graph_from_edges(n, edges)` to get the error as a struct.

**Example:**

```matlab
h = ricemath.graphinvariants.graph_from_edges(4, [0 1 1 2 2 3]);
fprintf('%d: %s\n', h.n, mat2str(double(h.adjacency(1:h.n))));
```

```text
4: [2 5 10 4]
```

**Method:** Checks each pair, then sets the edge in a fixed table.

### `adjacency_spectrum`

**In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

**Call:** `ricemath.graphinvariants.adjacency_spectrum(g, out_len)` (single precision: `ricemath.graphinvariants.adjacency_spectrum_f32(g, out_len)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |
| `out_len (optional)` | double or single, whole number | none | Length of the result column | whole number, at least the vertex count; default 32 |

**Result:** `double` column, one value for each vertex, from low to high. The values have no unit. With `_f32`: `single` column.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `out` is too short, or the method does not settle after 64 sweeps. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.adjacency_spectrum(g, out_len)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
s = ricemath.graphinvariants.adjacency_spectrum(g);
disp(mat2str(round(s.' * 1e4) / 1e4 + 0));
```

```text
[-1.618 -0.618 0.618 1.618]
```

**Method:** Cyclic Jacobi iteration.

**Single precision:** `adjacency_spectrum_f32` takes the same inputs and gives the same type of result. It computes in `single` and returns a `single` column. Choose the precision by the function name, not by the input class.

### `laplacian_spectrum`

**In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

**Call:** `ricemath.graphinvariants.laplacian_spectrum(g, out_len)` (single precision: `ricemath.graphinvariants.laplacian_spectrum_f32(g, out_len)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |
| `out_len (optional)` | double or single, whole number | none | Length of the result column | whole number, at least the vertex count; default 32 |

**Result:** `double` column, one value for each vertex, from low to high. The values have no unit. With `_f32`: `single` column.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `out` is too short, or the method does not settle after 64 sweeps. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.laplacian_spectrum(g, out_len)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
s = ricemath.graphinvariants.laplacian_spectrum(g);
disp(mat2str(round(s.' * 1e4) / 1e4 + 0));
```

```text
[0 0.5858 2 3.4142]
```

**Method:** Cyclic Jacobi iteration.

**Single precision:** `laplacian_spectrum_f32` takes the same inputs and gives the same type of result. It computes in `single` and returns a `single` column. Choose the precision by the function name, not by the input class.

### `signless_laplacian_spectrum`

**In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

**Call:** `ricemath.graphinvariants.signless_laplacian_spectrum(g, out_len)` (single precision: `ricemath.graphinvariants.signless_laplacian_spectrum_f32(g, out_len)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |
| `out_len (optional)` | double or single, whole number | none | Length of the result column | whole number, at least the vertex count; default 32 |

**Result:** `double` column, one value for each vertex, from low to high. The values have no unit. With `_f32`: `single` column.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `out` is too short, or the method does not settle after 64 sweeps. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.signless_laplacian_spectrum(g, out_len)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
s = ricemath.graphinvariants.signless_laplacian_spectrum(g);
disp(mat2str(round(s.' * 1e4) / 1e4 + 0));
```

```text
[0 0.5858 2 3.4142]
```

**Method:** Cyclic Jacobi iteration.

**Single precision:** `signless_laplacian_spectrum_f32` takes the same inputs and gives the same type of result. It computes in `single` and returns a `single` column. Choose the precision by the function name, not by the input class.

### `normalized_laplacian_spectrum`

**In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

**Call:** `ricemath.graphinvariants.normalized_laplacian_spectrum(g, out_len)` (single precision: `ricemath.graphinvariants.normalized_laplacian_spectrum_f32(g, out_len)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |
| `out_len (optional)` | double or single, whole number | none | Length of the result column | whole number, at least the vertex count; default 32 |

**Result:** `double` column, one value for each vertex, from low to high. The values have no unit. With `_f32`: `single` column.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `out` is too short, or the method does not settle after 64 sweeps. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.normalized_laplacian_spectrum(g, out_len)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
s = ricemath.graphinvariants.normalized_laplacian_spectrum(g);
disp(mat2str(round(s.' * 1e4) / 1e4 + 0));
```

```text
[0 0.5 1.5 2]
```

**Method:** Cyclic Jacobi iteration.

**Single precision:** `normalized_laplacian_spectrum_f32` takes the same inputs and gives the same type of result. It computes in `single` and returns a `single` column. Choose the precision by the function name, not by the input class.

### `characteristic_polynomial`

**In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

**Call:** `ricemath.graphinvariants.characteristic_polynomial(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Struct with `degree` (`uint32`) and `coefficients` (1-by-33 struct array with `lo` `uint64` and `hi` `int64`). `coefficients(k+1)` is the coefficient of x^k. The values have no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: a middle number is too big for a 128-bit whole number. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.characteristic_polynomial(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
p = ricemath.graphinvariants.characteristic_polynomial(g);
disp(mat2str(double(typecast([p.coefficients(1:p.degree + 1).lo], 'int64'))));
```

```text
[1 0 -3 0 1]
```

**Method:** Faddeev-LeVerrier recursion.

### `laplacian_characteristic_polynomial`

**In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

**Call:** `ricemath.graphinvariants.laplacian_characteristic_polynomial(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Struct with `degree` (`uint32`) and `coefficients` (1-by-33 struct array with `lo` `uint64` and `hi` `int64`). `coefficients(k+1)` is the coefficient of x^k. The values have no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: a middle number is too big for a 128-bit whole number. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.laplacian_characteristic_polynomial(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
p = ricemath.graphinvariants.laplacian_characteristic_polynomial(g);
disp(mat2str(double(typecast([p.coefficients(1:p.degree + 1).lo], 'int64'))));
```

```text
[0 -4 10 -6 1]
```

**Method:** Faddeev-LeVerrier recursion.

### `chromatic_polynomial`

**In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

**Call:** `ricemath.graphinvariants.chromatic_polynomial(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Struct with `degree` (`uint32`) and `coefficients` (1-by-33 struct array with `lo` `uint64` and `hi` `int64`). `coefficients(k+1)` is the coefficient of x^k. The values have no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: it never fails for a valid graph. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.chromatic_polynomial(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
p = ricemath.graphinvariants.chromatic_polynomial(g);
disp(mat2str(double(typecast([p.coefficients(1:p.degree + 1).lo], 'int64'))));
```

```text
[0 -1 3 -3 1]
```

**Method:** Deletion and contraction of edges.

### `matching_polynomial`

**In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

**Call:** `ricemath.graphinvariants.matching_polynomial(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Struct with `degree` (`uint32`) and `coefficients` (1-by-33 struct array with `lo` `uint64` and `hi` `int64`). `coefficients(k+1)` is the coefficient of x^k. The values have no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: it never fails for a valid graph. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.matching_polynomial(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
p = ricemath.graphinvariants.matching_polynomial(g);
disp(mat2str(double(typecast([p.coefficients(1:p.degree + 1).lo], 'int64'))));
```

```text
[1 0 -3 0 1]
```

**Method:** Recursion on edges and vertices.

### `independence_polynomial`

**In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

**Call:** `ricemath.graphinvariants.independence_polynomial(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Struct with `degree` (`uint32`) and `coefficients` (1-by-33 struct array with `lo` `uint64` and `hi` `int64`). `coefficients(k+1)` is the coefficient of x^k. The values have no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: it never fails for a valid graph. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.independence_polynomial(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
p = ricemath.graphinvariants.independence_polynomial(g);
disp(mat2str(double(typecast([p.coefficients(1:p.degree + 1).lo], 'int64'))));
```

```text
[1 4 3]
```

**Method:** Recursion on vertices.

### `clique_polynomial`

**In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

**Call:** `ricemath.graphinvariants.clique_polynomial(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Struct with `degree` (`uint32`) and `coefficients` (1-by-33 struct array with `lo` `uint64` and `hi` `int64`). `coefficients(k+1)` is the coefficient of x^k. The values have no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: it never fails for a valid graph. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.clique_polynomial(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
p = ricemath.graphinvariants.clique_polynomial(g);
disp(mat2str(double(typecast([p.coefficients(1:p.degree + 1).lo], 'int64'))));
```

```text
[1 4 3]
```

**Method:** Recursion on vertices.

### `tutte_polynomial`

**In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

**Call:** `ricemath.graphinvariants.tutte_polynomial(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, at most 24 edges |

**Result:** Struct with `x_degree` and `y_degree` (`uint32`) and `coefficients` (1-by-625 `uint64`). `coefficients(i*25+j+1)` is the coefficient of x^i y^j.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: the graph has more than 24 edges. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.tutte_polynomial(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
t = ricemath.graphinvariants.tutte_polynomial(g);
fprintf('%d %d %d\n', t.x_degree, t.y_degree, sum(double(t.coefficients)));
```

```text
3 0 1
```

**Method:** Deletion and contraction of edges.

### `chromatic_number`

**In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

**Call:** `ricemath.graphinvariants.chromatic_number(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: it never fails for a valid graph. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.chromatic_number(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.chromatic_number(g)));
```

```text
2
```

**Method:** Search for the smallest number of colours that works.

### `independence_number`

**In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

**Call:** `ricemath.graphinvariants.independence_number(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: it never fails for a valid graph. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.independence_number(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.independence_number(g)));
```

```text
2
```

**Method:** Search over sets of vertices.

### `clique_number`

**In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

**Call:** `ricemath.graphinvariants.clique_number(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: it never fails for a valid graph. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.clique_number(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.clique_number(g)));
```

```text
2
```

**Method:** Search over sets of vertices.

### `component_count`

**In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

**Call:** `ricemath.graphinvariants.component_count(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: it never fails for a valid graph. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.component_count(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.component_count(g)));
```

```text
1
```

**Method:** Search from each vertex that is not yet reached.

### `diameter`

**In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

**Call:** `ricemath.graphinvariants.diameter(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: the graph has no vertices, or the graph is not connected. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.diameter(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.diameter(g)));
```

```text
3
```

**Method:** Breadth-first search from each vertex.

### `radius`

**In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

**Call:** `ricemath.graphinvariants.radius(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: the graph has no vertices, or the graph is not connected. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.radius(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.radius(g)));
```

```text
2
```

**Method:** Breadth-first search from each vertex.

### `girth`

**In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

**Call:** `ricemath.graphinvariants.girth(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, containing a cycle |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: the graph has no cycle. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.girth(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_cycle(5);
fprintf('%d\n', double(ricemath.graphinvariants.girth(g)));
```

```text
5
```

**Method:** Breadth-first search from each vertex.

### `triangle_count`

**In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

**Call:** `ricemath.graphinvariants.triangle_count(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: it never fails for a valid graph. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.triangle_count(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.triangle_count(g)));
```

```text
0
```

**Method:** Count of shared neighbours on each edge.

### `wiener_index`

**In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

**Call:** `ricemath.graphinvariants.wiener_index(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: the graph has no vertices, or the graph is not connected. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.wiener_index(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.wiener_index(g)));
```

```text
10
```

**Method:** Breadth-first search from each vertex.

### `perfect_matching_count`

**In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

**Call:** `ricemath.graphinvariants.perfect_matching_count(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: it never fails for a valid graph. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.perfect_matching_count(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
r = ricemath.graphinvariants.perfect_matching_count(g);
fprintf('%d\n', double(r.lo));
```

```text
1
```

**Method:** Recursion on sets of vertices.

### `spanning_tree_count`

**In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

**Call:** `ricemath.graphinvariants.spanning_tree_count(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: the count is above the largest 128-bit whole number (for example, the complete graph on 32 vertices). Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.spanning_tree_count(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
r = ricemath.graphinvariants.spanning_tree_count(g);
fprintf('%d\n', double(r.lo));
```

```text
1
```

**Method:** Determinant of a reduced Laplacian matrix, with three prime moduli (the matrix-tree theorem).

### `labeled_graph_count`

**In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

**Call:** `ricemath.graphinvariants.labeled_graph_count(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | integer 0 to 16 |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is above 16. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.labeled_graph_count(n)` to get the error as a struct.

**Example:**

```matlab
r = ricemath.graphinvariants.labeled_graph_count(6);
fprintf('%d\n', double(r.lo));
```

```text
32768
```

**Method:** The formula 2 to the power of n(n-1)/2.

### `connected_labeled_graph_count`

**In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

**Call:** `ricemath.graphinvariants.connected_labeled_graph_count(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | integer 0 to 16 |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is above 16. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.connected_labeled_graph_count(n)` to get the error as a struct.

**Example:**

```matlab
r = ricemath.graphinvariants.connected_labeled_graph_count(6);
fprintf('%d\n', double(r.lo));
```

```text
26704
```

**Method:** A recurrence over the sizes of the pieces.

### `labeled_tree_count`

**In plain words:** Tells you how many trees you can build on `n` named vertices.

**Call:** `ricemath.graphinvariants.labeled_tree_count(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | integer 0 to 28 |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is above 28. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.labeled_tree_count(n)` to get the error as a struct.

**Example:**

```matlab
r = ricemath.graphinvariants.labeled_tree_count(6);
fprintf('%d\n', double(r.lo));
```

```text
1296
```

**Method:** Cayley's formula: n to the power of n-2.

### `unlabeled_graph_count`

**In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

**Call:** `ricemath.graphinvariants.unlabeled_graph_count(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | integer 0 to 16 |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is above 16. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.unlabeled_graph_count(n)` to get the error as a struct.

**Example:**

```matlab
r = ricemath.graphinvariants.unlabeled_graph_count(6);
fprintf('%d\n', double(r.lo));
```

```text
156
```

**Method:** Counting by the cycle types of the renamings of vertices.

### `unlabeled_tree_count`

**In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

**Call:** `ricemath.graphinvariants.unlabeled_tree_count(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | integer 0 to 84 |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is above 84. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.unlabeled_tree_count(n)` to get the error as a struct.

**Example:**

```matlab
r = ricemath.graphinvariants.unlabeled_tree_count(6);
fprintf('%d\n', double(r.lo));
```

```text
6
```

**Method:** Counting of rooted trees, then a correction for the root.

### `signless_laplacian_characteristic_polynomial`

**In plain words:** Gives the characteristic polynomial of the signless Laplacian matrix. This matrix is the degrees on the diagonal plus the adjacency matrix.

**Call:** `ricemath.graphinvariants.signless_laplacian_characteristic_polynomial(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Struct with `degree` (`uint32`) and `coefficients` (1-by-33 struct array with `lo` `uint64` and `hi` `int64`). `coefficients(k+1)` is the coefficient of x^k. The values have no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is not valid, or it has more than 32 vertices. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.signless_laplacian_characteristic_polynomial(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
p = ricemath.graphinvariants.signless_laplacian_characteristic_polynomial(g);
disp(mat2str(double(typecast([p.coefficients(1:p.degree + 1).lo], 'int64'))));
```

```text
[0 -4 10 -6 1]
```

**Method:** Exact integer polynomial det(xI - Q), with Q the signless Laplacian matrix.

### `distance_characteristic_polynomial`

**In plain words:** Gives the characteristic polynomial of the distance matrix. This matrix holds the shortest path length between each two vertices.

**Call:** `ricemath.graphinvariants.distance_characteristic_polynomial(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, connected |

**Result:** Struct with `degree` (`uint32`) and `coefficients` (1-by-33 struct array with `lo` `uint64` and `hi` `int64`). `coefficients(k+1)` is the coefficient of x^k. The values have no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is not valid, or it has more than 32 vertices. Or the graph is not connected. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.distance_characteristic_polynomial(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
p = ricemath.graphinvariants.distance_characteristic_polynomial(g);
disp(mat2str(double(typecast([p.coefficients(1:p.degree + 1).lo], 'int64'))));
```

```text
[-12 -32 -20 0 1]
```

**Method:** Exact integer polynomial det(xI - D), with D the distance matrix.

### `seidel_characteristic_polynomial`

**In plain words:** Gives the characteristic polynomial of the Seidel matrix. This matrix has -1 for a joined pair, 1 for a pair that is not joined, and 0 on the diagonal.

**Call:** `ricemath.graphinvariants.seidel_characteristic_polynomial(g)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Struct with `degree` (`uint32`) and `coefficients` (1-by-33 struct array with `lo` `uint64` and `hi` `int64`). `coefficients(k+1)` is the coefficient of x^k. The values have no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is not valid, or it has more than 32 vertices. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.seidel_characteristic_polynomial(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
p = ricemath.graphinvariants.seidel_characteristic_polynomial(g);
disp(mat2str(double(typecast([p.coefficients(1:p.degree + 1).lo], 'int64'))));
```

```text
[5 0 -6 0 1]
```

**Method:** Exact integer polynomial det(xI - S), with S the Seidel matrix.

### `line_graph`

**In plain words:** Makes the line graph. Each edge of your graph becomes a vertex, and two such vertices are joined when the two edges share an end.

**Call:** `ricemath.graphinvariants.line_graph(g)` (single precision: `ricemath.graphinvariants.line_graph_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, at most 32 edges |

**Result:** Graph struct. Field `n` (`uint32`): the vertex count. Field `adjacency` (1-by-32 `uint32`): bit v of entry u is 1 when the edge {u,v} exists.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph has more than 32 edges. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.line_graph(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
h = ricemath.graphinvariants.line_graph(g);
fprintf('%d: %s\n', h.n, mat2str(double(h.adjacency(1:h.n))));
```

```text
3: [2 5 2 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0]
```

**Method:** Numbers the edges, then joins the edges that share a vertex.

**Single precision:** `line_graph_f32` takes the same inputs and gives the same type of result. The result is the same as for `line_graph`.

### `chromatic_index`

**In plain words:** Gives the smallest number of colours for the edges, so that two edges at the same vertex have different colours.

**Call:** `ricemath.graphinvariants.chromatic_index(g)` (single precision: `ricemath.graphinvariants.chromatic_index_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, at most 32 edges |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph has more than 32 edges. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.chromatic_index(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.chromatic_index(g)));
```

```text
2
```

**Method:** Colours the edges of the line graph with the chromatic-number method.

**Single precision:** `chromatic_index_f32` takes the same inputs and gives the same type of result. The result is the same as for `chromatic_index`.

### `acyclic_orientation_count`

**In plain words:** Counts the ways to give a direction to each edge so that no directed cycle exists.

**Call:** `ricemath.graphinvariants.acyclic_orientation_count(g)` (single precision: `ricemath.graphinvariants.acyclic_orientation_count_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is not valid, or it has more than 32 vertices. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.acyclic_orientation_count(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
r = ricemath.graphinvariants.acyclic_orientation_count(g);
fprintf('%d\n', double(r.lo));
```

```text
8
```

**Method:** Evaluates the chromatic polynomial at -1, with its sign set by the number of vertices.

**Single precision:** `acyclic_orientation_count_f32` takes the same inputs and gives the same type of result. The result is the same as for `acyclic_orientation_count`.

### `labeled_rooted_tree_count`

**In plain words:** Counts the trees on `n` numbered vertices where one vertex is the root.

**Call:** `ricemath.graphinvariants.labeled_rooted_tree_count(n)` (single precision: `ricemath.graphinvariants.labeled_rooted_tree_count_f32(n)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | integer 0 to 27 |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is too large, or the exact result does not fit in 128 bits. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.labeled_rooted_tree_count(n)` to get the error as a struct.

**Example:**

```matlab
r = ricemath.graphinvariants.labeled_rooted_tree_count(6);
fprintf('%d\n', double(r.lo));
```

```text
7776
```

**Method:** The formula n to the power n minus 1.

**Single precision:** `labeled_rooted_tree_count_f32` takes the same inputs and gives the same type of result. The result is the same as for `labeled_rooted_tree_count`.

### `labeled_forest_count`

**In plain words:** Counts the forests on `n` numbered vertices. A forest is a graph with no cycle.

**Call:** `ricemath.graphinvariants.labeled_forest_count(n)` (single precision: `ricemath.graphinvariants.labeled_forest_count_f32(n)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | integer 0 to 28 |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is too large, or the exact result does not fit in 128 bits. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.labeled_forest_count(n)` to get the error as a struct.

**Example:**

```matlab
r = ricemath.graphinvariants.labeled_forest_count(6);
fprintf('%d\n', double(r.lo));
```

```text
2932
```

**Method:** Sums over the size of the part that holds vertex 1, with the tree counts.

**Single precision:** `labeled_forest_count_f32` takes the same inputs and gives the same type of result. The result is the same as for `labeled_forest_count`.

### `unlabeled_rooted_tree_count`

**In plain words:** Counts the rooted trees on `n` vertices, where vertex numbers do not matter.

**Call:** `ricemath.graphinvariants.unlabeled_rooted_tree_count(n)` (single precision: `ricemath.graphinvariants.unlabeled_rooted_tree_count_f32(n)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | integer 0 to 84 |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is too large, or the exact result does not fit in 128 bits. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.unlabeled_rooted_tree_count(n)` to get the error as a struct.

**Example:**

```matlab
r = ricemath.graphinvariants.unlabeled_rooted_tree_count(6);
fprintf('%d\n', double(r.lo));
```

```text
20
```

**Method:** Recurrence of the Euler transform for rooted trees.

**Single precision:** `unlabeled_rooted_tree_count_f32` takes the same inputs and gives the same type of result. The result is the same as for `unlabeled_rooted_tree_count`.

### `unlabeled_connected_graph_count`

**In plain words:** Counts the connected graphs on `n` vertices, where vertex numbers do not matter.

**Call:** `ricemath.graphinvariants.unlabeled_connected_graph_count(n)` (single precision: `ricemath.graphinvariants.unlabeled_connected_graph_count_f32(n)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | integer 0 to 16 |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is too large, or the exact result does not fit in 128 bits. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.unlabeled_connected_graph_count(n)` to get the error as a struct.

**Example:**

```matlab
r = ricemath.graphinvariants.unlabeled_connected_graph_count(6);
fprintf('%d\n', double(r.lo));
```

```text
112
```

**Method:** Counts all graphs, then takes away the graphs that are not connected.

**Single precision:** `unlabeled_connected_graph_count_f32` takes the same inputs and gives the same type of result. The result is the same as for `unlabeled_connected_graph_count`.

### `unlabeled_forest_count`

**In plain words:** Counts the forests on `n` vertices, where vertex numbers do not matter.

**Call:** `ricemath.graphinvariants.unlabeled_forest_count(n)` (single precision: `ricemath.graphinvariants.unlabeled_forest_count_f32(n)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | integer 0 to 84 |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is too large, or the exact result does not fit in 128 bits. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.unlabeled_forest_count(n)` to get the error as a struct.

**Example:**

```matlab
r = ricemath.graphinvariants.unlabeled_forest_count(6);
fprintf('%d\n', double(r.lo));
```

```text
20
```

**Method:** Euler transform of the count of trees.

**Single precision:** `unlabeled_forest_count_f32` takes the same inputs and gives the same type of result. The result is the same as for `unlabeled_forest_count`.

### `labeled_even_graph_count`

**In plain words:** Counts the graphs on `n` numbered vertices in which each vertex has an even degree.

**Call:** `ricemath.graphinvariants.labeled_even_graph_count(n)` (single precision: `ricemath.graphinvariants.labeled_even_graph_count_f32(n)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | integer 0 to 17 |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is too large, or the exact result does not fit in 128 bits. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.labeled_even_graph_count(n)` to get the error as a struct.

**Example:**

```matlab
r = ricemath.graphinvariants.labeled_even_graph_count(6);
fprintf('%d\n', double(r.lo));
```

```text
1024
```

**Method:** The formula 2 to the power (n minus 1)(n minus 2)/2.

**Single precision:** `labeled_even_graph_count_f32` takes the same inputs and gives the same type of result. The result is the same as for `labeled_even_graph_count`.

### `labeled_bicoloured_graph_count`

**In plain words:** Counts the graphs on `n` numbered vertices whose vertices can be split into two groups with no edge inside a group.

**Call:** `ricemath.graphinvariants.labeled_bicoloured_graph_count(n)` (single precision: `ricemath.graphinvariants.labeled_bicoloured_graph_count_f32(n)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single, whole number | vertices | Vertex count | integer 0 to 20 |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `n` is too large, or the exact result does not fit in 128 bits. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.labeled_bicoloured_graph_count(n)` to get the error as a struct.

**Example:**

```matlab
r = ricemath.graphinvariants.labeled_bicoloured_graph_count(6);
fprintf('%d\n', double(r.lo));
```

```text
18306
```

**Method:** Sums over the group sizes with a binomial factor and a power of 2.

**Single precision:** `labeled_bicoloured_graph_count_f32` takes the same inputs and gives the same type of result. The result is the same as for `labeled_bicoloured_graph_count`.

### `domination_polynomial`

**In plain words:** Gives the polynomial whose coefficient of x to the power k is the number of sets of k vertices such that each vertex is in the set or next to it.

**Call:** `ricemath.graphinvariants.domination_polynomial(g)` (single precision: `ricemath.graphinvariants.domination_polynomial_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 24 vertices |

**Result:** Struct with `degree` (`uint32`) and `coefficients` (1-by-33 struct array with `lo` `uint64` and `hi` `int64`). `coefficients(k+1)` is the coefficient of x^k. The values have no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is not valid, or it has more than 32 vertices. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.domination_polynomial(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
p = ricemath.graphinvariants.domination_polynomial(g);
disp(mat2str(double(typecast([p.coefficients(1:p.degree + 1).lo], 'int64'))));
```

```text
[0 0 4 4 1]
```

**Method:** Counts the dominating sets of each size over all vertex sets.

**Single precision:** `domination_polynomial_f32` takes the same inputs and gives the same type of result. The result is the same as for `domination_polynomial`.

### `domination_number`

**In plain words:** Gives the size of the smallest set of vertices such that each vertex is in the set or next to it.

**Call:** `ricemath.graphinvariants.domination_number(g)` (single precision: `ricemath.graphinvariants.domination_number_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 24 vertices |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is not valid, or it has more than 32 vertices. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.domination_number(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.domination_number(g)));
```

```text
2
```

**Method:** The lowest power of the domination polynomial with a coefficient above 0.

**Single precision:** `domination_number_f32` takes the same inputs and gives the same type of result. The result is the same as for `domination_number`.

### `independent_domination_number`

**In plain words:** Gives the size of the smallest set of vertices that has no edge inside it and that touches each other vertex.

**Call:** `ricemath.graphinvariants.independent_domination_number(g)` (single precision: `ricemath.graphinvariants.independent_domination_number_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is not valid, or it has more than 32 vertices. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.independent_domination_number(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.independent_domination_number(g)));
```

```text
2
```

**Method:** Searches the independent sets that dominate, and keeps the smallest.

**Single precision:** `independent_domination_number_f32` takes the same inputs and gives the same type of result. The result is the same as for `independent_domination_number`.

### `vertex_cover_number`

**In plain words:** Gives the size of the smallest set of vertices that touches every edge.

**Call:** `ricemath.graphinvariants.vertex_cover_number(g)` (single precision: `ricemath.graphinvariants.vertex_cover_number_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is not valid, or it has more than 32 vertices. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.vertex_cover_number(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.vertex_cover_number(g)));
```

```text
2
```

**Method:** The number of vertices minus the independence number.

**Single precision:** `vertex_cover_number_f32` takes the same inputs and gives the same type of result. The result is the same as for `vertex_cover_number`.

### `matching_number`

**In plain words:** Gives the size of the largest set of edges that share no vertex.

**Call:** `ricemath.graphinvariants.matching_number(g)` (single precision: `ricemath.graphinvariants.matching_number_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is not valid, or it has more than 32 vertices. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.matching_number(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.matching_number(g)));
```

```text
2
```

**Method:** The largest size of a matching.

**Single precision:** `matching_number_f32` takes the same inputs and gives the same type of result. The result is the same as for `matching_number`.

### `hosoya_index`

**In plain words:** Gives the number of matchings of the graph, with the empty matching included.

**Call:** `ricemath.graphinvariants.hosoya_index(g)` (single precision: `ricemath.graphinvariants.hosoya_index_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is not valid, or it has more than 32 vertices. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.hosoya_index(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
r = ricemath.graphinvariants.hosoya_index(g);
fprintf('%d\n', double(r.lo));
```

```text
5
```

**Method:** Sum of the matching counts over all sizes.

**Single precision:** `hosoya_index_f32` takes the same inputs and gives the same type of result. The result is the same as for `hosoya_index`.

### `edge_cover_number`

**In plain words:** Gives the size of the smallest set of edges that touches every vertex.

**Call:** `ricemath.graphinvariants.edge_cover_number(g)` (single precision: `ricemath.graphinvariants.edge_cover_number_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, with no isolated vertices |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is not valid, or it has more than 32 vertices. Or a vertex has no edge. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.edge_cover_number(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.edge_cover_number(g)));
```

```text
2
```

**Method:** The number of vertices minus the matching number.

**Single precision:** `edge_cover_number_f32` takes the same inputs and gives the same type of result. The result is the same as for `edge_cover_number`.

### `eccentricity`

**In plain words:** Gives, for one vertex, the length of the longest shortest path to any other vertex.

**Call:** `ricemath.graphinvariants.eccentricity(g, v)` (single precision: `ricemath.graphinvariants.eccentricity_f32(g, v)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, connected |
| `v` | double or single, whole number | none | Vertex index | integer 0 to g.n - 1 |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: `v` is not a vertex of the graph, or the graph is not connected. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.eccentricity(g, v)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.eccentricity(g, 0)));
```

```text
3
```

**Method:** Breadth-first search from the vertex.

**Single precision:** `eccentricity_f32` takes the same inputs and gives the same type of result. The result is the same as for `eccentricity`.

### `proper_colouring_count`

**In plain words:** Counts the ways to give each vertex one of `k` colours so that joined vertices have different colours.

**Call:** `ricemath.graphinvariants.proper_colouring_count(g, k)` (single precision: `ricemath.graphinvariants.proper_colouring_count_f32(g, k)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |
| `k` | double or single, whole number | edges | Number of labelled colours | integer 0 to 4294967295 |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is not valid, or it has more than 32 vertices. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.proper_colouring_count(g, k)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
r = ricemath.graphinvariants.proper_colouring_count(g, 3);
fprintf('%d\n', double(r.lo));
```

```text
24
```

**Method:** Evaluates the chromatic polynomial at `k`.

**Single precision:** `proper_colouring_count_f32` takes the same inputs and gives the same type of result. The result is the same as for `proper_colouring_count`.

### `walk_count`

**In plain words:** Counts the walks of `k` steps along edges. A walk may use an edge again.

**Call:** `ricemath.graphinvariants.walk_count(g, k)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |
| `k` | double or single, whole number | edges | Walk length in edges | integer 0 to 128 |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is not valid, or it has more than 32 vertices. Or `k` is above 128. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.walk_count(g, k)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
r = ricemath.graphinvariants.walk_count(g, 3);
fprintf('%d\n', double(r.lo));
```

```text
16
```

**Method:** Sums the entries of the k-th power of the adjacency matrix.

### `closed_walk_count`

**In plain words:** Counts the walks of `k` steps that end at the vertex where they started.

**Call:** `ricemath.graphinvariants.closed_walk_count(g, k)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |
| `k` | double or single, whole number | edges | Walk length in edges | integer 0 to 128 |

**Result:** Struct with `lo` and `hi`, both `uint64`. The value is `hi * 2^64 + lo`. A count has no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is not valid, or it has more than 32 vertices. Or `k` is above 128. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.closed_walk_count(g, k)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
r = ricemath.graphinvariants.closed_walk_count(g, 3);
fprintf('%d\n', double(r.lo));
```

```text
0
```

**Method:** Trace of the k-th power of the adjacency matrix.

### `center`

**In plain words:** Gives the set of vertices with the smallest eccentricity, as a bit set: bit v is 1 when vertex v is in the set.

**Call:** `ricemath.graphinvariants.center(g)` (single precision: `ricemath.graphinvariants.center_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** `uint32` bit set. Bit v is 1 when vertex v is in the set.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph has no vertex, or it is not connected. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.center(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.center(g)));
```

```text
6
```

**Method:** Compares the eccentricity of each vertex.

**Single precision:** `center_f32` takes the same inputs and gives the same type of result. The result is the same as for `center`.

### `periphery`

**In plain words:** Gives the set of vertices with the largest eccentricity, as a bit set: bit v is 1 when vertex v is in the set.

**Call:** `ricemath.graphinvariants.periphery(g)` (single precision: `ricemath.graphinvariants.periphery_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** `uint32` bit set. Bit v is 1 when vertex v is in the set.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph has no vertex, or it is not connected. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.periphery(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.periphery(g)));
```

```text
9
```

**Method:** Compares the eccentricity of each vertex.

**Single precision:** `periphery_f32` takes the same inputs and gives the same type of result. The result is the same as for `periphery`.

### `is_bipartite`

**In plain words:** Tells if the vertices can be split into two groups with no edge inside a group.

**Call:** `ricemath.graphinvariants.is_bipartite(g)` (single precision: `ricemath.graphinvariants.is_bipartite_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices |

**Result:** `int32`: 1 for yes, 0 for no.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is not valid, or it has more than 32 vertices. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.is_bipartite(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.is_bipartite(g)));
```

```text
1
```

**Method:** Two-colours the graph by breadth-first search.

**Single precision:** `is_bipartite_f32` takes the same inputs and gives the same type of result. The result is the same as for `is_bipartite`.

### `odd_girth`

**In plain words:** Gives the length of the shortest cycle with an odd number of edges.

**Call:** `ricemath.graphinvariants.odd_girth(g)` (single precision: `ricemath.graphinvariants.odd_girth_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, containing an odd cycle |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph has no odd cycle. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.odd_girth(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_cycle(5);
fprintf('%d\n', double(ricemath.graphinvariants.odd_girth(g)));
```

```text
5
```

**Method:** Breadth-first search for the shortest odd closed walk.

**Single precision:** `odd_girth_f32` takes the same inputs and gives the same type of result. The result is the same as for `odd_girth`.

### `hyper_wiener_index`

**In plain words:** Gives a distance sum: half the sum, over all pairs of vertices, of the distance plus the distance squared.

**Call:** `ricemath.graphinvariants.hyper_wiener_index(g)` (single precision: `ricemath.graphinvariants.hyper_wiener_index_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is empty or not connected, or the result does not fit in 64 bits. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.hyper_wiener_index(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.hyper_wiener_index(g)));
```

```text
15
```

**Method:** Sum over the pairs of (d + d squared) / 2.

**Single precision:** `hyper_wiener_index_f32` takes the same inputs and gives the same type of result. The result is the same as for `hyper_wiener_index`.

### `degree_distance`

**In plain words:** Gives the sum, over all pairs of vertices, of the distance times the sum of the two degrees.

**Call:** `ricemath.graphinvariants.degree_distance(g)` (single precision: `ricemath.graphinvariants.degree_distance_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is empty or not connected, or the result does not fit in 64 bits. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.degree_distance(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.degree_distance(g)));
```

```text
28
```

**Method:** Sum over the pairs of d(u,v) (deg u + deg v).

**Single precision:** `degree_distance_f32` takes the same inputs and gives the same type of result. The result is the same as for `degree_distance`.

### `gutman_index`

**In plain words:** Gives the sum, over all pairs of vertices, of the distance times the product of the two degrees.

**Call:** `ricemath.graphinvariants.gutman_index(g)` (single precision: `ricemath.graphinvariants.gutman_index_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, nonempty and connected |

**Result:** `uint64` count, no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph is empty or not connected, or the result does not fit in 64 bits. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.gutman_index(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
fprintf('%d\n', double(ricemath.graphinvariants.gutman_index(g)));
```

```text
19
```

**Method:** Sum over the pairs of d(u,v) deg u deg v.

**Single precision:** `gutman_index_f32` takes the same inputs and gives the same type of result. The result is the same as for `gutman_index`.

### `flow_polynomial`

**In plain words:** Gives the polynomial that counts the nowhere-zero flows of the graph.

**Call:** `ricemath.graphinvariants.flow_polynomial(g)` (single precision: `ricemath.graphinvariants.flow_polynomial_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, at most 24 edges |

**Result:** Struct with `degree` (`uint32`) and `coefficients` (1-by-33 struct array with `lo` `uint64` and `hi` `int64`). `coefficients(k+1)` is the coefficient of x^k. The values have no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph has more than 24 edges. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.flow_polynomial(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
p = ricemath.graphinvariants.flow_polynomial(g);
disp(mat2str(double(typecast([p.coefficients(1:p.degree + 1).lo], 'int64'))));
```

```text
[0]
```

**Method:** Evaluates the Tutte polynomial with a sign and a power of x.

**Single precision:** `flow_polynomial_f32` takes the same inputs and gives the same type of result. The result is the same as for `flow_polynomial`.

### `reliability_polynomial`

**In plain words:** Gives the chance that the graph stays connected when each edge works with a chance p, as a polynomial in p.

**Call:** `ricemath.graphinvariants.reliability_polynomial(g)` (single precision: `ricemath.graphinvariants.reliability_polynomial_f32(g)`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | struct from a graph function | none | Simple undirected graph | 0 to 32 vertices, at most 24 edges |

**Result:** Struct with `degree` (`uint32`) and `coefficients` (1-by-33 struct array with `lo` `uint64` and `hi` `int64`). `coefficients(k+1)` is the coefficient of x^k. The values have no unit.

**Errors:** `ricemath:graphinvariants:invalid_input` when an argument is not valid. `ricemath:graphinvariants:no_value` when there is no result. The cause: The graph has more than 24 edges. Correct the input. Catch it with `try ... catch err`, or use `[out, err] = ricemath.graphinvariants.reliability_polynomial(g)` to get the error as a struct.

**Example:**

```matlab
g = ricemath.graphinvariants.graph_path(4);
p = ricemath.graphinvariants.reliability_polynomial(g);
disp(mat2str(double(typecast([p.coefficients(1:p.degree + 1).lo], 'int64'))));
```

```text
[0 0 0 1]
```

**Method:** Evaluates the Tutte polynomial at the point that gives the all-terminal reliability.

**Single precision:** `reliability_polynomial_f32` takes the same inputs and gives the same type of result. The result is the same as for `reliability_polynomial`.

## Errors

A call can end in these ways:

- `ricemath:graphinvariants:invalid_input`: an argument is not valid. Examples: a graph with more than 32 vertices, a size that is not a whole number, a vertex number that does not exist. Correct the input.
- `ricemath:graphinvariants:no_value`: the input is valid but no result exists. Examples: the diameter of an empty graph, or a result that is too large for its type. Change the graph.
- `ricemath:graphinvariants:null_pointer`, `ricemath:graphinvariants:panic`, `ricemath:graphinvariants:unknown_error`: an internal fault. Report it on the issues page.

Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[out, err] = call(...)` returns `out = []` and a struct `err` with `status`, `code`, `kind_name`, `reason` and `message`. On success `err` is `[]`. A wrong shape or a wrong type of input still throws `ricemath:graphinvariants:invalid_input` in the two-output form.

## Number types

- Inputs may be `double` or `single`. They must be real and full, and the whole-number arguments must hold whole numbers.
- A graph is a struct. `n` is `uint32`. `adjacency` is a 1-by-32 `uint32` row; bit v of entry u is 1 when the edge {u,v} exists.
- A count is `uint64`, or a struct `lo` and `hi` (`uint64`) for 128-bit values. Keep both words. A conversion to `double` can lose digits above 2^53.
- A polynomial coefficient has `lo` (`uint64`) and `hi` (`int64`). The value is `hi * 2^64 + lo`.
- A spectrum is a column of `double`. The `_f32` functions give `single`.
- Calls on arrays of graphs or numbers broadcast, and keep the shape of the result.

## Accuracy

Counts and polynomial coefficients are exact whole numbers. A result that does not fit gives an error, not a wrong number. Spectra are decimal numbers. For each spectrum the results of the MEX file were compared bit by bit with the results of the Rust library, for `double` and for `single`. They agree exactly. The Rust library was compared with independent exact and high-precision values; its largest error for a spectrum is given on the page of the Rust library.

## Release notes

Newest first. Only changes that a MATLAB or Octave user can see are listed here. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-graph-invariants/blob/main/CHANGELOG.md).

**Unreleased** (in the repository, in no package registry)

- The MATLAB and Octave functions call every function of the C library, for `double` and for `single`.
- Build the MEX file from a checkout, as shown under Install.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-graph-invariants/issues).


## Technical notes

These notes are for people who maintain the binding.

### Status

The functions in `matlab/` wrap every current C export through one MEX gateway.
They are not published as an Octave package or on MATLAB File Exchange. The
package is a local binary distribution for the Octave ABI and platform used to
build its MEX file; rebuild it for another platform or Octave ABI.

### Build with Octave

From the repository root, with Rust, Octave 8 or newer and `mkoctfile` installed,
use the same native build commands as the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-graph-invariants-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_graph_invariants_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_graphinvariants_mex
```

In Octave, from that same directory:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
g = ricemath.graphinvariants.graph_path(4);
ricemath.graphinvariants.diameter(g)
addpath('matlab/pkg');
archive = build_pkg(tempname(), which('ricemath_graphinvariants_mex'));
pkg('install', '-local', archive);
rmpath('matlab/src', 'matlab/generated', 'target/matlab');
pkg('load', 'ricemath-graphinvariants');
```

`build_pkg(out_dir, mex_file)` returns the absolute path to
`ricemath-graphinvariants-0.1.1.tar.gz`. Its output directory must be outside the
checkout. It stages the source helpers, generated `+ricemath` namespace, prebuilt
MEX, DESCRIPTION, INDEX and both licence files under that directory, removes its
staging directory, and retains the archive. The INDEX lists the exports reported
by `python3 -I tools/matlab/gen_mex.py --list`; Python 3 is needed to build the
archive, but not to install or use it. Installation does not compile the gateway.
Remove the package with `pkg('uninstall', '-local', 'ricemath-graphinvariants')`.

### Build with MATLAB

Build the C static library with the cargo command above. On Linux, run this in
MATLAB from the repository root, then add the helper and generated paths:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_graph_invariants_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_graphinvariants_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

The gate does not run MATLAB: no MATLAB licence is available. MATLAB compilation
and `checkcode` are owner steps (D54). Adjust native library paths and system link
libraries for other platforms. `build_pkg` is an Octave packaging helper; MATLAB
uses the helper, generated namespace and its own MEX directly.

### API

Use the full namespace `ricemath.graphinvariants`. Table arguments are MATLAB
arguments, in order; C output buffers, lengths and detail pointers are managed by
the gateway. `g` is a graph struct; `n`, `a`, `b`, `r`, `c`, `d` and `k` are
nonnegative integral sizes or counts. The vertex argument `v` and edge
endpoints are zero-based.

Numeric inputs may be `double` or `single`; wrappers convert them to double for
C input validation. Inputs must be real and full. Ordinary functions broadcast
numeric and graph arrays by singleton expansion and preserve the resulting
shape. `graph_from_edges(n, edges)` takes scalar `n` and a row or column endpoint
vector `[u0 v0 u1 v1 ...]`, including `[]`. Spectra take one scalar graph and
return an ascending `n`-by-1 column, including a 0-by-1 column for an empty graph.
The optional spectrum `out_len` defaults to 32 and must be at least `g.n`.

Result layouts used below:

- **Graph**: `n` (`uint32`) and `adjacency` (1-by-32 `uint32`). Bit v of row u
  denotes edge {u,v}. At most 32 vertices; no loops or repeated edges. C validates
  symmetry, vertex range and zero unused rows on each graph-taking call.
- **U128**: `lo`, `hi`, both `uint64`. **I128**: `lo` (`uint64`), `hi` (`int64`).
  Both represent `hi * 2^64 + lo`. Keep the words to retain all bits; converting
  the value to double can lose integer precision above 2^53.
- **Poly**: `degree` (`uint32`), `coefficients` (1-by-33 I128 structs).
  `coefficients(k+1)` multiplies x^k; entries above the degree are zero.
- **Tutte**: `x_degree`, `y_degree` (`uint32`), `coefficients` (1-by-625 `uint64`).
  `coefficients(i*25+j+1)` multiplies x^i y^j, with fixed stride 25 and zeros
  outside the degrees. At most 24 edges.
- **Size/count**: `uint64`. **Spectrum**: `double`, or `single` for `_f32`.
  Exact `_f32` twins retain the same graph/integer result fields and bits.

All table calls support `out = call(...)` and `[out, err] = call(...)`.
The first form throws `ricemath:graphinvariants:<kind>` on a native failure,
including `invalid_input`, `no_value`, `null_pointer`, `panic`, and
`unknown_error`. The second returns `out = []` and the error struct; success has
`err = []`. An array call discards all partial results on failure. Shape, type,
and gateway argument validation can still throw `ricemath:graphinvariants:invalid_input`
in the two-output form.

An error has `status` and `code` (`int32`, equal), `kind_name`, `set`, `field`,
`reason` and `message`. `message` matches Rust Display text, such as
`no value: the graph has no vertices`. Optional `expected`, `found`, `index`,
`expected_value`, and `found_value` exist only when the corresponding `set` bit
is present; no current native error sets these bits. Codes encode the C input
position; see [C error details](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md#status-and-caller-owned-error-detail).
Checked exact overflow gives `no_value`; core size and exponential cost limits
apply through this binding too. See the [function limits](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md#find-a-function).

| C export | MATLAB call | Arguments | Result fields/type |
|---|---|---|---|
| `rm_graphinv_version` | `ricemath.graphinvariants.version()` | none | character vector |
| `rm_graphinv_error_kind` | `ricemath.graphinvariants.error_kind(code)` | code | int32 kind |
| `rm_graphinv_error_kind_name` | `ricemath.graphinvariants.error_kind_name(code)` | code | character vector |
| `rm_graphinv_graph_empty` | `ricemath.graphinvariants.graph_empty(n)` | n | Graph: n, adjacency |
| `rm_graphinv_graph_path` | `ricemath.graphinvariants.graph_path(n)` | n | Graph: n, adjacency |
| `rm_graphinv_graph_cycle` | `ricemath.graphinvariants.graph_cycle(n)` | n | Graph: n, adjacency |
| `rm_graphinv_graph_complete` | `ricemath.graphinvariants.graph_complete(n)` | n | Graph: n, adjacency |
| `rm_graphinv_graph_star` | `ricemath.graphinvariants.graph_star(n)` | n | Graph: n, adjacency |
| `rm_graphinv_graph_wheel` | `ricemath.graphinvariants.graph_wheel(n)` | n | Graph: n, adjacency |
| `rm_graphinv_graph_hypercube` | `ricemath.graphinvariants.graph_hypercube(d)` | d | Graph: n, adjacency |
| `rm_graphinv_graph_complete_bipartite` | `ricemath.graphinvariants.graph_complete_bipartite(a, b)` | a, b | Graph: n, adjacency |
| `rm_graphinv_graph_grid` | `ricemath.graphinvariants.graph_grid(r, c)` | r, c | Graph: n, adjacency |
| `rm_graphinv_graph_petersen` | `ricemath.graphinvariants.graph_petersen()` | none | Graph: n, adjacency |
| `rm_graphinv_graph_from_edges` | `ricemath.graphinvariants.graph_from_edges(n, edges)` | n, edges | Graph: n, adjacency |
| `rm_graphinv_adjacency_spectrum` | `ricemath.graphinvariants.adjacency_spectrum(g, out_len)` | g, [out_len] | double column |
| `rm_graphinv_adjacency_spectrum_f32` | `ricemath.graphinvariants.adjacency_spectrum_f32(g, out_len)` | g, [out_len] | single column |
| `rm_graphinv_laplacian_spectrum` | `ricemath.graphinvariants.laplacian_spectrum(g, out_len)` | g, [out_len] | double column |
| `rm_graphinv_laplacian_spectrum_f32` | `ricemath.graphinvariants.laplacian_spectrum_f32(g, out_len)` | g, [out_len] | single column |
| `rm_graphinv_signless_laplacian_spectrum` | `ricemath.graphinvariants.signless_laplacian_spectrum(g, out_len)` | g, [out_len] | double column |
| `rm_graphinv_signless_laplacian_spectrum_f32` | `ricemath.graphinvariants.signless_laplacian_spectrum_f32(g, out_len)` | g, [out_len] | single column |
| `rm_graphinv_normalized_laplacian_spectrum` | `ricemath.graphinvariants.normalized_laplacian_spectrum(g, out_len)` | g, [out_len] | double column |
| `rm_graphinv_normalized_laplacian_spectrum_f32` | `ricemath.graphinvariants.normalized_laplacian_spectrum_f32(g, out_len)` | g, [out_len] | single column |
| `rm_graphinv_characteristic_polynomial` | `ricemath.graphinvariants.characteristic_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_laplacian_characteristic_polynomial` | `ricemath.graphinvariants.laplacian_characteristic_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_chromatic_polynomial` | `ricemath.graphinvariants.chromatic_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_matching_polynomial` | `ricemath.graphinvariants.matching_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_independence_polynomial` | `ricemath.graphinvariants.independence_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_clique_polynomial` | `ricemath.graphinvariants.clique_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_tutte_polynomial` | `ricemath.graphinvariants.tutte_polynomial(g)` | g | Tutte: x_degree, y_degree, coefficients |
| `rm_graphinv_chromatic_number` | `ricemath.graphinvariants.chromatic_number(g)` | g | uint64 |
| `rm_graphinv_independence_number` | `ricemath.graphinvariants.independence_number(g)` | g | uint64 |
| `rm_graphinv_clique_number` | `ricemath.graphinvariants.clique_number(g)` | g | uint64 |
| `rm_graphinv_component_count` | `ricemath.graphinvariants.component_count(g)` | g | uint64 |
| `rm_graphinv_diameter` | `ricemath.graphinvariants.diameter(g)` | g | uint64 |
| `rm_graphinv_radius` | `ricemath.graphinvariants.radius(g)` | g | uint64 |
| `rm_graphinv_girth` | `ricemath.graphinvariants.girth(g)` | g | uint64 |
| `rm_graphinv_triangle_count` | `ricemath.graphinvariants.triangle_count(g)` | g | uint64 |
| `rm_graphinv_wiener_index` | `ricemath.graphinvariants.wiener_index(g)` | g | uint64 |
| `rm_graphinv_perfect_matching_count` | `ricemath.graphinvariants.perfect_matching_count(g)` | g | U128: lo, hi |
| `rm_graphinv_spanning_tree_count` | `ricemath.graphinvariants.spanning_tree_count(g)` | g | U128: lo, hi |
| `rm_graphinv_labeled_graph_count` | `ricemath.graphinvariants.labeled_graph_count(n)` | n | U128: lo, hi |
| `rm_graphinv_connected_labeled_graph_count` | `ricemath.graphinvariants.connected_labeled_graph_count(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_tree_count` | `ricemath.graphinvariants.labeled_tree_count(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_graph_count` | `ricemath.graphinvariants.unlabeled_graph_count(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_tree_count` | `ricemath.graphinvariants.unlabeled_tree_count(n)` | n | U128: lo, hi |
| `rm_graphinv_signless_laplacian_characteristic_polynomial` | `ricemath.graphinvariants.signless_laplacian_characteristic_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_distance_characteristic_polynomial` | `ricemath.graphinvariants.distance_characteristic_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_seidel_characteristic_polynomial` | `ricemath.graphinvariants.seidel_characteristic_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_line_graph` | `ricemath.graphinvariants.line_graph(g)` | g | Graph: n, adjacency |
| `rm_graphinv_line_graph_f32` | `ricemath.graphinvariants.line_graph_f32(g)` | g | Graph: n, adjacency |
| `rm_graphinv_chromatic_index` | `ricemath.graphinvariants.chromatic_index(g)` | g | uint64 |
| `rm_graphinv_chromatic_index_f32` | `ricemath.graphinvariants.chromatic_index_f32(g)` | g | uint64 |
| `rm_graphinv_acyclic_orientation_count` | `ricemath.graphinvariants.acyclic_orientation_count(g)` | g | U128: lo, hi |
| `rm_graphinv_acyclic_orientation_count_f32` | `ricemath.graphinvariants.acyclic_orientation_count_f32(g)` | g | U128: lo, hi |
| `rm_graphinv_labeled_rooted_tree_count` | `ricemath.graphinvariants.labeled_rooted_tree_count(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_rooted_tree_count_f32` | `ricemath.graphinvariants.labeled_rooted_tree_count_f32(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_forest_count` | `ricemath.graphinvariants.labeled_forest_count(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_forest_count_f32` | `ricemath.graphinvariants.labeled_forest_count_f32(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_rooted_tree_count` | `ricemath.graphinvariants.unlabeled_rooted_tree_count(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_rooted_tree_count_f32` | `ricemath.graphinvariants.unlabeled_rooted_tree_count_f32(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_connected_graph_count` | `ricemath.graphinvariants.unlabeled_connected_graph_count(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_connected_graph_count_f32` | `ricemath.graphinvariants.unlabeled_connected_graph_count_f32(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_forest_count` | `ricemath.graphinvariants.unlabeled_forest_count(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_forest_count_f32` | `ricemath.graphinvariants.unlabeled_forest_count_f32(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_even_graph_count` | `ricemath.graphinvariants.labeled_even_graph_count(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_even_graph_count_f32` | `ricemath.graphinvariants.labeled_even_graph_count_f32(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_bicoloured_graph_count` | `ricemath.graphinvariants.labeled_bicoloured_graph_count(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_bicoloured_graph_count_f32` | `ricemath.graphinvariants.labeled_bicoloured_graph_count_f32(n)` | n | U128: lo, hi |
| `rm_graphinv_domination_polynomial` | `ricemath.graphinvariants.domination_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_domination_polynomial_f32` | `ricemath.graphinvariants.domination_polynomial_f32(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_domination_number` | `ricemath.graphinvariants.domination_number(g)` | g | uint64 |
| `rm_graphinv_domination_number_f32` | `ricemath.graphinvariants.domination_number_f32(g)` | g | uint64 |
| `rm_graphinv_independent_domination_number` | `ricemath.graphinvariants.independent_domination_number(g)` | g | uint64 |
| `rm_graphinv_independent_domination_number_f32` | `ricemath.graphinvariants.independent_domination_number_f32(g)` | g | uint64 |
| `rm_graphinv_vertex_cover_number` | `ricemath.graphinvariants.vertex_cover_number(g)` | g | uint64 |
| `rm_graphinv_vertex_cover_number_f32` | `ricemath.graphinvariants.vertex_cover_number_f32(g)` | g | uint64 |
| `rm_graphinv_matching_number` | `ricemath.graphinvariants.matching_number(g)` | g | uint64 |
| `rm_graphinv_matching_number_f32` | `ricemath.graphinvariants.matching_number_f32(g)` | g | uint64 |
| `rm_graphinv_hosoya_index` | `ricemath.graphinvariants.hosoya_index(g)` | g | U128: lo, hi |
| `rm_graphinv_hosoya_index_f32` | `ricemath.graphinvariants.hosoya_index_f32(g)` | g | U128: lo, hi |
| `rm_graphinv_edge_cover_number` | `ricemath.graphinvariants.edge_cover_number(g)` | g | uint64 |
| `rm_graphinv_edge_cover_number_f32` | `ricemath.graphinvariants.edge_cover_number_f32(g)` | g | uint64 |
| `rm_graphinv_eccentricity` | `ricemath.graphinvariants.eccentricity(g, v)` | g, v | uint64 |
| `rm_graphinv_eccentricity_f32` | `ricemath.graphinvariants.eccentricity_f32(g, v)` | g, v | uint64 |
| `rm_graphinv_proper_colouring_count` | `ricemath.graphinvariants.proper_colouring_count(g, k)` | g, k | U128: lo, hi |
| `rm_graphinv_proper_colouring_count_f32` | `ricemath.graphinvariants.proper_colouring_count_f32(g, k)` | g, k | U128: lo, hi |
| `rm_graphinv_walk_count` | `ricemath.graphinvariants.walk_count(g, k)` | g, k | U128: lo, hi |
| `rm_graphinv_closed_walk_count` | `ricemath.graphinvariants.closed_walk_count(g, k)` | g, k | U128: lo, hi |
| `rm_graphinv_center` | `ricemath.graphinvariants.center(g)` | g | uint32 vertex bitset |
| `rm_graphinv_center_f32` | `ricemath.graphinvariants.center_f32(g)` | g | uint32 vertex bitset |
| `rm_graphinv_periphery` | `ricemath.graphinvariants.periphery(g)` | g | uint32 vertex bitset |
| `rm_graphinv_periphery_f32` | `ricemath.graphinvariants.periphery_f32(g)` | g | uint32 vertex bitset |
| `rm_graphinv_is_bipartite` | `ricemath.graphinvariants.is_bipartite(g)` | g | int32 (0 or 1) |
| `rm_graphinv_is_bipartite_f32` | `ricemath.graphinvariants.is_bipartite_f32(g)` | g | int32 (0 or 1) |
| `rm_graphinv_odd_girth` | `ricemath.graphinvariants.odd_girth(g)` | g | uint64 |
| `rm_graphinv_odd_girth_f32` | `ricemath.graphinvariants.odd_girth_f32(g)` | g | uint64 |
| `rm_graphinv_hyper_wiener_index` | `ricemath.graphinvariants.hyper_wiener_index(g)` | g | uint64 |
| `rm_graphinv_hyper_wiener_index_f32` | `ricemath.graphinvariants.hyper_wiener_index_f32(g)` | g | uint64 |
| `rm_graphinv_degree_distance` | `ricemath.graphinvariants.degree_distance(g)` | g | uint64 |
| `rm_graphinv_degree_distance_f32` | `ricemath.graphinvariants.degree_distance_f32(g)` | g | uint64 |
| `rm_graphinv_gutman_index` | `ricemath.graphinvariants.gutman_index(g)` | g | uint64 |
| `rm_graphinv_gutman_index_f32` | `ricemath.graphinvariants.gutman_index_f32(g)` | g | uint64 |
| `rm_graphinv_flow_polynomial` | `ricemath.graphinvariants.flow_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_flow_polynomial_f32` | `ricemath.graphinvariants.flow_polynomial_f32(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_reliability_polynomial` | `ricemath.graphinvariants.reliability_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_reliability_polynomial_f32` | `ricemath.graphinvariants.reliability_polynomial_f32(g)` | g | Poly: degree, coefficients |

The C exports `rm_graphinv_maximum_matching` and
`rm_graphinv_maximum_matching_f32` have no MATLAB wrappers yet; the gateway
generator skips their matching-pair output buffers.

### Bits

The gateway calls the same C functions as the other bindings. Unsuffixed spectra
compute in f64 and return double; `_f32` spectra compute in f32 and return single.
Input class does not select spectrum precision: select the function name.
Square roots go through the core's libm path. Tests compare spectrum bit patterns
with the Rust fixture runner (single values widen exactly to double for the
reference stream), and compare exact integer words, polynomial layouts, error
codes and fields. Binding replay establishes agreement with the core; the Rust
fixture tests supply independent mathematical validation.

### Lint and tests

Run `tools/gate.sh` from the repository root. Its last line must be `GATE GREEN`.
The MATLAB steps check generated wrappers with
`python3 -I tools/matlab/gen_mex.py --check`, run miss_hit `mh_style`, `mh_lint`
and `mh_metric` over `matlab/`, lint the gateway with GCC, clang-tidy and cppcheck
when installed, build the MEX, generate native fixture results and run every
`matlab/tests/test_*.m` through `matlab/tests/run_tests.m`. The fixture replay
checks every native reference row. The metric and Tutte exports added after the
native reference stream are listed in its explicit coverage exclusions. Their
C API unit tests and replay cover both ABI names. MATLAB tests finish in under
one minute.

Lint exceptions must use `%| pragma Justify(mh_metric, "<metric>", "<reason>");`
or `% mh:ignore_style -- <reason>`. The generated wrappers have their own
configuration; regenerate them rather than editing them.

To run just the Octave tests after building the MEX:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-graph-invariants-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_GRAPH_INVARIANTS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` checks the script and output below and names the first differing
output line. It also verifies that this document lists every export.
`test_pkg.m` builds the tarball outside the checkout, installs with a temporary
prefix and package list in a fresh Octave process, loads the package, verifies
that the MEX and wrapper resolve inside that prefix, makes a call and uninstalls.
`onCleanup` removes temporary folders even if a check fails.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
