# Ada package ricemath_graph_invariants

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-graph-invariants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-graph-invariants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-graph-invariants/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-graph-invariants/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-graph-invariants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. The library counts and measures things in a graph. Most answers are exact whole numbers, with no rounding. The Ada package is native Ada 2022. It has no other dependency and does not call the C library.

A graph has at most 32 vertices. An error is a value, not an exception.

## Install

The library is not on the Alire index yet. Use it from a copy of this repository. Use one of these ways:

With Alire, make a copy of the repository. In your project, run this command with the path of the copy:

```sh
alr with ricemath_graph_invariants --use=<path of the copy>/ada
```

Or add `ada/ricemath_graph_invariants.gpr` to your project with a `with` clause, and build with `gprbuild`. Use a compiler that knows Ada 2022.

No crate with the name `ricemath_graph_invariants` is in the Alire index, and none is planned. All Ada libraries of RiceMath will go into one crate with the name `ricemath`, which is not in the index yet.

## Graphs and limits

A `Graph` has `Vertex_Count` and `Rows`. Row `I` is a bit set of the neighbours of vertex `I`. Vertices are numbered from 0. Set the bit for both ends of each edge. A loop is not allowed.

| Limit | Value |
|---|---|
| `Max_Vertices` | 32 vertices |
| `Max_Domination_Vertices` | 24 vertices |
| `Max_Tutte_Edges` | 24 edges |

Counts, indices and polynomial coefficients have no physical units. Distances, eccentricity, diameter, radius and girth count edges. A polynomial holds its coefficients from the constant term upward; `Len` is the number of coefficients. The package `Ricemath_Graph_Invariants` has the shared types. Each function is in a child package, named in its section.

## Errors

A function that can fail returns a record with `Value` and `Fault`. `Fault.Kind` is `Ok`, `Invalid_Input` or `No_Value`. Test it before you use `Value`. `Display (Fault)` gives the text, for example `no value: integer arithmetic overflow`. A count that does not fit in 128 bits gives `No_Value`.

## Functions

### characteristic_polynomial

**In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

**Ada call:** `Ricemath_Graph_Invariants.Charpoly.Characteristic_Polynomial (G : Graph) return Polynomial_Result`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** an `Int_Poly` (constant term first) and a `Fault`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Charpoly.Characteristic_Polynomial (G)`, with `package R renames Ricemath_Graph_Invariants`.

### laplacian_characteristic_polynomial

**In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

**Ada call:** `Ricemath_Graph_Invariants.Charpoly.Laplacian_Characteristic_Polynomial (G : Graph) return Polynomial_Result`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** an `Int_Poly` (constant term first) and a `Fault`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Charpoly.Laplacian_Characteristic_Polynomial (G)`, with `package R renames Ricemath_Graph_Invariants`.

### labeled_graph_count

**In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

**Ada call:** `Ricemath_Graph_Invariants.Families.Labeled_Graph_Count (N : Natural) return Exact.Result`

**Parameters:** `N`: a count of vertices. Units: none; distances count edges.

**Result:** a `Count` (128-bit unsigned) and a `Fault`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Families.Labeled_Graph_Count (10)`, with `package R renames Ricemath_Graph_Invariants`.

### connected_labeled_graph_count

**In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

**Ada call:** `Ricemath_Graph_Invariants.Families.Connected_Labeled_Graph_Count (N : Natural) return Exact.Result`

**Parameters:** `N`: a count of vertices. Units: none; distances count edges.

**Result:** a `Count` (128-bit unsigned) and a `Fault`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Families.Connected_Labeled_Graph_Count (10)`, with `package R renames Ricemath_Graph_Invariants`.

### labeled_tree_count

**In plain words:** Tells you how many trees you can build on `n` named vertices.

**Ada call:** `Ricemath_Graph_Invariants.Families.Labeled_Tree_Count (N : Natural) return Exact.Result`

**Parameters:** `N`: a count of vertices. Units: none; distances count edges.

