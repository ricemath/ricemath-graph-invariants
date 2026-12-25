# ricemath-graph-invariants for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-graph-invariants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-graph-invariants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-graph-invariants/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-graph-invariants/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-graph-invariants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. The library counts and measures things in a graph. Most answers are exact whole numbers, with no rounding. You use it from a COBOL program.

## Install

You need GnuCOBOL 3 or later (the compiler `cobc`) and Rust with cargo. A COBOL program calls the C library, so you build that first.

```sh
git clone https://github.com/ricemath/ricemath-graph-invariants
cd ricemath-graph-invariants
cargo build --release -p ricemath-graph-invariants-capi
```

Copy the two files of the folder `cobol/copy` (`rm-const.cpy` and `rm-types.cpy`) or point `cobc` at that folder. Compile your program in free format with static calls, and link the C library:

```sh
cobc -x -free -fstatic-call -I cobol/copy -o demo cobol/example/demo.cob \
  -L target/release -Q "-Wl,--no-as-needed" -lricemath_graph_invariants_capi
LD_LIBRARY_PATH=target/release ./demo
```

These steps are for Linux.

## Example

Four towns are in a ring, joined by four roads. The program is in `cobol/example/demo.cob`.

```cobol
       COPY "rm-const.cpy".
       COPY "rm-types.cpy".
       ...
           CALL "rm_graphinv_graph_from_edges" USING
               BY VALUE WS-N BY REFERENCE WS-ROADS(1)
               BY VALUE WS-M BY REFERENCE RM-GRAPHINV-GRAPH
               RM-GRAPHINV-DETAIL RETURNING WS-STATUS
           CALL "rm_graphinv_spanning_tree_count" USING
               BY REFERENCE RM-GRAPHINV-GRAPH RM-GRAPHINV-U128
               RM-GRAPHINV-DETAIL RETURNING WS-STATUS
           CALL "rm_graphinv_diameter" USING
               BY REFERENCE RM-GRAPHINV-GRAPH WS-DIAMETER
               RM-GRAPHINV-DETAIL RETURNING WS-STATUS
```

Output:

```text
spanning trees: 4
diameter: 2
error: kind +0000000001 in n
```

The last line comes from a graph with 40 vertices: a graph may have at most 32.

## How to read an error

No function stops your program. Each one returns a status in `RETURNING`. `RM-GRAPHINV-OK` (0) means success. After an error, the outputs keep their old values.

- `CALL "rm_graphinv_error_kind" USING BY VALUE status RETURNING kind` gives the kind: `RM-GRAPHINV-INVALID-INPUT` (1), `RM-GRAPHINV-NO-VALUE` (2: the question has no answer, or the number is too big), `RM-GRAPHINV-NULL-POINTER`, `RM-GRAPHINV-PANIC` or `RM-GRAPHINV-UNKNOWN-ERROR`.
- Give the record `RM-GRAPHINV-DETAIL` as the last argument to learn more. `RM-DETAIL-FIELD` names the input (text that ends at the first `X"00"`), and `RM-DETAIL-REASON` gives the reason.

## Numbers

Results have no units: they are counts, lengths in edges, or coefficients. A big result comes as two 64-bit parts: `RM-U128-LO` and `RM-U128-HI` (value = HI * 2^64 + LO). A polynomial holds `RM-POLY-DEGREE` and the list `RM-POLY-LO` and `RM-POLY-HI`: element `i+1` belongs to the power `i`. A Tutte polynomial holds `RM-TUTTE-X`, `RM-TUTTE-Y` and `RM-TUTTE-COEFF`: the coefficient of x^i y^j is element `i * 25 + j + 1`. Sizes are `BINARY-DOUBLE UNSIGNED` and are passed `BY VALUE`. GnuCOBOL has no 128-bit number: use `COMPUTE value = HI * 18446744073709551616 + LO` in a field with 38 digits.

## Functions

Each function has the prefix `rm_graphinv_` and is a C function: you call it with `CALL` (a literal name, compiled with `-fstatic-call`). The `_f32` name of a function gives the same result for an exact function; for a spectrum it fills a list of `COMP-1`. A function that a language cannot offer is named here: COBOL offers all functions of the C library.

## Eigenvalues (spectra)

These functions give the eigenvalues of a matrix of the graph, from low to high.

### adjacency_spectrum

