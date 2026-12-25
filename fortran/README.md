# ricemath-graph-invariants for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-graph-invariants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-graph-invariants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-graph-invariants/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-graph-invariants/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-graph-invariants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. The library counts and measures things in a graph. Most answers are exact whole numbers, with no rounding. You use it from a Fortran program.

## Install

You need gfortran, fpm (the Fortran package manager) and Rust with cargo. The Fortran module calls the C library, so you build that first.

```sh
git clone https://github.com/ricemath/ricemath-graph-invariants
cd ricemath-graph-invariants
cargo build --release -p ricemath-graph-invariants-capi
```

In the `fpm.toml` of your program, add:

```toml
[dependencies]
ricemath_graphinv = { path = "../ricemath-graph-invariants/fortran" }
```

Then tell fpm where the C library is:

```sh
export LD_LIBRARY_PATH=$PWD/../ricemath-graph-invariants/target/release
fpm run --link-flag "-L$LD_LIBRARY_PATH"
```

These steps are for Linux.

## Example

Four towns are in a ring, joined by four roads.

```fortran
program demo
  use, intrinsic :: iso_c_binding
  use ricemath_graphinv
  implicit none
  ! Four towns in a ring, joined by four roads.
  integer(c_size_t), parameter :: roads(8) = [0, 1, 1, 2, 2, 3, 3, 0]
  type(rm_graphinv_graph) :: g
  type(rm_graphinv_u128) :: trees
  type(rm_graphinv_error_detail) :: detail
  integer(c_size_t) :: diameter
  integer(c_int32_t) :: status

  status = rm_graphinv_graph_from_edges(4_c_size_t, roads, 4_c_size_t, g)
  if (status /= RM_GRAPHINV_OK) error stop 'cannot build the graph'
  status = rm_graphinv_spanning_tree_count(g, trees)
  if (status /= RM_GRAPHINV_OK) error stop 'cannot count'
  status = rm_graphinv_diameter(g, diameter)
  if (status /= RM_GRAPHINV_OK) error stop 'cannot measure'
  print '(2a)', 'spanning trees: ', rm_graphinv_u128_string(trees)
  print '(a, i0)', 'diameter: ', diameter

  ! A graph may have at most 32 vertices.
  status = rm_graphinv_graph_path(40_c_size_t, g, detail)
  if (status /= RM_GRAPHINV_OK) then
    print '(4a)', 'error: ', rm_graphinv_error_kind_name(status), ' in ', &
      rm_graphinv_string(detail%field)
  end if
end program
```

Output:

```text
spanning trees: 4
diameter: 2
error: invalid_input in n
```

To run this example, go to the folder `fortran` and type `fpm run --example demo --link-flag "-L$PWD/../target/release"`, with `LD_LIBRARY_PATH` set to `$PWD/../target/release`.

## How to read an error

No function stops your program. Each one gives back a status. `RM_GRAPHINV_OK` (0) means success. After an error, the outputs keep their old values.

- `rm_graphinv_error_kind(status)` gives the kind: `RM_GRAPHINV_INVALID_INPUT`, `RM_GRAPHINV_NO_VALUE` (the question has no answer, or the number is too big), `RM_GRAPHINV_NULL_POINTER`, `RM_GRAPHINV_PANIC` or `RM_GRAPHINV_UNKNOWN_ERROR`.
- `rm_graphinv_error_kind_name(status)` gives the kind as text.
- Give a `type(rm_graphinv_error_detail)` as the last argument to learn more. `rm_graphinv_string(detail%field)` names the input, and `rm_graphinv_string(detail%reason)` gives the reason.

## Numbers

Results have no units: they are counts, lengths in edges, or coefficients. Fortran has no unsigned integers, so large results come as two 64-bit parts. `rm_graphinv_u128_string` and `rm_graphinv_i128_string` turn them into decimal text. A polynomial holds `degree` and `coefficients`: `coefficients(i+1)` belongs to the power `i`. A Tutte polynomial holds `x_degree`, `y_degree` and `coefficients`: the term x^i y^j is at `coefficients(i*25+j+1)`. `rm_graphinv_version()` gives the version of the C library.

## Functions