**Result:** a `Count` (128-bit unsigned) and a `Fault`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Families.Labeled_Tree_Count (10)`, with `package R renames Ricemath_Graph_Invariants`.

### independence_polynomial

**In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

**Ada call:** `Ricemath_Graph_Invariants.Independence.Independence_Polynomial (G : Graph) return Int_Poly`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** an `Int_Poly`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Independence.Independence_Polynomial (G)`, with `package R renames Ricemath_Graph_Invariants`.

### clique_polynomial

**In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

**Ada call:** `Ricemath_Graph_Invariants.Independence.Clique_Polynomial (G : Graph) return Int_Poly`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** an `Int_Poly`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Independence.Clique_Polynomial (G)`, with `package R renames Ricemath_Graph_Invariants`.

### independence_number

**In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

**Ada call:** `Ricemath_Graph_Invariants.Independence.Independence_Number (G : Graph) return Natural`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** a `Natural`, a count of vertices.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Independence.Independence_Number (G)`, with `package R renames Ricemath_Graph_Invariants`.

### clique_number

**In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

**Ada call:** `Ricemath_Graph_Invariants.Independence.Clique_Number (G : Graph) return Natural`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** a `Natural`, a count of vertices.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Independence.Clique_Number (G)`, with `package R renames Ricemath_Graph_Invariants`.

### matching_polynomial

**In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

**Ada call:** `Ricemath_Graph_Invariants.Matching.Matching_Polynomial (G : Graph) return Int_Poly`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** an `Int_Poly`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Matching.Matching_Polynomial (G)`, with `package R renames Ricemath_Graph_Invariants`.

### perfect_matching_count

**In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

**Ada call:** `Ricemath_Graph_Invariants.Matching.Perfect_Matching_Count (G : Graph) return Charpoly.Count`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** a `Count` (128-bit unsigned).

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Matching.Perfect_Matching_Count (G)`, with `package R renames Ricemath_Graph_Invariants`.

### component_count

**In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

**Ada call:** `Ricemath_Graph_Invariants.Metric.Component_Count (G : Graph) return Natural`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** a `Natural`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Metric.Component_Count (G)`, with `package R renames Ricemath_Graph_Invariants`.

### diameter

**In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

**Ada call:** `Ricemath_Graph_Invariants.Metric.Diameter (G : Graph) return Size_Result`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** a `Size_Result`: `Value` counts edges, with a `Fault`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Metric.Diameter (G)`, with `package R renames Ricemath_Graph_Invariants`.

### radius

**In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

**Ada call:** `Ricemath_Graph_Invariants.Metric.Radius (G : Graph) return Size_Result`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** a `Size_Result`: `Value` counts edges, with a `Fault`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Metric.Radius (G)`, with `package R renames Ricemath_Graph_Invariants`.

### girth

**In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

**Ada call:** `Ricemath_Graph_Invariants.Metric.Girth (G : Graph) return Size_Result`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** a `Size_Result`: `Value` counts edges, with a `Fault`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Metric.Girth (G)`, with `package R renames Ricemath_Graph_Invariants`.

### triangle_count

**In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

**Ada call:** `Ricemath_Graph_Invariants.Metric.Triangle_Count (G : Graph) return Interfaces.Unsigned_64`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** an `Unsigned_64`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Metric.Triangle_Count (G)`, with `package R renames Ricemath_Graph_Invariants`.

### wiener_index

**In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

**Ada call:** `Ricemath_Graph_Invariants.Metric.Wiener_Index (G : Graph) return Count_Result`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** a `Count_Result`: the sum of distances over unordered pairs, with a `Fault`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Metric.Wiener_Index (G)`, with `package R renames Ricemath_Graph_Invariants`.

### spanning_tree_count

**In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

**Ada call:** `Ricemath_Graph_Invariants.Trees.Spanning_Tree_Count (G : Graph) return Charpoly.Count_Result`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** a `Count` (128-bit unsigned) and a `Fault`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Trees.Spanning_Tree_Count (G)`, with `package R renames Ricemath_Graph_Invariants`.

### tutte_polynomial

**In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

**Ada call:** `Ricemath_Graph_Invariants.Tutte.Tutte_Polynomial (G : Graph) return Polynomial_Result`

**Parameters:** `G`: a graph, 0 to 32 vertices. Units: none; distances count edges.

**Result:** a `Tutte_Poly` (x and y degrees at most 24) and a `Fault`.