**In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 1 to 32 vertices. `out`: a list of decimal numbers (`COMP-2`; `COMP-1` for the `_f32` name), at least as long as the number of vertices.

**Result:** The number of values written, which is the number of vertices. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**COBOL:** `CALL "rm_graphinv_adjacency_spectrum" USING BY REFERENCE g BY REFERENCE out BY VALUE out_len BY REFERENCE count BY REFERENCE detail RETURNING status`

### laplacian_spectrum

**In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 1 to 32 vertices. `out`: a list of decimal numbers (`COMP-2`; `COMP-1` for the `_f32` name), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**COBOL:** `CALL "rm_graphinv_laplacian_spectrum" USING BY REFERENCE g BY REFERENCE out BY VALUE out_len BY REFERENCE count BY REFERENCE detail RETURNING status`

### signless_laplacian_spectrum

**In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 1 to 32 vertices. `out`: a list of decimal numbers (`COMP-2`; `COMP-1` for the `_f32` name), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**COBOL:** `CALL "rm_graphinv_signless_laplacian_spectrum" USING BY REFERENCE g BY REFERENCE out BY VALUE out_len BY REFERENCE count BY REFERENCE detail RETURNING status`

### normalized_laplacian_spectrum

**In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 1 to 32 vertices. `out`: a list of decimal numbers (`COMP-2`; `COMP-1` for the `_f32` name), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**COBOL:** `CALL "rm_graphinv_normalized_laplacian_spectrum" USING BY REFERENCE g BY REFERENCE out BY VALUE out_len BY REFERENCE count BY REFERENCE detail RETURNING status`

## Spanning trees

A spanning tree joins all vertices of a graph with no cycle.

### spanning_tree_count

**In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** the count is above the largest 128-bit whole number (for example, the complete graph on 32 vertices).

**COBOL:** `CALL "rm_graphinv_spanning_tree_count" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

## Characteristic polynomials

A characteristic polynomial holds the eigenvalues of a matrix as one exact polynomial.

### characteristic_polynomial

**In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**COBOL:** `CALL "rm_graphinv_characteristic_polynomial" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### laplacian_characteristic_polynomial

**In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**COBOL:** `CALL "rm_graphinv_laplacian_characteristic_polynomial" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

## Colouring

A proper colouring gives each vertex a colour, so that joined vertices have different colours.

### chromatic_polynomial

**In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 0 to 32 vertices.

**Result:** A polynomial in the number of colours, with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**COBOL:** `CALL "rm_graphinv_chromatic_polynomial" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### chromatic_number

**In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 0 to 32 vertices.

**Result:** A whole number of colours.

**It fails when:** it never fails for a valid graph.

**COBOL:** `CALL "rm_graphinv_chromatic_number" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

## Tutte polynomial

The Tutte polynomial is one polynomial that holds many counts of a graph.

### tutte_polynomial

**In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH` with 0 to 24 edges and at most 32 vertices.

**Result:** A polynomial in two variables, with whole-number coefficients.

**It fails when:** the graph has more than 24 edges.

**COBOL:** `CALL "rm_graphinv_tutte_polynomial" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

## Matchings

A matching is a set of edges that share no vertex.

### matching_polynomial

**In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**COBOL:** `CALL "rm_graphinv_matching_polynomial" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### perfect_matching_count

**In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**COBOL:** `CALL "rm_graphinv_perfect_matching_count" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

## Independent sets and cliques

An independent set has no edge between its vertices. A clique has all possible edges between its vertices.

### independence_polynomial

**In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**COBOL:** `CALL "rm_graphinv_independence_polynomial" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### clique_polynomial

**In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**COBOL:** `CALL "rm_graphinv_clique_polynomial" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### independence_number

**In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**COBOL:** `CALL "rm_graphinv_independence_number" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### clique_number