Each function has the prefix `rm_graphinv_` in Fortran. `[, detail]` is optional.

## Eigenvalues (spectra)

These functions give the eigenvalues of a matrix of the graph, from low to high.

### adjacency_spectrum

**In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 1 to 32 vertices. `out`: a list of decimal numbers (`real(c_double)`; `real(c_float)` for the `_f32` name), at least as long as the number of vertices.

**Result:** The number of values written, which is the number of vertices. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Fortran:** `status = rm_graphinv_adjacency_spectrum(g, out, out_len, count [, detail])`

### laplacian_spectrum

**In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 1 to 32 vertices. `out`: a list of decimal numbers (`real(c_double)`; `real(c_float)` for the `_f32` name), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Fortran:** `status = rm_graphinv_laplacian_spectrum(g, out, out_len, count [, detail])`

### signless_laplacian_spectrum

**In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 1 to 32 vertices. `out`: a list of decimal numbers (`real(c_double)`; `real(c_float)` for the `_f32` name), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Fortran:** `status = rm_graphinv_signless_laplacian_spectrum(g, out, out_len, count [, detail])`

### normalized_laplacian_spectrum

**In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 1 to 32 vertices. `out`: a list of decimal numbers (`real(c_double)`; `real(c_float)` for the `_f32` name), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Fortran:** `status = rm_graphinv_normalized_laplacian_spectrum(g, out, out_len, count [, detail])`

## Spanning trees

A spanning tree joins all vertices of a graph with no cycle.

### spanning_tree_count

**In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** the count is above the largest 128-bit whole number (for example, the complete graph on 32 vertices).

**Fortran:** `status = rm_graphinv_spanning_tree_count(g, out [, detail])`

## Characteristic polynomials

A characteristic polynomial holds the eigenvalues of a matrix as one exact polynomial.

### characteristic_polynomial

**In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**Fortran:** `status = rm_graphinv_characteristic_polynomial(g, out [, detail])`

### laplacian_characteristic_polynomial

**In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**Fortran:** `status = rm_graphinv_laplacian_characteristic_polynomial(g, out [, detail])`

## Colouring

A proper colouring gives each vertex a colour, so that joined vertices have different colours.

### chromatic_polynomial

**In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 0 to 32 vertices.

**Result:** A polynomial in the number of colours, with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Fortran:** `status = rm_graphinv_chromatic_polynomial(g, out [, detail])`

### chromatic_number

**In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 0 to 32 vertices.

**Result:** A whole number of colours.

**It fails when:** it never fails for a valid graph.

**Fortran:** `status = rm_graphinv_chromatic_number(g, out [, detail])`

## Tutte polynomial

The Tutte polynomial is one polynomial that holds many counts of a graph.

### tutte_polynomial

**In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

**Inputs:** `g`: a `type(rm_graphinv_graph)` with 0 to 24 edges and at most 32 vertices.

**Result:** A polynomial in two variables, with whole-number coefficients.

**It fails when:** the graph has more than 24 edges.

**Fortran:** `status = rm_graphinv_tutte_polynomial(g, out [, detail])`

## Matchings

A matching is a set of edges that share no vertex.

### matching_polynomial

**In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Fortran:** `status = rm_graphinv_matching_polynomial(g, out [, detail])`

### perfect_matching_count

**In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**Fortran:** `status = rm_graphinv_perfect_matching_count(g, out [, detail])`

## Independent sets and cliques

An independent set has no edge between its vertices. A clique has all possible edges between its vertices.

### independence_polynomial

**In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Fortran:** `status = rm_graphinv_independence_polynomial(g, out [, detail])`

### clique_polynomial

**In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Fortran:** `status = rm_graphinv_clique_polynomial(g, out [, detail])`

### independence_number

**In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**Fortran:** `status = rm_graphinv_independence_number(g, out [, detail])`

### clique_number

**In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**Fortran:** `status = rm_graphinv_clique_number(g, out [, detail])`

## Counting families of graphs

These functions count all graphs of one kind on `n` vertices. A labelled graph has named vertices. An unlabelled graph stays the same when you only rename the vertices.

### labeled_graph_count

**In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Fortran:** `status = rm_graphinv_labeled_graph_count(n, out [, detail])`