**It fails when:** the input is over a limit, or a 128-bit step overflows. A result with a `Fault` then has `Fault.Kind = No_Value`. Other results have no error case.

**Example:** `R.Tutte.Tutte_Polynomial (G)`, with `package R renames Ricemath_Graph_Invariants`.

Helper in `Ricemath_Graph_Invariants.Exact`: `Value (N)` wraps a count `N` in a result with `Fault.Kind = Ok`. It has no error case. The same package has checked 128-bit helpers: `Add (A, B)`, `Subtract (A, B)`, `Multiply (A, B)`, `Power (Base, Exponent)` and `Choose (N, K)`. They give `Fault.Kind = No_Value` on overflow or underflow. `Choose` needs K at most N.

Helpers in `Ricemath_Graph_Invariants.Bits`: `Vertex_Set (G)` gives the set of all vertices of `G` as a bitset. `Bit (V)` gives the bitset of vertex V, which must be below 32. `Lowest (S)` gives the lowest vertex of a non-empty set. `Count_Bits (S)` counts the vertices in a set. `Complement (G)` gives the graph of the pairs that are not edges. These have no error case.

Helpers in `Ricemath_Graph_Invariants.Generic_Library` (the real-number type is a generic parameter): `From_F64 (C64)`, `From_U32 (Value)`, `From_Usize (Value)`, `To_F64 (Value)`, `Absolute (Value)`, `Sqrt (Value)` and `Is_Finite (Value)`. They convert or test one real value. They have no error case.

The four spectra are in `Float_Spectrum` and `Long_Float_Spectrum` (instances of `Generic_Spectrum`); `Reliability_Polynomial` and `Flow_Polynomial` are in `Tutte`.

### chromatic_polynomial

**In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

**Ada call:** `Ricemath_Graph_Invariants.Chromatic.Chromatic_Polynomial (G : Graph) return Int_Poly`

**Result:** Gives the chromatic polynomial P(G, k), with ascending integer coefficients; no unit.

**It fails when:** none.

**Example:** `R.Chromatic.Chromatic_Polynomial (G)`

### chromatic_number

**In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

**Ada call:** `Ricemath_Graph_Invariants.Chromatic.Chromatic_Number (G : Graph) return Natural`

**Result:** Gives the least number of colours of a proper colouring; the empty graph gives 0.

**It fails when:** none.

**Example:** `R.Chromatic.Chromatic_Number (G)`

### unlabeled_graph_count

**In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

**Ada call:** `Ricemath_Graph_Invariants.Families.Unlabeled_Graph_Count (N : Natural) return Exact.Result`

**Result:** Gives the number of graphs on N vertices when vertex names are ignored (Burnside count), unitless; N = 0 gives 1.

**It fails when:** a `Result` with `Invalid_Input` named `n` when n is above 16, and `No_Value` on overflow.

**Example:** `R.Families.Unlabeled_Graph_Count (4)`

### unlabeled_tree_count

**In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

**Ada call:** `Ricemath_Graph_Invariants.Families.Unlabeled_Tree_Count (N : Natural) return Exact.Result`

**Result:** Gives the number of free trees on N vertices when vertex names are ignored (Otter), unitless; N = 7 gives 11.

**It fails when:** a `Result` with `Invalid_Input` named `n` when n is above 84, and `No_Value` on overflow.

**Example:** `R.Families.Unlabeled_Tree_Count (7)`

## More functions

These functions are also in the package. Each takes a graph `G` and has the call shown.

#### Signless_Laplacian_Characteristic_Polynomial

Gives the characteristic polynomial of the signless Laplacian matrix. Call: `Ricemath_Graph_Invariants.Charpoly.Signless_Laplacian_Characteristic_Polynomial (G : Graph) return Polynomial_Result`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Charpoly.Signless_Laplacian_Characteristic_Polynomial (G)`.

#### Distance_Characteristic_Polynomial

Gives the characteristic polynomial of the distance matrix. Call: `Ricemath_Graph_Invariants.Charpoly.Distance_Characteristic_Polynomial (G : Graph) return Polynomial_Result`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Charpoly.Distance_Characteristic_Polynomial (G)`.