**In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**COBOL:** `CALL "rm_graphinv_clique_number" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

## Counting families of graphs

These functions count all graphs of one kind on `n` vertices. A labelled graph has named vertices. An unlabelled graph stays the same when you only rename the vertices.

### labeled_graph_count

**In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**COBOL:** `CALL "rm_graphinv_labeled_graph_count" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`

### connected_labeled_graph_count

**In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**COBOL:** `CALL "rm_graphinv_connected_labeled_graph_count" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`

### labeled_tree_count

**In plain words:** Tells you how many trees you can build on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 28.

**Result:** A whole number.

**It fails when:** `n` is above 28.

**COBOL:** `CALL "rm_graphinv_labeled_tree_count" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`

### unlabeled_graph_count

**In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**COBOL:** `CALL "rm_graphinv_unlabeled_graph_count" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`

### unlabeled_tree_count

**In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 84.

**Result:** A whole number.

**It fails when:** `n` is above 84.

**COBOL:** `CALL "rm_graphinv_unlabeled_tree_count" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`

## Distances and cycles

A distance is the fewest edges on a trip between two vertices.

### component_count

**In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** it never fails for a valid graph.

**COBOL:** `CALL "rm_graphinv_component_count" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### diameter

**In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**COBOL:** `CALL "rm_graphinv_diameter" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### radius

**In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**COBOL:** `CALL "rm_graphinv_radius" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### wiener_index

**In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number.

**It fails when:** the graph has no vertices, or the graph is not connected.

**COBOL:** `CALL "rm_graphinv_wiener_index" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### girth

**In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 0 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no cycle.

**COBOL:** `CALL "rm_graphinv_girth" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### triangle_count

**In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

**Inputs:** `g`: a `RM-GRAPHINV-GRAPH`, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**COBOL:** `CALL "rm_graphinv_triangle_count" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

## More functions

The `_f32` name of a function in this list gives the same exact result.

### signless_laplacian_characteristic_polynomial

**In plain words:** The exact polynomial whose roots are the signless Laplacian eigenvalues.

**Inputs:** a graph `g`. **Result:** `RM-GRAPHINV-POLY`.

**COBOL:** `CALL "rm_graphinv_signless_laplacian_characteristic_polynomial" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### distance_characteristic_polynomial

**In plain words:** The exact polynomial whose roots are the eigenvalues of the table of distances.

**Inputs:** a graph `g`. **Result:** `RM-GRAPHINV-POLY`.

**COBOL:** `CALL "rm_graphinv_distance_characteristic_polynomial" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### seidel_characteristic_polynomial

**In plain words:** The exact polynomial whose roots are the eigenvalues of the Seidel matrix.

**Inputs:** a graph `g`. **Result:** `RM-GRAPHINV-POLY`.

**COBOL:** `CALL "rm_graphinv_seidel_characteristic_polynomial" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### line_graph

**In plain words:** The graph whose vertices are the edges of `g`; two are joined when the edges share a vertex.

**Inputs:** a graph `g`. **Result:** `RM-GRAPHINV-GRAPH`.

**COBOL:** `CALL "rm_graphinv_line_graph" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### chromatic_index

**In plain words:** The fewest colours for the edges, so that edges at one vertex differ.

**Inputs:** a graph `g`. **Result:** `BINARY-DOUBLE UNSIGNED`.

**COBOL:** `CALL "rm_graphinv_chromatic_index" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### acyclic_orientation_count

**In plain words:** The number of ways to direct all edges with no directed cycle.

**Inputs:** a graph `g`. **Result:** `RM-GRAPHINV-U128`.

**COBOL:** `CALL "rm_graphinv_acyclic_orientation_count" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### labeled_rooted_tree_count

**In plain words:** The number of labeled trees with a root, on `n` vertices.

**Inputs:** a number of vertices `n`. **Result:** `RM-GRAPHINV-U128`.

**COBOL:** `CALL "rm_graphinv_labeled_rooted_tree_count" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`

### labeled_forest_count

**In plain words:** The number of labeled graphs with no cycle, on `n` vertices.

**Inputs:** a number of vertices `n`. **Result:** `RM-GRAPHINV-U128`.

**COBOL:** `CALL "rm_graphinv_labeled_forest_count" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`

### unlabeled_rooted_tree_count

**In plain words:** The number of different rooted tree shapes on `n` vertices.

**Inputs:** a number of vertices `n`. **Result:** `RM-GRAPHINV-U128`.

**COBOL:** `CALL "rm_graphinv_unlabeled_rooted_tree_count" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`

### unlabeled_connected_graph_count

**In plain words:** The number of different connected graph shapes on `n` vertices.

**Inputs:** a number of vertices `n`. **Result:** `RM-GRAPHINV-U128`.

**COBOL:** `CALL "rm_graphinv_unlabeled_connected_graph_count" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`

### unlabeled_forest_count

**In plain words:** The number of different shapes with no cycle on `n` vertices.

**Inputs:** a number of vertices `n`. **Result:** `RM-GRAPHINV-U128`.

**COBOL:** `CALL "rm_graphinv_unlabeled_forest_count" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`

### labeled_even_graph_count

**In plain words:** The number of labeled graphs on `n` vertices in which each degree is even.

**Inputs:** a number of vertices `n`. **Result:** `RM-GRAPHINV-U128`.

**COBOL:** `CALL "rm_graphinv_labeled_even_graph_count" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`

### labeled_bicoloured_graph_count

**In plain words:** The number of labeled graphs on `n` vertices with a proper colouring in two colours.

**Inputs:** a number of vertices `n`. **Result:** `RM-GRAPHINV-U128`.

**COBOL:** `CALL "rm_graphinv_labeled_bicoloured_graph_count" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`

### domination_polynomial

**In plain words:** Counts the dominating sets of each size. A dominating set has or touches each vertex.

**Inputs:** a graph `g`. **Result:** `RM-GRAPHINV-POLY`.

**COBOL:** `CALL "rm_graphinv_domination_polynomial" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### domination_number

