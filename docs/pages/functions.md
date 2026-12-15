# ricemath-graph-invariants

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. Roads and towns, computers and cables, or people and friendships are all graphs. The library counts and measures things in a graph. Engineers, scientists and students use it. Most answers are exact whole numbers, with no rounding. Here is one example. Take 4 towns in a ring, joined by 4 roads. The library tells you that there are 4 ways to keep all towns joined with only 3 roads. It also tells you that the two farthest towns are 2 roads apart.

## Words to know

- **Graph:** a set of points (vertices) and links (edges) between some pairs of them.
- **Vertex:** one point of a graph. This library numbers the vertices 0, 1, 2, and so on.
- **Edge:** a link between two vertices.
- **Degree:** the number of edges at a vertex.
- **Connected:** you can go from each vertex to each other vertex along edges.
- **Cycle:** a path along edges that comes back to its start.
- **Tree:** a connected graph with no cycle.
- **Spanning tree:** a tree that uses all vertices of a graph and some of its edges.
- **Matrix:** a table of numbers.
- **Adjacency matrix:** a table with 1 where two vertices are joined and 0 where they are not.
- **Laplacian matrix:** the adjacency table with the degrees on the diagonal and with minus signs for the joins.
- **Eigenvalue:** a special number that a matrix gives. The list of them is the spectrum.
- **Polynomial:** a sum of powers of a variable, each with a number in front. The numbers in front are the coefficients.
- **Matching:** a set of edges that share no vertex.
- **Independent set:** a set of vertices with no edge between any two of them.
- **Clique:** a set of vertices that are all joined to each other.
- **Colouring:** a colour for each vertex, so that joined vertices have different colours.
- **Exact:** the result is a whole number or a whole-number polynomial, with no rounding.

Each function takes a graph of at most 32 vertices. Spectra are decimal numbers (`f32` or `f64`). All other results are exact.

## Eigenvalues (spectra)

These functions give the eigenvalues of a matrix of the graph, from low to high.

### adjacency_spectrum

**In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written, which is the number of vertices. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Method:** Cyclic Jacobi iteration.

### laplacian_spectrum

**In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Method:** Cyclic Jacobi iteration.

### signless_laplacian_spectrum

**In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Method:** Cyclic Jacobi iteration.

### normalized_laplacian_spectrum

**In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Method:** Cyclic Jacobi iteration.

## Spanning trees

A spanning tree joins all vertices of a graph with no cycle.

### spanning_tree_count

**In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** the count is above the largest 128-bit whole number (for example, the complete graph on 32 vertices).

**Method:** Determinant of a reduced Laplacian matrix, with three prime moduli (the matrix-tree theorem).

## Characteristic polynomials

A characteristic polynomial holds the eigenvalues of a matrix as one exact polynomial.

### characteristic_polynomial

**In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**Method:** Faddeev-LeVerrier recursion.

### laplacian_characteristic_polynomial

**In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**Method:** Faddeev-LeVerrier recursion.

## Colouring

A proper colouring gives each vertex a colour, so that joined vertices have different colours.

### chromatic_polynomial

**In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial in the number of colours, with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Method:** Deletion and contraction of edges.

### chromatic_number

**In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of colours.

**It fails when:** it never fails for a valid graph.

**Method:** Search for the smallest number of colours that works.

## Tutte polynomial

The Tutte polynomial is one polynomial that holds many counts of a graph.

### tutte_polynomial

**In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

**Inputs:** `g`: a graph with 0 to 24 edges and at most 32 vertices.

**Result:** A polynomial in two variables, with whole-number coefficients.

**It fails when:** the graph has more than 24 edges.

**Method:** Deletion and contraction of edges.

## Matchings

A matching is a set of edges that share no vertex.

### matching_polynomial

**In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Method:** Recursion on edges and vertices.

### perfect_matching_count

**In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**Method:** Recursion on sets of vertices.

## Independent sets and cliques

An independent set has no edge between its vertices. A clique has all possible edges between its vertices.

### independence_polynomial

**In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Method:** Recursion on vertices.

### clique_polynomial

**In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Method:** Recursion on vertices.

### independence_number

**In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**Method:** Search over sets of vertices.

### clique_number

**In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**Method:** Search over sets of vertices.

## Counting families of graphs

These functions count all graphs of one kind on `n` vertices. A labelled graph has named vertices. An unlabelled graph stays the same when you only rename the vertices.

### labeled_graph_count

**In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Method:** The formula 2 to the power of n(n-1)/2.

### connected_labeled_graph_count

**In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Method:** A recurrence over the sizes of the pieces.

### labeled_tree_count

**In plain words:** Tells you how many trees you can build on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 28.

**Result:** A whole number.

**It fails when:** `n` is above 28.

**Method:** Cayley's formula: n to the power of n-2.

### unlabeled_graph_count

**In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Method:** Counting by the cycle types of the renamings of vertices.

### unlabeled_tree_count

**In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 84.

**Result:** A whole number.

**It fails when:** `n` is above 84.

**Method:** Counting of rooted trees, then a correction for the root.

## Distances and cycles

A distance is the fewest edges on a trip between two vertices.

### component_count

**In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** it never fails for a valid graph.

**Method:** Search from each vertex that is not yet reached.

### diameter

**In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Method:** Breadth-first search from each vertex.

### radius

**In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Method:** Breadth-first search from each vertex.

### wiener_index

**In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Method:** Breadth-first search from each vertex.

### girth

**In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no cycle.

**Method:** Breadth-first search from each vertex.

### triangle_count

**In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**Method:** Count of shared neighbours on each edge.

## Building graphs

These methods of `Graph` make the input for the functions above.

### Graph::empty

**In plain words:** Makes a graph with `n` vertices and no edge. Use it as a start, then add edges.

**Inputs:** `n`: a count of vertices, from 0 to 32.

**Result:** A graph.

**It fails when:** `n` is above 32.

**Method:** Checks `n`, then fills a fixed table with no edge.

### Graph::from_edges

**In plain words:** Makes a graph from a list of pairs of vertices. Use it to enter your own network.

**Inputs:** `n`: a count of vertices, from 0 to 32. `edges`: a list of pairs of vertex numbers. Each number is from 0 to `n` minus 1.

**Result:** A graph.

**It fails when:** `n` is above 32, a vertex number is `n` or more, or a pair joins a vertex to itself.

**Method:** Checks each pair, then sets the edge in a fixed table.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