#### Seidel_Characteristic_Polynomial

Gives the characteristic polynomial of the Seidel matrix. Call: `Ricemath_Graph_Invariants.Charpoly.Seidel_Characteristic_Polynomial (G : Graph) return Polynomial_Result`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Charpoly.Seidel_Characteristic_Polynomial (G)`.

#### Walk_Count

Gives the number of walks of K edges. Call: `Ricemath_Graph_Invariants.Charpoly.Walk_Count (G : Graph; K : Interfaces.Unsigned_32) return Count_Result`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Charpoly.Walk_Count (G)`.

#### Closed_Walk_Count

Gives the number of closed walks of K edges. Call: `Ricemath_Graph_Invariants.Charpoly.Closed_Walk_Count (G : Graph; K : Interfaces.Unsigned_32) return Count_Result`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Charpoly.Closed_Walk_Count (G)`.

#### Domination_Polynomial

Gives the domination polynomial (at most 24 vertices). Call: `Ricemath_Graph_Invariants.Independence.Domination_Polynomial (G : Graph) return Charpoly.Polynomial_Result`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Independence.Domination_Polynomial (G)`.

#### Domination_Number

Gives the size of a smallest dominating set (at most 24 vertices). Call: `Ricemath_Graph_Invariants.Independence.Domination_Number (G : Graph) return Size_Result`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Independence.Domination_Number (G)`.

#### Independent_Domination_Number

Gives the size of a smallest independent dominating set. Call: `Ricemath_Graph_Invariants.Independence.Independent_Domination_Number (G : Graph) return Natural`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Independence.Independent_Domination_Number (G)`.

#### Vertex_Cover_Number

Gives the size of a smallest vertex cover. Call: `Ricemath_Graph_Invariants.Independence.Vertex_Cover_Number (G : Graph) return Natural`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Independence.Vertex_Cover_Number (G)`.

#### Matching_Number

Gives the size of a largest matching. Call: `Ricemath_Graph_Invariants.Matching.Matching_Number (G : Graph) return Natural`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Matching.Matching_Number (G)`.

#### Maximum_Matching

Gives a largest matching, written as vertex pairs in Output. Call: `Ricemath_Graph_Invariants.Matching.Maximum_Matching (G : Graph; Output : in out Pair_Array; Size : out Independence.Size_Result)`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Matching.Maximum_Matching (G)`.

#### Hosoya_Index

Gives the number of matchings, the empty one included. Call: `Ricemath_Graph_Invariants.Matching.Hosoya_Index (G : Graph) return Charpoly.Count`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Matching.Hosoya_Index (G)`.

#### Edge_Cover_Number

Gives the size of a smallest edge cover; it has no value when a vertex has no edge. Call: `Ricemath_Graph_Invariants.Matching.Edge_Cover_Number (G : Graph) return Independence.Size_Result`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Matching.Edge_Cover_Number (G)`.

#### Eccentricity

Gives the largest distance from vertex V, in edges. Call: `Ricemath_Graph_Invariants.Metric.Eccentricity (G : Graph; V : Natural) return Size_Result`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Metric.Eccentricity (G)`.

#### Center

Gives the vertices of least eccentricity, as a bit set. Call: `Ricemath_Graph_Invariants.Metric.Center (G : Graph) return Set_Result`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Metric.Center (G)`.

#### Periphery

Gives the vertices of greatest eccentricity, as a bit set. Call: `Ricemath_Graph_Invariants.Metric.Periphery (G : Graph) return Set_Result`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Metric.Periphery (G)`.

#### Is_Bipartite

Gives True when the graph has no odd cycle. Call: `Ricemath_Graph_Invariants.Metric.Is_Bipartite (G : Graph) return Boolean`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Metric.Is_Bipartite (G)`.

#### Odd_Girth

Gives the length of a shortest odd cycle, in edges. Call: `Ricemath_Graph_Invariants.Metric.Odd_Girth (G : Graph) return Size_Result`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Metric.Odd_Girth (G)`.

#### Hyper_Wiener_Index