### connected_labeled_graph_count

**In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Fortran:** `status = rm_graphinv_connected_labeled_graph_count(n, out [, detail])`

### labeled_tree_count

**In plain words:** Tells you how many trees you can build on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 28.

**Result:** A whole number.

**It fails when:** `n` is above 28.

**Fortran:** `status = rm_graphinv_labeled_tree_count(n, out [, detail])`

### unlabeled_graph_count

**In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Fortran:** `status = rm_graphinv_unlabeled_graph_count(n, out [, detail])`

### unlabeled_tree_count

**In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 84.

**Result:** A whole number.

**It fails when:** `n` is above 84.

**Fortran:** `status = rm_graphinv_unlabeled_tree_count(n, out [, detail])`

## Distances and cycles

A distance is the fewest edges on a trip between two vertices.

### component_count

**In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** it never fails for a valid graph.

**Fortran:** `status = rm_graphinv_component_count(g, out [, detail])`

### diameter

**In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Fortran:** `status = rm_graphinv_diameter(g, out [, detail])`

### radius

**In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Fortran:** `status = rm_graphinv_radius(g, out [, detail])`

### wiener_index

**In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Fortran:** `status = rm_graphinv_wiener_index(g, out [, detail])`

### girth

**In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 0 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no cycle.

**Fortran:** `status = rm_graphinv_girth(g, out [, detail])`

### triangle_count

**In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

**Inputs:** `g`: a `type(rm_graphinv_graph)`, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**Fortran:** `status = rm_graphinv_triangle_count(g, out [, detail])`

## More functions

The `_f32` name of a function in this list gives the same exact result.

### signless_laplacian_characteristic_polynomial

**In plain words:** The exact polynomial whose roots are the signless Laplacian eigenvalues.

**Inputs:** a graph `g`. **Result:** `type(rm_graphinv_poly)`.

**Fortran:** `status = rm_graphinv_signless_laplacian_characteristic_polynomial(g, out [, detail])`

### distance_characteristic_polynomial

**In plain words:** The exact polynomial whose roots are the eigenvalues of the table of distances.

**Inputs:** a graph `g`. **Result:** `type(rm_graphinv_poly)`.

**Fortran:** `status = rm_graphinv_distance_characteristic_polynomial(g, out [, detail])`

### seidel_characteristic_polynomial

**In plain words:** The exact polynomial whose roots are the eigenvalues of the Seidel matrix.

**Inputs:** a graph `g`. **Result:** `type(rm_graphinv_poly)`.

**Fortran:** `status = rm_graphinv_seidel_characteristic_polynomial(g, out [, detail])`

### line_graph

**In plain words:** The graph whose vertices are the edges of `g`; two are joined when the edges share a vertex.

**Inputs:** a graph `g`. **Result:** `type(rm_graphinv_graph)`.

**Fortran:** `status = rm_graphinv_line_graph(g, out [, detail])`

### chromatic_index

**In plain words:** The fewest colours for the edges, so that edges at one vertex differ.

**Inputs:** a graph `g`. **Result:** `integer(c_size_t)`.

**Fortran:** `status = rm_graphinv_chromatic_index(g, out [, detail])`

### acyclic_orientation_count

**In plain words:** The number of ways to direct all edges with no directed cycle.

**Inputs:** a graph `g`. **Result:** `type(rm_graphinv_u128)`.

**Fortran:** `status = rm_graphinv_acyclic_orientation_count(g, out [, detail])`

### labeled_rooted_tree_count

**In plain words:** The number of labeled trees with a root, on `n` vertices.

**Inputs:** a number of vertices `n`. **Result:** `type(rm_graphinv_u128)`.

**Fortran:** `status = rm_graphinv_labeled_rooted_tree_count(n, out [, detail])`

### labeled_forest_count

**In plain words:** The number of labeled graphs with no cycle, on `n` vertices.

**Inputs:** a number of vertices `n`. **Result:** `type(rm_graphinv_u128)`.

**Fortran:** `status = rm_graphinv_labeled_forest_count(n, out [, detail])`

### unlabeled_rooted_tree_count

**In plain words:** The number of different rooted tree shapes on `n` vertices.

