# graphinv for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-graph-invariants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. Roads and towns, computers and cables, or people and friendships are all graphs. The library counts and measures things in a graph. Engineers, scientists and students use it. Most answers are exact whole numbers, with no rounding.

## Install

You need R 4.0 or later, a C compiler, and the C library of this repository. Build it, then install the package:

```sh
cargo build --release -p ricemath-graph-invariants-capi
export RICEMATH_CAPI_INCLUDE=$PWD/capi/include
export RICEMATH_CAPI_LIB=$PWD/target/release/libricemath_graph_invariants_capi.a
R CMD INSTALL r
```

Then load the package in R:

```r
library(graphinv)
```

The package is on this site only. You build it yourself.

## Quick start

This program uses the Petersen graph, a well known graph with 10 vertices.

```r
library(graphinv)
g <- graph_petersen()
cat("spanning_tree_count:", spanning_tree_count(g), "\n")
cat("chromatic_number:", chromatic_number(g), "\n")
cat("girth:", girth(g), "\n")
```

```text
spanning_tree_count: 2000
chromatic_number: 3
girth: 5
```

## How to read an error

When a function cannot give a result, it raises an R error of class `graphinv_error`. Your R session goes on. The error holds `kind`, `kind_name`, `field` and `reason`. An empty graph has no diameter, so this call fails:

```r
tryCatch(diameter(graph_empty(0)),
         graphinv_error = function(e) cat("diameter(empty):", e$kind_name, e$reason, "\n"))
```

Use `graphinv_try(name, graph, args)` to get the status and the error as a list, with no error raised.

## Functions

Each function takes a graph of at most 32 vertices. A graph is a plain numeric vector. Make one with `graph_empty(n)`, `graph_path(n)`, `graph_cycle(n)`, `graph_complete(n)`, `graph_star(n)`, `graph_wheel(n)`, `graph_hypercube(d)`, `graph_complete_bipartite(a, b)`, `graph_grid(r, c)`, `graph_petersen()` or `graph_from_edges(n, edges)`. Vertices count from 0.

Large whole numbers do not fit an R number, so they come back as text in decimal digits (for example `"2000"`). A polynomial comes back as a text vector of coefficients, from the constant term up. The Tutte polynomial comes back as the two degrees, then the coefficients in rows. Spectra come back as a numeric vector, from low to high. The `_f32` form of each spectrum function uses 32-bit floats.

### adjacency_spectrum

**In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

**Call:** `adjacency_spectrum(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 1 to 32 vertices. `capacity` (optional): how many values to give. It defaults to the number of vertices.

**Result:** A numeric vector, from low to high, one value for each vertex.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

### laplacian_spectrum

**In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

**Call:** `laplacian_spectrum(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 1 to 32 vertices. `capacity` (optional): how many values to give. It defaults to the number of vertices.

**Result:** A numeric vector, from low to high, one value for each vertex.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

### signless_laplacian_spectrum

**In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

**Call:** `signless_laplacian_spectrum(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 1 to 32 vertices. `capacity` (optional): how many values to give. It defaults to the number of vertices.

**Result:** A numeric vector, from low to high, one value for each vertex.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

### normalized_laplacian_spectrum

**In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

**Call:** `normalized_laplacian_spectrum(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 1 to 32 vertices. `capacity` (optional): how many values to give. It defaults to the number of vertices.

**Result:** A numeric vector, from low to high, one value for each vertex.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

### spanning_tree_count

**In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

**Call:** `spanning_tree_count(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** the count is above the largest 128-bit whole number (for example, the complete graph on 32 vertices).

### characteristic_polynomial

**In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

**Call:** `characteristic_polynomial(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

### laplacian_characteristic_polynomial

**In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

**Call:** `laplacian_characteristic_polynomial(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

### chromatic_polynomial

**In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

**Call:** `chromatic_polynomial(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial in the number of colours, with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

### chromatic_number

**In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

**Call:** `chromatic_number(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of colours.

**It fails when:** it never fails for a valid graph.

### tutte_polynomial

**In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

**Call:** `tutte_polynomial(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph with 0 to 24 edges and at most 32 vertices.

**Result:** A polynomial in two variables, with whole-number coefficients.

**It fails when:** the graph has more than 24 edges.

### matching_polynomial

**In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

**Call:** `matching_polynomial(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

### perfect_matching_count

**In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

**Call:** `perfect_matching_count(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

### independence_polynomial

**In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

**Call:** `independence_polynomial(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

### clique_polynomial

**In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

**Call:** `clique_polynomial(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

### independence_number

**In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

**Call:** `independence_number(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

### clique_number

**In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

**Call:** `clique_number(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

### labeled_graph_count

**In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

**Call:** `labeled_graph_count(g)` in R. The graph `g` is the first input.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

### connected_labeled_graph_count

**In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

**Call:** `connected_labeled_graph_count(g)` in R. The graph `g` is the first input.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

### labeled_tree_count

**In plain words:** Tells you how many trees you can build on `n` named vertices.

**Call:** `labeled_tree_count(g)` in R. The graph `g` is the first input.

**Inputs:** `n`: a count of vertices, from 0 to 28.

**Result:** A whole number.

**It fails when:** `n` is above 28.

### unlabeled_graph_count

**In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

**Call:** `unlabeled_graph_count(g)` in R. The graph `g` is the first input.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

### unlabeled_tree_count

**In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

**Call:** `unlabeled_tree_count(g)` in R. The graph `g` is the first input.

**Inputs:** `n`: a count of vertices, from 0 to 84.

**Result:** A whole number.

**It fails when:** `n` is above 84.

### component_count

**In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

**Call:** `component_count(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** it never fails for a valid graph.

### diameter

**In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

**Call:** `diameter(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

### radius

**In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

**Call:** `radius(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

### wiener_index

**In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

**Call:** `wiener_index(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number.

**It fails when:** the graph has no vertices, or the graph is not connected.

### girth

**In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

**Call:** `girth(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no cycle.

### triangle_count

**In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

**Call:** `triangle_count(g)` in R. The graph `g` is the first input.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

### Graph::empty

**In plain words:** Makes a graph with `n` vertices and no edge. Use it as a start, then add edges.

**Call:** `Graph::empty(g)` in R. The graph `g` is the first input.

**Inputs:** `n`: a count of vertices, from 0 to 32.

**Result:** A graph.

**It fails when:** `n` is above 32.

### Graph::from_edges

**In plain words:** Makes a graph from a list of pairs of vertices. Use it to enter your own network.

**Call:** `Graph::from_edges(g)` in R. The graph `g` is the first input.

**Inputs:** `n`: a count of vertices, from 0 to 32. `edges`: a list of pairs of vertex numbers. Each number is from 0 to `n` minus 1.

**Result:** A graph.

**It fails when:** `n` is above 32, a vertex number is `n` or more, or a pair joins a vertex to itself.

## Release notes

Newest first. Only changes that an R user can see are here.

### 0.1.1

- All the invariant functions of the Rust crate, called from R.
- Large exact results are text in decimal digits. Spectra are R numbers.

The full list is in [the changelog](https://github.com/ricemath/ricemath-graph-invariants/blob/main/CHANGELOG.md).

## Source

The source folder is [r](https://github.com/ricemath/ricemath-graph-invariants/tree/main/r).

## Help

To ask a question or report a fault, open an issue at [the issues page](https://github.com/ricemath/ricemath-graph-invariants/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

<!-- user-page -->