Gives the hyper-Wiener index. Call: `Ricemath_Graph_Invariants.Metric.Hyper_Wiener_Index (G : Graph) return Count_Result`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Metric.Hyper_Wiener_Index (G)`.

#### Degree_Distance

Gives the sum over vertex pairs of distance times the degree sum. Call: `Ricemath_Graph_Invariants.Metric.Degree_Distance (G : Graph) return Count_Result`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Metric.Degree_Distance (G)`.

#### Gutman_Index

Gives the sum over vertex pairs of distance times the degree product. Call: `Ricemath_Graph_Invariants.Metric.Gutman_Index (G : Graph) return Count_Result`. Errors: a `Fault` or `Size_Result` with `No_Value` when the input is over a limit. Example: `R.Metric.Gutman_Index (G)`.

#### Line_Graph

Gives the line graph: its vertices are the edges of G. Call: `Ricemath_Graph_Invariants.Chromatic.Line_Graph (G : Graph) return Graph_Result`. Errors: `Invalid_Input` named `g` when G has more than 32 edges. Example: `R.Chromatic.Line_Graph (G)`.

#### Chromatic_Index

Gives the chromatic number of the line graph, in colours. Call: `Ricemath_Graph_Invariants.Chromatic.Chromatic_Index (G : Graph) return Natural_Result`. Errors: `Invalid_Input` named `g` above 32 edges. Example: `R.Chromatic.Chromatic_Index (G)`.

#### Acyclic_Orientation_Count

Gives the number of acyclic orientations, unitless. Call: `Ricemath_Graph_Invariants.Chromatic.Acyclic_Orientation_Count (G : Graph) return Charpoly.Count_Result`. Errors: `No_Value` on overflow. Example: `R.Chromatic.Acyclic_Orientation_Count (G)`.

#### Proper_Colouring_Count

Gives the number of proper colourings with K colours, unitless. Call: `Ricemath_Graph_Invariants.Chromatic.Proper_Colouring_Count (G : Graph; K : Colour_Count) return Charpoly.Count_Result`. Errors: `No_Value` on overflow or a negative value. Example: `R.Chromatic.Proper_Colouring_Count (G, 3)`.

#### Unlabeled_Rooted_Tree_Count

Gives the number of rooted trees on N vertices when vertex names are ignored, unitless; N = 4 gives 4 and N = 0 gives 0. Call: `Ricemath_Graph_Invariants.Families.Unlabeled_Rooted_Tree_Count (N : Natural) return Exact.Result`. Errors: a `Result` with `Invalid_Input` named `n` when n is above 84, and `No_Value` on overflow. Example: `R.Families.Unlabeled_Rooted_Tree_Count (4)`.

#### Unlabeled_Connected_Graph_Count

Gives the number of connected graphs on N vertices when vertex names are ignored (inverse Euler transform), unitless; N = 3 gives 2 and N = 6 gives 112. Call: `Ricemath_Graph_Invariants.Families.Unlabeled_Connected_Graph_Count (N : Natural) return Exact.Result`. Errors: a `Result` with `Invalid_Input` named `n` when n is above 16, and `No_Value` on overflow. Example: `R.Families.Unlabeled_Connected_Graph_Count (6)`.

#### Unlabeled_Forest_Count

Gives the number of forests on N vertices when vertex names are ignored (Euler transform of free trees), unitless; N = 5 gives 10. Call: `Ricemath_Graph_Invariants.Families.Unlabeled_Forest_Count (N : Natural) return Exact.Result`. Errors: a `Result` with `Invalid_Input` named `n` when n is above 84, and `No_Value` on overflow. Example: `R.Families.Unlabeled_Forest_Count (5)`.

The Ada tests replay the rows of `tests/data/chromatic_more.tsv`, `tests/data/families_more.tsv` and `tests/data/families_euler.tsv` for these functions.

#### Labeled_Rooted_Tree_Count

Gives n**(n-1), the labeled rooted trees, unitless. Call: `Ricemath_Graph_Invariants.Families.Labeled_Rooted_Tree_Count (N : Natural) return Exact.Result`. Errors: a `Result` with `Invalid_Input` named `n` when n is above 27, and `No_Value` on overflow. Example: `R.Families.Labeled_Rooted_Tree_Count (5)`.

#### Labeled_Forest_Count