**In plain words:** The size of the smallest dominating set.

**Inputs:** a graph `g`. **Result:** `BINARY-DOUBLE UNSIGNED`.

**COBOL:** `CALL "rm_graphinv_domination_number" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### independent_domination_number

**In plain words:** The size of the smallest dominating set with no edge inside it.

**Inputs:** a graph `g`. **Result:** `BINARY-DOUBLE UNSIGNED`.

**COBOL:** `CALL "rm_graphinv_independent_domination_number" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### vertex_cover_number

**In plain words:** The fewest vertices that touch each edge.

**Inputs:** a graph `g`. **Result:** `BINARY-DOUBLE UNSIGNED`.

**COBOL:** `CALL "rm_graphinv_vertex_cover_number" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### matching_number

**In plain words:** The most edges that share no vertex.

**Inputs:** a graph `g`. **Result:** `BINARY-DOUBLE UNSIGNED`.

**COBOL:** `CALL "rm_graphinv_matching_number" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### hosoya_index

**In plain words:** The number of matchings, the empty one included.

**Inputs:** a graph `g`. **Result:** `RM-GRAPHINV-U128`.

**COBOL:** `CALL "rm_graphinv_hosoya_index" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### edge_cover_number

**In plain words:** The fewest edges that touch each vertex.

**Inputs:** a graph `g`. **Result:** `BINARY-DOUBLE UNSIGNED`.

**COBOL:** `CALL "rm_graphinv_edge_cover_number" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### center

**In plain words:** The vertices with the smallest eccentricity. Bit `v` of the result is vertex `v`.

**Inputs:** a graph `g`. **Result:** `BINARY-LONG`.

**COBOL:** `CALL "rm_graphinv_center" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### periphery

**In plain words:** The vertices with the largest eccentricity. Bit `v` of the result is vertex `v`.

**Inputs:** a graph `g`. **Result:** `BINARY-LONG`.

**COBOL:** `CALL "rm_graphinv_periphery" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### is_bipartite

**In plain words:** 1 when two colours are enough, else 0.

**Inputs:** a graph `g`. **Result:** `BINARY-LONG`.

**COBOL:** `CALL "rm_graphinv_is_bipartite" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### odd_girth

**In plain words:** The length of the shortest cycle of odd length.

**Inputs:** a graph `g`. **Result:** `BINARY-DOUBLE UNSIGNED`.

**COBOL:** `CALL "rm_graphinv_odd_girth" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### hyper_wiener_index

**In plain words:** Half the sum of d + d*d over all pairs of vertices, with d the distance.

**Inputs:** a graph `g`. **Result:** `BINARY-DOUBLE`.

**COBOL:** `CALL "rm_graphinv_hyper_wiener_index" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### degree_distance

**In plain words:** The sum over pairs of vertices of distance times the sum of the two degrees.

**Inputs:** a graph `g`. **Result:** `BINARY-DOUBLE`.

**COBOL:** `CALL "rm_graphinv_degree_distance" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### gutman_index

**In plain words:** The sum over pairs of vertices of distance times the product of the two degrees.

**Inputs:** a graph `g`. **Result:** `BINARY-DOUBLE`.