**Inputs:** a number of vertices `n`. **Result:** `type(rm_graphinv_u128)`.

**Fortran:** `status = rm_graphinv_unlabeled_rooted_tree_count(n, out [, detail])`

### unlabeled_connected_graph_count

**In plain words:** The number of different connected graph shapes on `n` vertices.

**Inputs:** a number of vertices `n`. **Result:** `type(rm_graphinv_u128)`.

**Fortran:** `status = rm_graphinv_unlabeled_connected_graph_count(n, out [, detail])`

### unlabeled_forest_count

**In plain words:** The number of different shapes with no cycle on `n` vertices.

**Inputs:** a number of vertices `n`. **Result:** `type(rm_graphinv_u128)`.

**Fortran:** `status = rm_graphinv_unlabeled_forest_count(n, out [, detail])`

### labeled_even_graph_count

**In plain words:** The number of labeled graphs on `n` vertices in which each degree is even.

**Inputs:** a number of vertices `n`. **Result:** `type(rm_graphinv_u128)`.

**Fortran:** `status = rm_graphinv_labeled_even_graph_count(n, out [, detail])`

### labeled_bicoloured_graph_count

**In plain words:** The number of labeled graphs on `n` vertices with a proper colouring in two colours.

**Inputs:** a number of vertices `n`. **Result:** `type(rm_graphinv_u128)`.

**Fortran:** `status = rm_graphinv_labeled_bicoloured_graph_count(n, out [, detail])`

### domination_polynomial

**In plain words:** Counts the dominating sets of each size. A dominating set has or touches each vertex.

**Inputs:** a graph `g`. **Result:** `type(rm_graphinv_poly)`.

**Fortran:** `status = rm_graphinv_domination_polynomial(g, out [, detail])`

### domination_number

**In plain words:** The size of the smallest dominating set.

**Inputs:** a graph `g`. **Result:** `integer(c_size_t)`.

**Fortran:** `status = rm_graphinv_domination_number(g, out [, detail])`

### independent_domination_number

**In plain words:** The size of the smallest dominating set with no edge inside it.

**Inputs:** a graph `g`. **Result:** `integer(c_size_t)`.

**Fortran:** `status = rm_graphinv_independent_domination_number(g, out [, detail])`

### vertex_cover_number

**In plain words:** The fewest vertices that touch each edge.

**Inputs:** a graph `g`. **Result:** `integer(c_size_t)`.

**Fortran:** `status = rm_graphinv_vertex_cover_number(g, out [, detail])`

### matching_number

**In plain words:** The most edges that share no vertex.

**Inputs:** a graph `g`. **Result:** `integer(c_size_t)`.

**Fortran:** `status = rm_graphinv_matching_number(g, out [, detail])`

### hosoya_index

**In plain words:** The number of matchings, the empty one included.

**Inputs:** a graph `g`. **Result:** `type(rm_graphinv_u128)`.

**Fortran:** `status = rm_graphinv_hosoya_index(g, out [, detail])`

### edge_cover_number

**In plain words:** The fewest edges that touch each vertex.

**Inputs:** a graph `g`. **Result:** `integer(c_size_t)`.

**Fortran:** `status = rm_graphinv_edge_cover_number(g, out [, detail])`

### center

**In plain words:** The vertices with the smallest eccentricity. Bit `v` of the result is vertex `v`.

**Inputs:** a graph `g`. **Result:** `integer(c_int32_t)`.

**Fortran:** `status = rm_graphinv_center(g, out [, detail])`

### periphery

**In plain words:** The vertices with the largest eccentricity. Bit `v` of the result is vertex `v`.

**Inputs:** a graph `g`. **Result:** `integer(c_int32_t)`.

**Fortran:** `status = rm_graphinv_periphery(g, out [, detail])`

### is_bipartite

**In plain words:** 1 when two colours are enough, else 0.

**Inputs:** a graph `g`. **Result:** `integer(c_int32_t)`.

**Fortran:** `status = rm_graphinv_is_bipartite(g, out [, detail])`

### odd_girth

**In plain words:** The length of the shortest cycle of odd length.

**Inputs:** a graph `g`. **Result:** `integer(c_size_t)`.