Gives the labeled forests on N vertices, unitless. Call: `Ricemath_Graph_Invariants.Families.Labeled_Forest_Count (N : Natural) return Exact.Result`. Errors: a `Result` with `Invalid_Input` named `n` when n is above 28, and `No_Value` on overflow. Example: `R.Families.Labeled_Forest_Count (5)`.

#### Labeled_Even_Graph_Count

Gives the labeled graphs with all degrees even, unitless. Call: `Ricemath_Graph_Invariants.Families.Labeled_Even_Graph_Count (N : Natural) return Exact.Result`. Errors: a `Result` with `Invalid_Input` named `n` when n is above 17, and `No_Value` on overflow. Example: `R.Families.Labeled_Even_Graph_Count (5)`.

#### Labeled_Bicoloured_Graph_Count

Gives the labeled two-coloured graphs, unitless. Call: `Ricemath_Graph_Invariants.Families.Labeled_Bicoloured_Graph_Count (N : Natural) return Exact.Result`. Errors: a `Result` with `Invalid_Input` named `n` when n is above 20, and `No_Value` on overflow. Example: `R.Families.Labeled_Bicoloured_Graph_Count (5)`.

## Example

The program is `ada/examples/doc_example.adb`. A test keeps this code and its output equal to the page.

```ada
with Ricemath_Graph_Invariants;       use Ricemath_Graph_Invariants;
with Ricemath_Graph_Invariants.Charpoly;
with Ricemath_Graph_Invariants.Trees;
with Ada.Strings;                     use Ada.Strings;
with Ada.Strings.Fixed;               use Ada.Strings.Fixed;

package body Doc_Example is

   LF : constant Character := ASCII.LF;

   function Path (N : Positive) return Graph;
   --  The path graph: vertex V is joined to vertex V + 1.
   function Path (N : Positive) return Graph is
      G : Graph;
   begin
      G.Vertex_Count := N;
      for V in 0 .. N - 2 loop
         G.Rows (V) := G.Rows (V) or Row (2**(V + 1));
         G.Rows (V + 1) := G.Rows (V + 1) or Row (2**V);
      end loop;
      return G;
   end Path;

   function Complete (N : Positive) return Graph;
   --  The complete graph: each vertex is joined to all the others.
   function Complete (N : Positive) return Graph is
      G : Graph;
   begin
      G.Vertex_Count := N;
      for V in 0 .. N - 1 loop
         G.Rows (V) :=
           (if N = 32 then Row'Last else Row (2**N - 1)) and not Row (2**V);
      end loop;
      return G;
   end Complete;

   function Output return String is
      P    : constant Charpoly.Polynomial_Result :=
        Charpoly.Characteristic_Polynomial (Path (4));
      Text : String (1 .. 400);
      Last : Natural := 0;

      procedure Put (S : String);
      procedure Put (S : String) is
      begin
         Text (Last + 1 .. Last + S'Length) := S;
         Last := Last + S'Length;
      end Put;
   begin
      if P.Fault.Kind /= Ok then
         return "characteristic_polynomial: " & Display (P.Fault) & LF;
      end if;
      Put ("characteristic_polynomial:");
      for I in 0 .. P.Value.Len - 1 loop
         Put (" " & Trim (Coefficient'Image (P.Value.Coeffs (I)), Both));
      end loop;
      Put ("" & LF);
      declare
         T : constant Charpoly.Count_Result :=
           Trees.Spanning_Tree_Count (Complete (32));
      begin
         Put ("spanning_tree_count: " & Display (T.Fault) & LF);
      end;
      return Text (1 .. Last);
   end Output;

end Doc_Example;
```

<!-- expected output of ada/examples/doc_example.adb -->
```text
characteristic_polynomial: 1 0 -3 0 1
spanning_tree_count: no value: the result or an intermediate value does not fit the integer type
```

## Release notes

- 0.1.1: the Ada package has the exact functions of the Rust crate, except spectra, reliability_polynomial and flow_polynomial.

## Licence

MIT or Apache-2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### adjacency_spectrum

**In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

**Ada call:** `Ricemath_Graph_Invariants.Float_Spectrum.Adjacency_Spectrum (G : Graph; Out_Length : Natural) return Spectrum_Result` (`Long_Float_Spectrum` for Long_Float)

