# ricemath-graph-invariants

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-graph-invariants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-graph-invariants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-graph-invariants/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-graph-invariants/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-graph-invariants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library counts and measures things in small networks. Mathematicians call a network of points and links a [graph](https://en.wikipedia.org/wiki/Graph_(discrete_mathematics)), and this library takes graphs of up to 32 points. You can call every function from COBOL: see the [COBOL page](https://github.com/ricemath/ricemath-graph-invariants/blob/main/cobol/README.md).

**What you can do with it:**

- Count the ways to keep a network joined with the fewest links: [spanning_tree_count](#spanning_tree_count).
- Find the fewest colours that a timetable or a map needs, and count the ways to colour it: [chromatic_number](#chromatic_number), [chromatic_polynomial](#chromatic_polynomial).
- Measure how far apart the points are, and find the tightest loops: [diameter](#diameter), [radius](#radius), [wiener_index](#wiener_index), [girth](#girth), [triangle_count](#triangle_count).
- Count the ways to pair up all points: [perfect_matching_count](#perfect_matching_count), [matching_polynomial](#matching_polynomial).
- Find the biggest group of points that must not touch, or that all touch each other: [independence_number](#independence_number), [clique_number](#clique_number).
- Get the eigenvalues of a graph, as decimal numbers or as an exact [polynomial](https://en.wikipedia.org/wiki/Polynomial): [adjacency_spectrum](#adjacency_spectrum), [laplacian_spectrum](#laplacian_spectrum), [characteristic_polynomial](#characteristic_polynomial).
- Count how many graphs or trees of one kind exist on `n` points: [labeled_tree_count](#labeled_tree_count), [unlabeled_graph_count](#unlabeled_graph_count).
- Build your own graph from a list of links: [Graph::from_edges](#graphfrom_edges).

**Who uses it:**

- Network engineers ask how many hops a message needs in the worst case ([diameter](#diameter)) and in how many ways the network stays joined ([spanning_tree_count](#spanning_tree_count)).
- Schedulers give exams, radio channels or machines to time slots so that no two clashing jobs share a slot ([chromatic_number](#chromatic_number)).
- Chemists treat a molecule as a graph, with atoms as points and bonds as links. The [Wiener index](https://en.wikipedia.org/wiki/Wiener_index) ([wiener_index](#wiener_index)) is one number for the shape of a molecule.
- Mathematics students check a <abbr title="a statement that people believe is true but have not proved">conjecture</abbr> on every small graph and get exact answers ([tutte_polynomial](#tutte_polynomial), [labeled_graph_count](#labeled_graph_count)).
- Planners pair workers with tasks, or pick items that must not touch ([perfect_matching_count](#perfect_matching_count), [independence_number](#independence_number)).

**Main topics:**

- [Graph theory](https://en.wikipedia.org/wiki/Graph_theory): the study of points and links. All functions here work on graphs.
- [Spectral graph theory](https://en.wikipedia.org/wiki/Spectral_graph_theory): the [eigenvalues](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors) of the [adjacency matrix](https://en.wikipedia.org/wiki/Adjacency_matrix) and the [Laplacian matrix](https://en.wikipedia.org/wiki/Laplacian_matrix) tell you how a graph is built ([adjacency_spectrum](#adjacency_spectrum) and the other spectra).
- [Spanning trees](https://en.wikipedia.org/wiki/Spanning_tree): ways to join all points with no loop ([spanning_tree_count](#spanning_tree_count)).
- [Graph colouring](https://en.wikipedia.org/wiki/Graph_coloring): give each point a colour so that joined points differ ([chromatic_number](#chromatic_number)).
- [Matchings](https://en.wikipedia.org/wiki/Matching_(graph_theory)): sets of links that share no point ([perfect_matching_count](#perfect_matching_count)).
- [Independent sets](https://en.wikipedia.org/wiki/Independent_set_(graph_theory)) and [cliques](https://en.wikipedia.org/wiki/Clique_(graph_theory)): groups of points with no link, or with every link ([independence_number](#independence_number), [clique_number](#clique_number)).
- [Graph polynomials](https://en.wikipedia.org/wiki/Graph_polynomial): one polynomial that holds many counts, such as the [Tutte polynomial](https://en.wikipedia.org/wiki/Tutte_polynomial) ([tutte_polynomial](#tutte_polynomial)).
- [Distance in a graph](https://en.wikipedia.org/wiki/Distance_(graph_theory)): the fewest links on a trip between two points ([diameter](#diameter), [radius](#radius)).
- [Graph enumeration](https://en.wikipedia.org/wiki/Graph_enumeration): counting all graphs of one kind ([labeled_graph_count](#labeled_graph_count)).

**A small example.** Take 4 towns in a ring, joined by 4 roads. This is `Graph::cycle(4)`. Here are the results.

```rust
use ricemath_graph_invariants::{Graph, diameter, spanning_tree_count};
let ring = Graph::cycle(4).unwrap();
assert_eq!(spanning_tree_count(&ring), Ok(4)); // 4 ways to keep all towns joined with 3 roads
assert_eq!(diameter(&ring), Ok(2));            // the two farthest towns are 2 roads apart
```

![A ring of 4 towns and the 4 spanning trees you get when you leave out one road](../images/ring-spanning-trees.svg)

## Words to know

Hover over a dotted word on this page for a short meaning. Each term below links to its Wikipedia article.

- **[Graph](https://en.wikipedia.org/wiki/Graph_(discrete_mathematics)):** a set of points (vertices) and links (edges) between some pairs of them. Some books say "network".
- **[Vertex](https://en.wikipedia.org/wiki/Vertex_(graph_theory)):** one point of a graph. This library numbers the vertices 0, 1, 2, and so on.
- **[Edge](https://en.wikipedia.org/wiki/Glossary_of_graph_theory#edge):** a link between two vertices.
- **[Degree](https://en.wikipedia.org/wiki/Degree_(graph_theory)):** the number of edges at a vertex.
- **[Connected](https://en.wikipedia.org/wiki/Connectivity_(graph_theory)):** you can go from each vertex to each other vertex along edges. A graph that is not connected falls into separate pieces, called [components](https://en.wikipedia.org/wiki/Component_(graph_theory)).
- **[Cycle](https://en.wikipedia.org/wiki/Cycle_(graph_theory)):** a path along edges that comes back to its start.
- **[Tree](https://en.wikipedia.org/wiki/Tree_(graph_theory)):** a connected graph with no cycle.
- **[Spanning tree](https://en.wikipedia.org/wiki/Spanning_tree):** a tree that uses all vertices of a graph and some of its edges.
- **[Matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics)):** a table of numbers.
- **[Adjacency matrix](https://en.wikipedia.org/wiki/Adjacency_matrix):** a table with 1 where two vertices are joined and 0 where they are not.
- **[Laplacian matrix](https://en.wikipedia.org/wiki/Laplacian_matrix):** the adjacency table with the degrees on the diagonal and with minus signs for the joins.
- **[Eigenvalue](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors):** a special number that a matrix gives. The list of them is the [spectrum](https://en.wikipedia.org/wiki/Spectral_graph_theory).
- **[Polynomial](https://en.wikipedia.org/wiki/Polynomial):** a sum of powers of a variable, each with a number in front. The numbers in front are the [coefficients](https://en.wikipedia.org/wiki/Coefficient).
- **[Characteristic polynomial](https://en.wikipedia.org/wiki/Characteristic_polynomial):** the polynomial of a matrix whose roots are its eigenvalues.
- **[Matching](https://en.wikipedia.org/wiki/Matching_(graph_theory)):** a set of edges that share no vertex. A perfect matching covers every vertex.
- **[Independent set](https://en.wikipedia.org/wiki/Independent_set_(graph_theory)):** a set of vertices with no edge between any two of them.
- **[Clique](https://en.wikipedia.org/wiki/Clique_(graph_theory)):** a set of vertices that are all joined to each other.
- **[Colouring](https://en.wikipedia.org/wiki/Graph_coloring):** a colour for each vertex, so that joined vertices have different colours. Books also call it a proper colouring.
- **[Bipartite graph](https://en.wikipedia.org/wiki/Bipartite_graph):** a graph whose vertices split into two groups, with every edge going from one group to the other.
- **Labelled graph:** a graph whose vertices have fixed names, so that two graphs differ when the names sit on different edges. An unlabelled graph counts once for each shape; see [graph isomorphism](https://en.wikipedia.org/wiki/Graph_isomorphism).
- **[Eccentricity](https://en.wikipedia.org/wiki/Distance_(graph_theory)):** for one vertex, the distance to the vertex that is farthest from it.
- **Exact:** the result is a whole number or a whole-number polynomial, with no rounding.
- **[Floating-point number](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a decimal number with a fixed count of digits. Spectra come as these numbers (`f32` or `f64`), so they carry a tiny rounding error.

Each function takes a graph of at most 32 vertices. Spectra are decimal numbers (`f32` or `f64`). All other results are exact.

## How the parts fit together

![A map of the library: build a graph, then read it with spectra, polynomials, counts or distances; counts of graph families need only a number](../images/parts-map.svg)

- **Start here:** build the graph with [Graph::empty](#graphempty) or [Graph::from_edges](#graphfrom_edges). Every group below, except the last, takes this graph.
- **Spectra** ([adjacency_spectrum](#adjacency_spectrum), [laplacian_spectrum](#laplacian_spectrum), [signless_laplacian_spectrum](#signless_laplacian_spectrum), [normalized_laplacian_spectrum](#normalized_laplacian_spectrum)): decimal eigenvalues. Use the exact [characteristic polynomials](#characteristic_polynomial) when you need whole-number coefficients instead.
- **Spanning trees** ([spanning_tree_count](#spanning_tree_count)): the fast way to count spanning trees. Use [tutte_polynomial](#tutte_polynomial) when you want many counts from one result, at most 24 edges.
- **Colouring** ([chromatic_number](#chromatic_number), [chromatic_polynomial](#chromatic_polynomial)): call [chromatic_number](#chromatic_number) for the fewest colours. Call [chromatic_polynomial](#chromatic_polynomial) to count colourings for any number of colours.
- **Matchings, independent sets and cliques:** each has a polynomial (counts of every size) and a number (the largest size). Call the polynomial first when you want the counts. The number is the degree of that polynomial.
- **Counting families** ([labeled_graph_count](#labeled_graph_count) and the other four): these need only a number `n`, not a graph.
- **Distances and cycles:** call [component_count](#component_count) first. [diameter](#diameter), [radius](#radius) and [wiener_index](#wiener_index) need a connected graph. [girth](#girth) and [triangle_count](#triangle_count) take any graph.

**New in Ada:** the four spectra above (in `Float_Spectrum` and `Long_Float_Spectrum`), `reliability_polynomial`, `flow_polynomial`, `chromatic_index`, `acyclic_orientation_count`, `proper_colouring_count` and the family counts `labeled_bicoloured_graph_count`, `unlabeled_connected_graph_count`, `unlabeled_forest_count` and `unlabeled_rooted_tree_count`. Ada has `flow_polynomial` as `Flow_Polynomial` in `Tutte`. See [the Ada page](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/ada.md).

## Eigenvalues (spectra)

These functions give the eigenvalues of a matrix of the graph, from low to high.

### adjacency_spectrum

**In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

**More detail:** The [adjacency matrix](https://en.wikipedia.org/wiki/Adjacency_matrix) has a 1 where two vertices are joined and a 0 everywhere else. It is <abbr title="the entry in row i, column j equals the entry in row j, column i">symmetric</abbr>, so all its eigenvalues are real numbers. For the ring of 4 towns the four values are -2, 0, 0 and 2, up to a tiny rounding error. The Petersen graph gives -2 four times, 1 five times and 3 once. The library uses the [cyclic Jacobi method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm): it rotates the matrix again and again until the entries off the diagonal vanish. Each value is within `k eps max(1, max |lambda|)` of the exact one, where `eps` is the rounding unit of `f32` or `f64` and `k` is at most 64 in the library's own checks. Compare results with a tolerance, not with `==`.

**How it fits:** Use [laplacian_spectrum](#laplacian_spectrum) or [signless_laplacian_spectrum](#signless_laplacian_spectrum) for degree-based matrices. Call [characteristic_polynomial](#characteristic_polynomial) for the same values as exact polynomial roots.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written, which is the number of vertices. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Method:** Cyclic Jacobi iteration.

**Sources:** Kind: textbook. Method: `docs/methods/spectrum.md#adjacency_spectrum`; Biggs, Algebraic Graph Theory: locator missing; read: none; role: algorithm; Golub and Van Loan, Matrix Computations: locator missing; read: none; role: algorithm; Gap: no source was read (read: none); the method is named in Biggs and Golub and Van Loan; closed when a source is read and its locator is written.

### laplacian_spectrum

**In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

**More detail:** The [Laplacian matrix](https://en.wikipedia.org/wiki/Laplacian_matrix) is `L = D - A`: the degree of each vertex on the diagonal and -1 for each edge. Its smallest eigenvalue is 0, and the number of zeros is the number of separate pieces of the graph. For the ring of 4 towns the values are 0, 2, 2 and 4, up to a tiny rounding error. In decimal numbers a zero may come back as a number like `1e-16`, so test for zero with a tolerance. The library uses the [cyclic Jacobi method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm).

**How it fits:** [component_count](#component_count) gives the number of zeros exactly. [spanning_tree_count](#spanning_tree_count) uses the same matrix and gives an exact count. [normalized_laplacian_spectrum](#normalized_laplacian_spectrum) scales the values by the degrees.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Method:** Cyclic Jacobi iteration.

**Sources:** Kind: textbook. Method: `docs/methods/spectrum.md#laplacian_spectrum`; Biggs, Algebraic Graph Theory: locator missing; read: none; role: algorithm; Golub and Van Loan, Matrix Computations: locator missing; read: none; role: algorithm; Gap: no source was read (read: none); the method is named in Biggs and Golub and Van Loan; closed when a source is read and its locator is written.

### signless_laplacian_spectrum

**In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

**More detail:** The signless Laplacian is `Q = D + A`: the same degrees as the Laplacian, but with +1 for each edge. For a [bipartite graph](https://en.wikipedia.org/wiki/Bipartite_graph) (such as the ring of 4 towns) its eigenvalues equal those of the Laplacian. For other graphs they differ. The library uses the [cyclic Jacobi method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm), so each value has a tiny rounding error and you should compare with a tolerance.

**How it fits:** Compare it with [laplacian_spectrum](#laplacian_spectrum), which uses `D - A`. [adjacency_spectrum](#adjacency_spectrum) uses `A` alone.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Method:** Cyclic Jacobi iteration.

**Sources:** Kind: textbook. Method: `docs/methods/spectrum.md#signless_laplacian_spectrum`; Biggs, Algebraic Graph Theory: locator missing; read: none; role: algorithm; Golub and Van Loan, Matrix Computations: locator missing; read: none; role: algorithm; Gap: no source was read (read: none); the method is named in Biggs and Golub and Van Loan; closed when a source is read and its locator is written.

### normalized_laplacian_spectrum

**In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

**More detail:** The [normalized Laplacian](https://en.wikipedia.org/wiki/Laplacian_matrix#Symmetrically_normalized_Laplacian) is `I - D^(-1/2) A D^(-1/2)`. Each edge between vertices of degree `d_u` and `d_v` gives the entry `-1 / sqrt(d_u d_v)`. This scaling puts all eigenvalues in the range from 0 to 2, so graphs with very different degrees are easy to compare. For the ring of 4 towns the values are 0, 1, 1 and 2. A vertex with no edge gives a value 0. The library uses the [cyclic Jacobi method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm).

**How it fits:** [laplacian_spectrum](#laplacian_spectrum) gives the same idea without the scaling. [adjacency_spectrum](#adjacency_spectrum) gives the eigenvalues of `A`.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Method:** Cyclic Jacobi iteration.

**Sources:** Kind: textbook. Method: `docs/methods/spectrum.md#normalized_laplacian_spectrum`; Biggs, Algebraic Graph Theory: locator missing; read: none; role: algorithm; Golub and Van Loan, Matrix Computations: locator missing; read: none; role: algorithm; Gap: no source was read (read: none); the method is named in Biggs and Golub and Van Loan; closed when a source is read and its locator is written.

## Spanning trees

A spanning tree joins all vertices of a graph with no cycle.

### spanning_tree_count

**In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

**More detail:** A [spanning tree](https://en.wikipedia.org/wiki/Spanning_tree) keeps every vertex joined and uses no cycle. [Kirchhoff](https://en.wikipedia.org/wiki/Kirchhoff%27s_theorem)'s matrix-tree theorem says that you get the count from the Laplacian matrix: remove one row and the same column, then take the [determinant](https://en.wikipedia.org/wiki/Determinant). The ring of 4 towns has 4 spanning trees (leave out one road). The [complete graph](https://en.wikipedia.org/wiki/Complete_graph) on 5 vertices has 125 (that is 5 to the power 3), and the [Petersen graph](https://en.wikipedia.org/wiki/Petersen_graph) has 2000. A graph that is not connected has no spanning tree, so it gives 0, and one vertex gives 1.

**How it fits:** [tutte_polynomial](#tutte_polynomial) at `(1, 1)` gives the same count, but only for at most 24 edges. [labeled_tree_count](#labeled_tree_count) gives the count for the complete graph on `n` vertices. [laplacian_spectrum](#laplacian_spectrum) holds the same facts as decimal numbers.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** the count is above the largest 128-bit whole number (for example, the complete graph on 32 vertices).

**Method:** Determinant of a reduced Laplacian matrix, with three prime moduli (the matrix-tree theorem).

**Sources:** Kind: textbook. Method: `docs/methods/trees.md#spanning_tree_count`; Biggs, Algebraic Graph Theory: locator missing; read: none; role: formula; Godsil, Algebraic Combinatorics: locator missing; read: none; role: formula; Gap: no source was read (read: none); the method is named in Biggs and Godsil; closed when a source is read and its locator is written.

## Characteristic polynomials

A characteristic polynomial holds the eigenvalues of a matrix as one exact polynomial.

### characteristic_polynomial

**In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

**More detail:** The [characteristic polynomial](https://en.wikipedia.org/wiki/Characteristic_polynomial) of the adjacency matrix `A` is `det(x I - A)`. Its roots are the adjacency eigenvalues, and its coefficients are whole numbers. The library lists the coefficients from `x^0` upward. The polynomial is <abbr title="the number in front of the highest power is 1">monic</abbr>, which means that the highest power has the coefficient 1, and its degree is the number of vertices. A graph with no vertex gives the constant 1. The graph with 2 vertices and one edge gives `x^2 - 1`. The library uses the [Faddeev-LeVerrier recursion](https://en.wikipedia.org/wiki/Faddeev%E2%80%93LeVerrier_algorithm) with checked 128-bit arithmetic, so an overflow is an error and never a wrong value.

**How it fits:** [adjacency_spectrum](#adjacency_spectrum) gives the roots as decimal numbers. [laplacian_characteristic_polynomial](#laplacian_characteristic_polynomial) does the same for the Laplacian. [matching_polynomial](#matching_polynomial) agrees with it for graphs that have no cycle.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**Method:** Faddeev-LeVerrier recursion.

**Sources:** Kind: textbook. Method: `docs/methods/charpoly.md#characteristic_polynomial`; Biggs, Algebraic Graph Theory: locator missing; read: none; role: algorithm; Godsil, Algebraic Combinatorics: locator missing; read: none; role: algorithm; Gap: no source was read (read: none); the method is named in Biggs and Godsil; closed when a source is read and its locator is written.

### laplacian_characteristic_polynomial

**In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

**More detail:** This is `det(x I - L)` for the Laplacian `L = D - A`. Its roots are the Laplacian eigenvalues, and the coefficients are exact whole numbers from `x^0` upward. The graph with 2 vertices and one edge gives `x (x - 2)`. The polynomial is monic and has the degree of the number of vertices. The library uses the [Faddeev-LeVerrier recursion](https://en.wikipedia.org/wiki/Faddeev%E2%80%93LeVerrier_algorithm) with checked 128-bit arithmetic. The complete graph on 32 vertices is too big for it and gives an error.

**How it fits:** [laplacian_spectrum](#laplacian_spectrum) gives the roots as decimal numbers. [characteristic_polynomial](#characteristic_polynomial) does the same for the adjacency matrix. [spanning_tree_count](#spanning_tree_count) counts spanning trees directly.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**Method:** Faddeev-LeVerrier recursion.

**Sources:** Kind: textbook. Method: `docs/methods/charpoly.md#laplacian_characteristic_polynomial`; Biggs, Algebraic Graph Theory: locator missing; read: none; role: algorithm; Godsil, Algebraic Combinatorics: locator missing; read: none; role: algorithm; Gap: no source was read (read: none); the method is named in Biggs and Godsil; closed when a source is read and its locator is written.

## Colouring

A proper colouring gives each vertex a colour, so that joined vertices have different colours.

### chromatic_polynomial

**In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

**More detail:** For a number `k` of colours, the [chromatic polynomial](https://en.wikipedia.org/wiki/Chromatic_polynomial) `P(G, k)` is the number of proper colourings of the graph with those `k` colours. It is a polynomial in `k` of the same degree as the number of vertices. The ring of 4 towns has `P(k) = k^4 - 4k^3 + 6k^2 - 3k`. With 3 colours this gives 18 colourings. The library uses [deletion and contraction](https://en.wikipedia.org/wiki/Chromatic_polynomial#Deletion%E2%80%93contraction): `P(G) = P(G - e) - P(G / e)` for an edge `e`. The time grows exponentially with the number of edges.

**How it fits:** [chromatic_number](#chromatic_number) gives only the fewest colours. [tutte_polynomial](#tutte_polynomial) holds this polynomial and many other counts.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial in the number of colours, with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Method:** Deletion and contraction of edges.

**Sources:** Kind: derived. Method: `docs/methods/chromatic.md#chromatic_polynomial`; Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also; Tutte (1954), A Contribution to the Theory of Chromatic Polynomials: locator missing; read: none; role: see-also.

### chromatic_number

**In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

**More detail:** The [chromatic number](https://en.wikipedia.org/wiki/Graph_coloring#Vertex_coloring) is the smallest number `k` of colours with `P(G, k) > 0`. A colouring is proper when no edge joins two vertices of the same colour. The ring of 4 towns needs 2 colours, and a graph with no vertex gives 0. Any other graph gives 1 or more, even a graph with no edge. The library searches with [backtracking](https://en.wikipedia.org/wiki/Backtracking), trying the most constrained vertex first. The time can grow exponentially with the number of vertices.

**How it fits:** [clique_number](#clique_number) is a lower bound, because the vertices of a clique need different colours. [chromatic_polynomial](#chromatic_polynomial) counts the colourings for each number of colours.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of colours.

**It fails when:** it never fails for a valid graph.

**Method:** Search for the smallest number of colours that works.

**Sources:** Kind: definition. Method: `docs/methods/chromatic.md#chromatic_number`; Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also.

## Tutte polynomial

The Tutte polynomial is one polynomial that holds many counts of a graph.

### tutte_polynomial

**In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

**More detail:** The [Tutte polynomial](https://en.wikipedia.org/wiki/Tutte_polynomial) `T(x, y)` is built with a rule on edges. A graph with no edge has `T = 1`. For an edge `e`, `T` is `y T(g - e)` when `e` is a <abbr title="an edge that joins a vertex to itself">loop</abbr>, `x T(g / e)` when `e` is a <abbr title="an edge whose removal cuts the graph into two pieces">bridge</abbr>, and `T(g - e) + T(g / e)` otherwise. Here `g - e` removes the edge and `g / e` merges its two ends. A triangle gives `x^2 + x + y`. The value `T(1, 1)` counts the spanning trees of a connected graph. The time grows exponentially with the number of edges, so the library accepts at most 24 edges.

**How it fits:** [spanning_tree_count](#spanning_tree_count) is the fast way to get the tree count alone. [chromatic_polynomial](#chromatic_polynomial) is one special case of the same idea.

**Inputs:** `g`: a graph with 0 to 24 edges and at most 32 vertices.

**Result:** A polynomial in two variables, with whole-number coefficients.

**It fails when:** the graph has more than 24 edges.

**Method:** Deletion and contraction of edges.

**Sources:** Kind: published. Method: `docs/methods/tutte.md#tutte_polynomial`; Tutte (1954), A Contribution to the Theory of Chromatic Polynomials: locator missing; read: none; role: algorithm; Bondy and Murty, Graph Theory: locator missing; read: none; role: algorithm; Gap: no source was read (read: none); the method is named in Tutte (1954) and Bondy and Murty; closed when a source is read and its locator is written.

## Matchings

A matching is a set of edges that share no vertex.

### matching_polynomial

**In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

**More detail:** A [matching](https://en.wikipedia.org/wiki/Matching_(graph_theory)) is a set of edges that share no vertex. This [matching polynomial](https://en.wikipedia.org/wiki/Matching_polynomial) is `sum_k (-1)^k m_k x^(n - 2k)`, where `m_k` is the number of matchings of `k` edges and `n` is the number of vertices. The ring of 4 towns has 4 single edges and 2 perfect pairings, so it gives `x^4 - 4x^2 + 2`. The signs alternate and the exponent is `n - 2k`, not `k`. The library uses <abbr title="the function calls itself on a smaller graph">recursion</abbr> on the vertices, and the time grows exponentially.

**How it fits:** [perfect_matching_count](#perfect_matching_count) gives only the matchings that cover every vertex. For a graph with no cycle, [characteristic_polynomial](#characteristic_polynomial) gives the same polynomial.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Method:** Recursion on edges and vertices.

**Sources:** Kind: derived. Method: `docs/methods/matching.md#matching_polynomial`; Godsil, Algebraic Combinatorics: locator missing; read: none; role: see-also.

### perfect_matching_count

**In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

**More detail:** A [perfect matching](https://en.wikipedia.org/wiki/Matching_(graph_theory)) pairs up all vertices, so each vertex is in exactly one pair. The ring of 4 towns has 2 of them. A path of 3 vertices has none, because an odd number of vertices cannot be paired, so any graph of odd order gives 0. A graph with no vertex gives 1: the empty pairing. The library recurses on sets of vertices, and the time grows exponentially.

**How it fits:** [matching_polynomial](#matching_polynomial) counts the matchings of all sizes. [independence_number](#independence_number) asks a related question about vertices that do not touch.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**Method:** Recursion on sets of vertices.

**Sources:** Kind: derived. Method: `docs/methods/matching.md#perfect_matching_count`; Godsil, Algebraic Combinatorics: locator missing; read: none; role: see-also.

## Independent sets and cliques

An independent set has no edge between its vertices. A clique has all possible edges between its vertices.

### independence_polynomial

**In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

**More detail:** An [independent set](https://en.wikipedia.org/wiki/Independent_set_(graph_theory)) is a set of vertices with no edge between any two. This polynomial is `I(G, x) = sum_k i_k x^k`, where `i_k` is the number of independent sets of `k` vertices. The empty set counts, so `i_0 = 1`. The ring of 4 towns gives `1 + 4x + 2x^2`: 4 single towns, and 2 pairs of opposite towns. The library recurses on vertices, and the time grows exponentially with the number of vertices.

**How it fits:** [independence_number](#independence_number) is the degree of this polynomial. [clique_polynomial](#clique_polynomial) counts the sets in which every pair is joined.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Method:** Recursion on vertices.

**Sources:** Kind: derived. Method: `docs/methods/independence.md#independence_polynomial`; Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also.

### clique_polynomial

**In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

**More detail:** A [clique](https://en.wikipedia.org/wiki/Clique_(graph_theory)) is a set of vertices that are all joined to each other. The coefficient of `x^k` is the number of cliques of `k` vertices, and the constant term 1 counts the empty clique. The library gets it as the independence polynomial of the [complement graph](https://en.wikipedia.org/wiki/Complement_graph). The ring of 4 towns gives `1 + 4x + 4x^2`: 4 single towns and 4 edges. It has no triangle, so no `x^3` term appears.

**How it fits:** [clique_number](#clique_number) is the degree of this polynomial. [independence_polynomial](#independence_polynomial) counts the sets in which no pair is joined. [triangle_count](#triangle_count) gives the coefficient of `x^3`.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Method:** Recursion on vertices.

**Sources:** Kind: definition. Method: `docs/methods/independence.md#clique_polynomial`; Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also.

### independence_number

**In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

**More detail:** The [independence number](https://en.wikipedia.org/wiki/Independent_set_(graph_theory)) is the size of a largest independent set, and 0 for the graph with no vertex. It counts vertices, not sets. The ring of 4 towns gives 2: two opposite towns do not touch, and no three towns can all avoid each other. The library gets it as the degree of [independence_polynomial](#independence_polynomial), so the time grows exponentially.

**How it fits:** [independence_polynomial](#independence_polynomial) counts the sets of each size. [clique_number](#clique_number) is the matching idea for sets in which all pairs are joined.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**Method:** Search over sets of vertices.

**Sources:** Kind: definition. Method: `docs/methods/independence.md#independence_number`; Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also.

### clique_number

**In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

**More detail:** The [clique number](https://en.wikipedia.org/wiki/Clique_(graph_theory)) is the size of a largest clique, and 0 for the graph with no vertex. It counts vertices, not cliques. The ring of 4 towns gives 2, because an edge is a clique of 2 and the ring has no triangle. The library gets it as the degree of [clique_polynomial](#clique_polynomial), so the time grows exponentially.

**How it fits:** [clique_polynomial](#clique_polynomial) counts the cliques of each size. [chromatic_number](#chromatic_number) is never less than this number. [independence_number](#independence_number) is the matching idea for sets with no edge.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**Method:** Search over sets of vertices.

**Sources:** Kind: definition. Method: `docs/methods/independence.md#clique_number`; Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also.

## Counting families of graphs

These functions count all graphs of one kind on `n` vertices. A labelled graph has named vertices. An unlabelled graph stays the same when you only rename the vertices.

### labeled_graph_count

**In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

**More detail:** In a [labelled graph](https://en.wikipedia.org/wiki/Graph_enumeration) each vertex has a fixed name, so two graphs differ when their edges differ. A pair of vertices is joined or not, and there are `n (n - 1) / 2` pairs. This gives `2^(n (n-1) / 2)` graphs. For 4 vertices there are 6 pairs and 64 graphs. The result is exact for `n` from 0 to 16, and `n = 0` gives 1.

**How it fits:** [connected_labeled_graph_count](#connected_labeled_graph_count) counts only the connected graphs. [unlabeled_graph_count](#unlabeled_graph_count) counts each shape once. [labeled_tree_count](#labeled_tree_count) counts only trees.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Method:** The formula 2 to the power of n(n-1)/2.

**Sources:** Kind: derived. Method: `docs/methods/families.md#labeled_graph_count`; Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: see-also.

### connected_labeled_graph_count

**In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

**More detail:** This counts the graphs on `n` named vertices that are in one piece. The method takes all graphs and removes those that fall into pieces: it sums over the size `k` of the piece that holds vertex 1. In symbols, `c_n = g_n - sum_(k=1)^(n-1) C(n-1, k-1) c_k g_(n-k)`, where `g_n` is the number of all graphs. For 4 vertices there are 64 graphs and 38 are connected. The result is exact for `n` from 0 to 16, and `n = 0` gives 1.

**How it fits:** [labeled_graph_count](#labeled_graph_count) counts all graphs, connected or not. [labeled_tree_count](#labeled_tree_count) counts the connected graphs with no cycle. [component_count](#component_count) counts the pieces of one given graph.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Method:** A recurrence over the sizes of the pieces.

**Sources:** Kind: derived. Method: `docs/methods/families.md#connected_labeled_graph_count`; Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: see-also.

### labeled_tree_count

**In plain words:** Tells you how many trees you can build on `n` named vertices.

**More detail:** [Cayley](https://en.wikipedia.org/wiki/Cayley%27s_formula)'s formula says that there are `n^(n-2)` trees on `n` named vertices. For 4 vertices there are 16 trees, and for 5 there are 125. The formula needs `n` of 2 or more. The cases `n = 0` and `n = 1` give 1. This counts a family of trees, not the spanning trees of one graph. The result is exact for `n` up to 28.

**How it fits:** [unlabeled_tree_count](#unlabeled_tree_count) counts each tree shape once. [spanning_tree_count](#spanning_tree_count) of the complete graph gives the same number.

**Inputs:** `n`: a count of vertices, from 0 to 28.

**Result:** A whole number.

**It fails when:** `n` is above 28.

**Method:** Cayley's formula: n to the power of n-2.

**Sources:** Kind: published. Method: `docs/methods/families.md#labeled_tree_count`; Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: formula; Gap: no source was read (read: none); the method is named in Harary and Palmer; closed when a source is read and its locator is written.

### unlabeled_graph_count

**In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

**More detail:** Two graphs are the same shape when you can rename the vertices of one to get the other (this is [graph isomorphism](https://en.wikipedia.org/wiki/Graph_isomorphism)). This function counts the shapes. It uses [Pólya](https://en.wikipedia.org/wiki/P%C3%B3lya_enumeration_theorem)'s counting method: it adds up over the cycle types of the ways to rename `n` vertices. For 4 vertices there are 11 shapes, but 64 named graphs. The count includes graphs in several pieces. The result is exact for `n` from 0 to 16, and `n = 0` gives 1.

**How it fits:** [labeled_graph_count](#labeled_graph_count) counts the named graphs. [unlabeled_tree_count](#unlabeled_tree_count) counts only the trees.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Method:** Counting by the cycle types of the renamings of vertices.

**Sources:** Kind: published. Method: `docs/methods/families.md#unlabeled_graph_count`; Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: formula; Gap: no source was read (read: none); the method is named in Harary and Palmer; closed when a source is read and its locator is written.

### unlabeled_tree_count

**In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

**More detail:** This counts tree shapes on `n` vertices, where renaming the vertices gives the same tree. The library counts [rooted trees](https://en.wikipedia.org/wiki/Tree_(graph_theory)#Rooted_tree) first. A rooted tree has one chosen vertex, the root. Then it corrects for the root with Otter's formula For 4 vertices there are 2 shapes (a path and a star), and for 7 there are 11. The result is exact for `n` up to 84, and `n = 0` gives 1.

**How it fits:** [labeled_tree_count](#labeled_tree_count) counts the trees with named vertices. [unlabeled_graph_count](#unlabeled_graph_count) counts all graph shapes, not just trees.

**Inputs:** `n`: a count of vertices, from 0 to 84.

**Result:** A whole number.

**It fails when:** `n` is above 84.

**Method:** Counting of rooted trees, then a correction for the root.

**Sources:** Kind: published. Method: `docs/methods/families.md#unlabeled_tree_count`; Otter (1948), The Number of Trees: locator missing; read: none; role: formula; Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: formula; Gap: no source was read (read: none); the method is named in Harary and Palmer and Otter (1948); closed when a source is read and its locator is written.

## Distances and cycles

A distance is the fewest edges on a trip between two vertices.

### component_count

**In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

**More detail:** A [component](https://en.wikipedia.org/wiki/Component_(graph_theory)) is one separate piece of a graph: inside it you can go from each vertex to each other vertex. This function counts the pieces. A vertex with no edge is a piece by itself, and the graph with no vertex has 0 pieces. The library starts a search at each vertex that it has not yet reached. The ring of 4 towns has 1 piece.

**How it fits:** Call it before [diameter](#diameter), [radius](#radius) or [wiener_index](#wiener_index), which need 1 piece. [laplacian_spectrum](#laplacian_spectrum) has one zero for each piece.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** it never fails for a valid graph.

**Method:** Search from each vertex that is not yet reached.

**Sources:** Kind: definition. Method: `docs/methods/metric.md#component_count`; Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also.

### diameter

**In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

**More detail:** The distance between two vertices is the fewest edges on a trip between them. The [eccentricity](https://en.wikipedia.org/wiki/Distance_(graph_theory)) of a vertex is its largest distance to any other vertex. The diameter is the largest eccentricity, which is the worst case for a message in the network. A single vertex gives 0, and the ring of 4 towns gives 2. The library runs a [breadth-first search](https://en.wikipedia.org/wiki/Breadth-first_search) from each vertex.

**How it fits:** [radius](#radius) is the smallest eccentricity. [wiener_index](#wiener_index) adds up all distances. Check with [component_count](#component_count) that the graph is in one piece.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Method:** Breadth-first search from each vertex.

**Sources:** Kind: definition. Method: `docs/methods/metric.md#diameter`; Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also.

### radius

**In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

**More detail:** The [radius](https://en.wikipedia.org/wiki/Distance_(graph_theory)) is the smallest eccentricity, that is, the smallest worst-case distance that any one vertex has to all other vertices. The vertex that reaches this value is the best place for a hub. A single vertex gives 0, and the ring of 4 towns gives 2. The library runs a [breadth-first search](https://en.wikipedia.org/wiki/Breadth-first_search) from each vertex.

**How it fits:** [diameter](#diameter) is the largest eccentricity. The diameter is never more than twice the radius. [component_count](#component_count) checks that the graph is in one piece.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Method:** Breadth-first search from each vertex.

**Sources:** Kind: definition. Method: `docs/methods/metric.md#radius`; Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also.

### wiener_index

**In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

**More detail:** The [Wiener index](https://en.wikipedia.org/wiki/Wiener_index) is the sum of the shortest distances over all unordered pairs of distinct vertices. Each pair counts once. The ring of 4 towns has 4 pairs at distance 1 and 2 pairs at distance 2, so the index is 8. A single vertex gives 0. The library runs a [breadth-first search](https://en.wikipedia.org/wiki/Breadth-first_search) from each vertex, and the sum fits in a 64-bit whole number for every graph of up to 32 vertices.

**How it fits:** [diameter](#diameter) gives only the largest distance. [radius](#radius) gives the smallest eccentricity. [component_count](#component_count) checks that the graph is in one piece.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Method:** Breadth-first search from each vertex.

**Sources:** Kind: definition. Method: `docs/methods/metric.md#wiener_index`; Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also.

### girth

**In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

**More detail:** The [girth](https://en.wikipedia.org/wiki/Girth_(graph_theory)) is the number of edges on a shortest cycle. A cycle in any piece of the graph counts. The ring of 4 towns has girth 4, and a triangle has girth 3. A graph with no cycle has no girth, and the function gives an error. The library runs a [breadth-first search](https://en.wikipedia.org/wiki/Breadth-first_search) from each vertex.

**How it fits:** [triangle_count](#triangle_count) counts the cycles of length 3. [diameter](#diameter) measures paths instead of cycles.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no cycle.

**Method:** Breadth-first search from each vertex.

**Sources:** Kind: derived. Method: `docs/methods/metric.md#girth`; Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also.

### triangle_count

**In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

**More detail:** A triangle is a set of three vertices that are all joined to each other. Each set counts once, whatever the order of its vertices. The ring of 4 towns has none, and the complete graph on 4 vertices has 4. With at most 32 vertices the answer is at most 4960. The library counts the neighbours that the two ends of each edge share. Many triangles mean a tightly grouped network (see the [clustering coefficient](https://en.wikipedia.org/wiki/Clustering_coefficient)).

**How it fits:** [girth](#girth) finds the shortest cycle of any length. [clique_polynomial](#clique_polynomial) counts cliques of all sizes, and its `x^3` coefficient is this count.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**Method:** Count of shared neighbours on each edge.

**Sources:** Kind: derived. Method: `docs/methods/metric.md#triangle_count`; Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also.

## More invariants in Python

The Python package has these functions of the C library. Each one takes a graph of at most 32 vertices, or a count `n`. Counts and distances are whole numbers; distances are numbers of edges. An invalid input gives an invalid-input error, and a value that does not exist (for example a distance in a graph that is not connected) gives a no-value error. The Python page `python/README.md` has the exact errors and one example with its output for each function.

- `acyclic_orientation_count`: Returns acyclic orientation count. Exact for both ABI names. Call: `acyclic_orientation_count(g: Graph) -> int`. Result: `int`. The number of acyclic orientations.
- `center`: Returns center. Exact for both ABI names. Call: `center(g: Graph) -> tuple[int, ...]`. Result: `tuple[int, ...]`. The vertex numbers, in ascending order.
- `chromatic_index`: Returns chromatic index. Exact for both ABI names. Call: `chromatic_index(g: Graph) -> int`. Result: `int`. The smallest number of edge colours.
- `closed_walk_count`: Returns the closed walk count of length k (at most 128). Call: `closed_walk_count(g: Graph, k: int) -> int`. Result: `int`. The number of closed walks of length `k`.
- `degree_distance`: Returns degree distance. Exact for both ABI names. Call: `degree_distance(g: Graph) -> int`. Result: `int`. The degree distance index.
- `distance_characteristic_polynomial`: Characteristic polynomial of the distance matrix. Call: `distance_characteristic_polynomial(g: Graph) -> tuple[int, ...]`. Result: `tuple[int, ...]`. The coefficients, from the constant term up. The last one is 1.
- `domination_number`: Returns domination number. Exact for both ABI names. Call: `domination_number(g: Graph) -> int`. Result: `int`. The size of a smallest dominating set.
- `domination_polynomial`: Returns domination polynomial. Exact for both ABI names. Call: `domination_polynomial(g: Graph) -> tuple[int, ...]`. Result: `tuple[int, ...]`. The coefficient of x^k is the number of dominating sets of size k, from k = 0 up.
- `eccentricity`: Returns vertex eccentricity; exact for both ABI names. Call: `eccentricity(g: Graph, v: int) -> int`. Result: `int`. A number of edges.
- `edge_cover_number`: Returns edge cover number. Exact for both ABI names. Call: `edge_cover_number(g: Graph) -> int`. Result: `int`. The size of a smallest edge cover.
- `flow_polynomial`: Returns flow polynomial. Exact for both ABI names. Call: `flow_polynomial(g: Graph) -> tuple[int, ...]`. Result: `tuple[int, ...]`. The coefficients, from the constant term up.
- `gutman_index`: Returns gutman index. Exact for both ABI names. Call: `gutman_index(g: Graph) -> int`. Result: `int`. The Gutman index.
- `hosoya_index`: Returns hosoya index. Exact for both ABI names. Call: `hosoya_index(g: Graph) -> int`. Result: `int`. The number of matchings.
- `hyper_wiener_index`: Returns hyper wiener index. Exact for both ABI names. Call: `hyper_wiener_index(g: Graph) -> int`. Result: `int`. The hyper-Wiener index.
- `independent_domination_number`: Returns independent domination number. Exact for both ABI names. Call: `independent_domination_number(g: Graph) -> int`. Result: `int`. The size of a smallest independent dominating set.
- `is_bipartite`: Returns is bipartite. Exact for both ABI names. Call: `is_bipartite(g: Graph) -> bool`. Result: `bool`. `True` when the graph has no odd cycle.
- `labeled_bicoloured_graph_count`: Returns labeled bicoloured graph count. Exact for both ABI names. Call: `labeled_bicoloured_graph_count(n: int) -> int`. Result: `int`. The count.
- `labeled_even_graph_count`: Returns labeled even graph count. Exact for both ABI names. Call: `labeled_even_graph_count(n: int) -> int`. Result: `int`. The count.
- `labeled_forest_count`: Returns labeled forest count. Exact for both ABI names. Call: `labeled_forest_count(n: int) -> int`. Result: `int`. The count.
- `labeled_rooted_tree_count`: Returns labeled rooted tree count. Exact for both ABI names. Call: `labeled_rooted_tree_count(n: int) -> int`. Result: `int`. The count: n to the power n-1.
- `line_graph`: Returns line graph. Exact for both ABI names. Call: `line_graph(g: Graph) -> Graph`. Result: `Graph`. The line graph. Its vertices are the edges of `g` in lexicographic order.
- `matching_number`: Returns matching number. Exact for both ABI names. Call: `matching_number(g: Graph) -> int`. Result: `int`. The size of a maximum matching.
- `maximum_matching`: Writes maximum matching pairs as consecutive endpoints; `out_len` is capacity in pairs. Call: `maximum_matching(g: Graph) -> tuple[tuple[int, int], ...]`. Result: `tuple[tuple[int, int], ...]`. The edges of one maximum matching, as pairs (u, v).
- `odd_girth`: Returns odd girth. Exact for both ABI names. Call: `odd_girth(g: Graph) -> int`. Result: `int`. The length of the shortest odd cycle, as a number of edges.
- `periphery`: Returns periphery. Exact for both ABI names. Call: `periphery(g: Graph) -> tuple[int, ...]`. Result: `tuple[int, ...]`. The vertex numbers, in ascending order.
- `proper_colouring_count`: Returns the proper colouring count with k labelled colours. Call: `proper_colouring_count(g: Graph, k: int) -> int`. Result: `int`. The number of proper colourings.
- `reliability_polynomial`: Returns reliability polynomial. Exact for both ABI names. Call: `reliability_polynomial(g: Graph) -> tuple[int, ...]`. Result: `tuple[int, ...]`. The coefficients, from the constant term up.
- `seidel_characteristic_polynomial`: Characteristic polynomial of the Seidel matrix. Call: `seidel_characteristic_polynomial(g: Graph) -> tuple[int, ...]`. Result: `tuple[int, ...]`. The coefficients, from the constant term up. The last one is 1.
- `signless_laplacian_characteristic_polynomial`: Characteristic polynomial of the signless Laplacian. Call: `signless_laplacian_characteristic_polynomial(g: Graph) -> tuple[int, ...]`. Result: `tuple[int, ...]`. The coefficients, from the constant term up. The last one is 1.
- `unlabeled_connected_graph_count`: Returns unlabeled connected graph count. Exact for both ABI names. Call: `unlabeled_connected_graph_count(n: int) -> int`. Result: `int`. The count.
- `unlabeled_forest_count`: Returns unlabeled forest count. Exact for both ABI names. Call: `unlabeled_forest_count(n: int) -> int`. Result: `int`. The count.
- `unlabeled_rooted_tree_count`: Returns unlabeled rooted tree count. Exact for both ABI names. Call: `unlabeled_rooted_tree_count(n: int) -> int`. Result: `int`. The count.
- `vertex_cover_number`: Returns vertex cover number. Exact for both ABI names. Call: `vertex_cover_number(g: Graph) -> int`. Result: `int`. The size of a smallest vertex cover.
- `walk_count`: Returns the walk count of length k (at most 128). Call: `walk_count(g: Graph, k: int) -> int`. Result: `int`. The number of walks of length `k`.

## Building graphs

These methods of `Graph` make the input for the functions above.

### Graph::empty

**In plain words:** Makes a graph with `n` vertices and no edge. Use it as a start, then add edges.

**More detail:** A new graph starts with `n` vertices numbered 0 to `n - 1` and no edge. The graph is a small fixed-size value, so making it needs no extra memory. For example, `Graph::empty(5)` has 5 vertices and 0 edges. You can add edges to a copy with `with_edge`.

**How it fits:** Use [Graph::from_edges](#graphfrom_edges) to give the edges at once. Then pass the graph to any function above, for example [component_count](#component_count), which gives 5 for this graph.

**Inputs:** `n`: a count of vertices, from 0 to 32.

**Result:** A graph.

**It fails when:** `n` is above 32.

**Method:** Checks `n`, then fills a fixed table with no edge.

**Sources:** Kind: definition. Method: `docs/methods/graph.md#graphempty`.

### Graph::from_edges

**In plain words:** Makes a graph from a list of pairs of vertices. Use it to enter your own network.

**More detail:** Each edge is a pair `[u, v]` of vertex numbers. An edge has no direction, so `[u, v]` and `[v, u]` are the same edge, and you list it once. The vertices are numbered from 0, and a vertex that no pair mentions still counts in `n`. For example, `Graph::from_edges(3, &[[0, 1], [1, 2]])` gives a path with 3 vertices.

**How it fits:** Make a graph with [Graph::empty](#graphempty) when you have no edges yet. Then pass the result to any function above, for example [spanning_tree_count](#spanning_tree_count) or [diameter](#diameter).

**Inputs:** `n`: a count of vertices, from 0 to 32. `edges`: a list of pairs of vertex numbers. Each number is from 0 to `n` minus 1.

**Result:** A graph.

**It fails when:** `n` is above 32, a vertex number is `n` or more, a pair joins a vertex to itself, or an edge is listed twice (in either order).

**Method:** Checks each pair, then sets the edge in a fixed table.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**Sources:** Kind: definition. Method: `docs/methods/graph.md#graphfrom_edges`.

## Added to the Excel XLL

The native Excel XLL now also has 29 functions of the C library: the chromatic, domination, matching and cover numbers, the Hosoya, degree distance, Gutman and hyper Wiener indices, the domination, flow and reliability polynomials, the counts of labeled and unlabeled families, proper colouring count, eccentricity, bipartite test, centre, periphery, maximum matching and line graph. The list, units, errors and an example with real output are in the [XLL guide](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel-xll.md). The result of `LINE_GRAPH` with no vertex is `#NUM!`, because an Excel range cannot be empty.