**Fortran:** `status = rm_graphinv_odd_girth(g, out [, detail])`

### hyper_wiener_index

**In plain words:** Half the sum of d + d*d over all pairs of vertices, with d the distance.

**Inputs:** a graph `g`. **Result:** `integer(c_int64_t)`.

**Fortran:** `status = rm_graphinv_hyper_wiener_index(g, out [, detail])`

### degree_distance

**In plain words:** The sum over pairs of vertices of distance times the sum of the two degrees.

**Inputs:** a graph `g`. **Result:** `integer(c_int64_t)`.

**Fortran:** `status = rm_graphinv_degree_distance(g, out [, detail])`

### gutman_index

**In plain words:** The sum over pairs of vertices of distance times the product of the two degrees.

**Inputs:** a graph `g`. **Result:** `integer(c_int64_t)`.

**Fortran:** `status = rm_graphinv_gutman_index(g, out [, detail])`

### flow_polynomial

**In plain words:** Counts the flows with no zero value on the edges, for each number of values.

**Inputs:** a graph `g`. **Result:** `type(rm_graphinv_poly)`.

**Fortran:** `status = rm_graphinv_flow_polynomial(g, out [, detail])`

### reliability_polynomial

**In plain words:** The chance that the graph stays connected, as a polynomial in the chance that an edge works.

**Inputs:** a graph `g`. **Result:** `type(rm_graphinv_poly)`.

**Fortran:** `status = rm_graphinv_reliability_polynomial(g, out [, detail])`

### eccentricity

**In plain words:** The distance from vertex `v` to the vertex farthest from it.

**Inputs:** a graph `g`. **Result:** `integer(c_size_t)`.

**Fortran:** `status = rm_graphinv_eccentricity(g, v, out [, detail])`

### maximum_matching

**In plain words:** A largest set of edges that share no vertex. `out` gets the two ends of each edge; `out_len` is the room in pairs.

**Inputs:** a graph `g`. **Result:** `count` pairs.

**Fortran:** `status = rm_graphinv_maximum_matching(g, out, out_len, count [, detail])`

### proper_colouring_count

**In plain words:** The number of proper colourings with `k` colours.

**Inputs:** a graph `g`. **Result:** `type(rm_graphinv_u128)`.

**Fortran:** `status = rm_graphinv_proper_colouring_count(g, k, out [, detail])`

### walk_count

**In plain words:** The number of walks of `k` steps (`k` at most 128).

**Inputs:** a graph `g`. **Result:** `type(rm_graphinv_u128)`.

**Fortran:** `status = rm_graphinv_walk_count(g, k, out [, detail])`

### closed_walk_count

**In plain words:** The number of walks of `k` steps that end where they start (`k` at most 128).

**Inputs:** a graph `g`. **Result:** `type(rm_graphinv_u128)`.

**Fortran:** `status = rm_graphinv_closed_walk_count(g, k, out [, detail])`

## Building graphs

Vertices are numbered from 0. A graph has at most 32 vertices. Sizes are `integer(c_size_t)`. `edges` holds two vertex numbers for each edge; `edge_count` is the number of edges.

- `status = rm_graphinv_graph_empty(n, out [, detail])`
- `status = rm_graphinv_graph_path(n, out [, detail])`
- `status = rm_graphinv_graph_cycle(n, out [, detail])`
- `status = rm_graphinv_graph_complete(n, out [, detail])`
- `status = rm_graphinv_graph_star(n, out [, detail])`
- `status = rm_graphinv_graph_wheel(n, out [, detail])`
- `status = rm_graphinv_graph_hypercube(d, out [, detail])`
- `status = rm_graphinv_graph_complete_bipartite(a, b, out [, detail])`
- `status = rm_graphinv_graph_grid(r, c, out [, detail])`
- `status = rm_graphinv_graph_petersen(out [, detail])`
- `status = rm_graphinv_graph_from_edges(n, edges, edge_count, out [, detail])`

## Release notes

### 0.1.1

- First Fortran package: the module `ricemath_graphinv` for all functions of the C library.

## Source

[The source folder](https://github.com/ricemath/ricemath-graph-invariants/tree/main/fortran)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