**Result:** Gives the eigenvalues of A, ascending, in `Values (0 .. Count - 1)`; no unit.

**It fails when:** `Invalid_Input` named `out_length` when it is below the vertex count; `No_Value` when the Jacobi method does not converge.

**Example:** `Float_Spectrum.Adjacency_Spectrum (G, 8)`

### laplacian_spectrum

**In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

**Ada call:** `Ricemath_Graph_Invariants.Float_Spectrum.Laplacian_Spectrum (G : Graph; Out_Length : Natural) return Spectrum_Result` (`Long_Float_Spectrum` for Long_Float)

**Result:** Gives the eigenvalues of D - A, each zero is one component, ascending, in `Values (0 .. Count - 1)`; no unit.

**It fails when:** `Invalid_Input` named `out_length` when it is below the vertex count; `No_Value` when the Jacobi method does not converge.

**Example:** `Float_Spectrum.Laplacian_Spectrum (G, 8)`

### signless_laplacian_spectrum

**In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

**Ada call:** `Ricemath_Graph_Invariants.Float_Spectrum.Signless_Laplacian_Spectrum (G : Graph; Out_Length : Natural) return Spectrum_Result` (`Long_Float_Spectrum` for Long_Float)

**Result:** Gives the eigenvalues of D + A, ascending, in `Values (0 .. Count - 1)`; no unit.

**It fails when:** `Invalid_Input` named `out_length` when it is below the vertex count; `No_Value` when the Jacobi method does not converge.

**Example:** `Float_Spectrum.Signless_Laplacian_Spectrum (G, 8)`

### normalized_laplacian_spectrum

**In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

**Ada call:** `Ricemath_Graph_Invariants.Float_Spectrum.Normalized_Laplacian_Spectrum (G : Graph; Out_Length : Natural) return Spectrum_Result` (`Long_Float_Spectrum` for Long_Float)

**Result:** Gives the eigenvalues of I - D^(-1/2) A D^(-1/2), in [0, 2], ascending, in `Values (0 .. Count - 1)`; no unit.

**It fails when:** `Invalid_Input` named `out_length` when it is below the vertex count; `No_Value` when the Jacobi method does not converge.

**Example:** `Float_Spectrum.Normalized_Laplacian_Spectrum (G, 8)`

#### Reliability_Polynomial

Gives the all-terminal reliability as a polynomial in the edge survival probability p, ascending i128 coefficients, unitless. A disconnected graph gives 0; one vertex or none gives 1. Call: `Ricemath_Graph_Invariants.Tutte.Reliability_Polynomial (G : Graph) return Reliability_Result`. Errors: `Invalid_Input` named `g` above 24 edges; `No_Value` on overflow. Example: `R.Tutte.Reliability_Polynomial (G)`; for the triangle it is 3 p^2 - 2 p^3.

#### Flow_Polynomial

Gives the nowhere-zero flow polynomial F(x) = (-1)^(m-n+c) T(0, 1-x) as ascending i128 coefficients, unitless, where c is the number of components. Call: `Ricemath_Graph_Invariants.Tutte.Flow_Polynomial (G : Graph) return Flow_Result`. Errors: `Invalid_Input` named `g` above 24 edges; `No_Value` on overflow. Example: `R.Tutte.Flow_Polynomial (G)`; for the cycle on 5 vertices it is x - 1.

## Functions of the C library not in Ada by name

The test `ada/tests/coverage_tests.adb` reads `capi/include/ricemath_graphinv.h` and fails when a C function is not in the Ada folder. The `_f32` names are the same functions with another ABI name, so they are not counted. These C names have no Ada function by name, and the test lists the reason for each:

- `graph_complete`, `graph_complete_bipartite`, `graph_cycle`, `graph_empty`, `graph_from_edges`, `graph_grid`, `graph_hypercube`, `graph_path`, `graph_petersen`, `graph_star` and `graph_wheel`: these build a graph by name. They are not invariants. The Ada graph type is built from the text form that the tests read.
- `error_kind` and `error_kind_name`: these turn the C integer error code into a name. Ada reports an error as an `Error` value with a `Kind` and an `Image`.