**COBOL:** `CALL "rm_graphinv_gutman_index" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### flow_polynomial

**In plain words:** Counts the flows with no zero value on the edges, for each number of values.

**Inputs:** a graph `g`. **Result:** `RM-GRAPHINV-POLY`.

**COBOL:** `CALL "rm_graphinv_flow_polynomial" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### reliability_polynomial

**In plain words:** The chance that the graph stays connected, as a polynomial in the chance that an edge works.

**Inputs:** a graph `g`. **Result:** `RM-GRAPHINV-POLY`.

**COBOL:** `CALL "rm_graphinv_reliability_polynomial" USING BY REFERENCE g BY REFERENCE out BY REFERENCE detail RETURNING status`

### eccentricity

**In plain words:** The distance from vertex `v` to the vertex farthest from it.

**Inputs:** a graph `g`. **Result:** `BINARY-DOUBLE UNSIGNED`.

**COBOL:** `CALL "rm_graphinv_eccentricity" USING BY REFERENCE g BY VALUE v BY REFERENCE out BY REFERENCE detail RETURNING status`

### maximum_matching

**In plain words:** A largest set of edges that share no vertex. `out` gets the two ends of each edge; `out_len` is the room in pairs.

**Inputs:** a graph `g`. **Result:** `count` pairs.

**COBOL:** `CALL "rm_graphinv_maximum_matching" USING BY REFERENCE g BY REFERENCE out BY VALUE out_len BY REFERENCE count BY REFERENCE detail RETURNING status`

### proper_colouring_count

**In plain words:** The number of proper colourings with `k` colours.

**Inputs:** a graph `g`. **Result:** `RM-GRAPHINV-U128`.

**COBOL:** `CALL "rm_graphinv_proper_colouring_count" USING BY REFERENCE g BY VALUE k BY REFERENCE out BY REFERENCE detail RETURNING status`

### walk_count

**In plain words:** The number of walks of `k` steps (`k` at most 128).

**Inputs:** a graph `g`. **Result:** `RM-GRAPHINV-U128`.

**COBOL:** `CALL "rm_graphinv_walk_count" USING BY REFERENCE g BY VALUE k BY REFERENCE out BY REFERENCE detail RETURNING status`

### closed_walk_count

**In plain words:** The number of walks of `k` steps that end where they start (`k` at most 128).

**Inputs:** a graph `g`. **Result:** `RM-GRAPHINV-U128`.

**COBOL:** `CALL "rm_graphinv_closed_walk_count" USING BY REFERENCE g BY VALUE k BY REFERENCE out BY REFERENCE detail RETURNING status`

## Building graphs

Vertices are numbered from 0. A graph has at most 32 vertices. Sizes are `BINARY-DOUBLE UNSIGNED`. `edges` holds two vertex numbers for each edge; `edge_count` is the number of edges.

- `CALL "rm_graphinv_graph_empty" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`
- `CALL "rm_graphinv_graph_path" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`
- `CALL "rm_graphinv_graph_cycle" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`
- `CALL "rm_graphinv_graph_complete" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`
- `CALL "rm_graphinv_graph_star" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`
- `CALL "rm_graphinv_graph_wheel" USING BY VALUE n BY REFERENCE out BY REFERENCE detail RETURNING status`
- `CALL "rm_graphinv_graph_hypercube" USING BY VALUE d BY REFERENCE out BY REFERENCE detail RETURNING status`
- `CALL "rm_graphinv_graph_complete_bipartite" USING BY VALUE a BY VALUE b BY REFERENCE out BY REFERENCE detail RETURNING status`
- `CALL "rm_graphinv_graph_grid" USING BY VALUE r BY VALUE c BY REFERENCE out BY REFERENCE detail RETURNING status`
- `CALL "rm_graphinv_graph_petersen" USING BY REFERENCE out BY REFERENCE detail RETURNING status`
- `CALL "rm_graphinv_graph_from_edges" USING BY VALUE n BY REFERENCE edges BY VALUE edge_count BY REFERENCE out BY REFERENCE detail RETURNING status`

## Release notes

### 0.1.2

- First COBOL package: the copybooks `rm-const.cpy` and `rm-types.cpy`, an example and tests that run against the C library.

## Source

[The source folder](https://github.com/ricemath/ricemath-graph-invariants/tree/main/cobol)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
