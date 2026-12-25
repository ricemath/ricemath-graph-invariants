# C# and .NET graph invariants

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-graph-invariants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-graph-invariants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-graph-invariants/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-graph-invariants/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-graph-invariants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

This library counts trees, colourings, matchings and graph families. It measures distances
and gives matrix eigenvalues. A graph has at most 32 vertices. Exact results use 128-bit
integers. The assembly is `RiceMath.GraphInvariants`. It targets .NET 10 (`net10.0`).
It calls the RiceMath C library with source-generated P/Invoke and has no third-party package.
F# and Visual Basic call the same assembly.

## Install

Build the package from the source. These steps work today. Run them in a copy of the repository:

1. Build the C library: `cargo build --release -p ricemath-graph-invariants-capi`
2. Build the project: `dotnet build csharp/src/RiceMath.GraphInvariants.csproj`
3. In your project, add a reference to it:
   `dotnet add reference <path of the copy>/csharp/src/RiceMath.GraphInvariants.csproj`
4. Set the environment variable `RICEMATH_GRAPH_INVARIANTS_LIB` to the full path of the C library
   (see the file names below).

When the package is on NuGet, this command installs it:

```
dotnet add package RiceMath.GraphInvariants
```

The package has the C library inside, so you install nothing else. It has no package dependency.
It holds the C library in `runtimes/<rid>/native/` for these platforms:

- `linux-x64` and `linux-arm64`
- `osx-x64` and `osx-arm64`
- `win-x64`

`win-arm64` is not built: the C release workflows build no Windows Arm library. On that platform, build the C library
with `cargo build --release -p ricemath-graph-invariants-capi` and set the variable below.
To build the package from a source checkout, run `dotnet pack csharp/src` and see `csharp/check.sh`.

The assembly looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_GRAPH_INVARIANTS_LIB`.
2. The file `runtimes/<rid>/native/<file>` next to the assembly, for example
   `runtimes/linux-x64/native/libricemath_graph_invariants_capi.so`.
3. The system search path of your operating system.

The file is `libricemath_graph_invariants_capi.so` on Linux,
`libricemath_graph_invariants_capi.dylib` on macOS and `ricemath_graph_invariants_capi.dll`
on Windows. When no file is found, the error names the variable and the expected file name.

Calls can run on several threads at the same time. A `Graph` is an immutable value.
Use a separate output span for each call in progress.

## Quick start

```csharp
using RiceMath.GraphInvariants;

Graph petersen = GraphInvariants.GraphPetersen();
Console.WriteLine("SpanningTreeCount: " + GraphInvariants.SpanningTreeCount(petersen));
Console.WriteLine("ChromaticNumber: " + GraphInvariants.ChromaticNumber(petersen));
Console.WriteLine("Girth: " + GraphInvariants.Girth(petersen));
try
{
    GraphInvariants.Diameter(GraphInvariants.GraphEmpty(0));
}
catch (RiceMathException error)
{
    Console.WriteLine("Diameter(empty): " + error.Kind + " | " + error.Field + " | " + error.Reason);
}
```

```text
SpanningTreeCount: 2000
ChromaticNumber: 3
Girth: 5
Diameter(empty): NoValue |  | the graph has no vertices
```

The same calls in F#:

```fsharp
open RiceMath.GraphInvariants

let petersen = GraphInvariants.GraphPetersen()
printfn "SpanningTreeCount: %O" (GraphInvariants.SpanningTreeCount(petersen))
printfn "Girth: %d" (GraphInvariants.Girth(petersen))
try
    GraphInvariants.Diameter(GraphInvariants.GraphEmpty(0)) |> ignore
with :? RiceMathException as error ->
    printfn "Diameter(empty): %O" error.Kind
```

The same calls in Visual Basic:

```vb
Imports RiceMath.GraphInvariants

Module Example
    Sub Main()
        Dim petersen As Graph = GraphInvariants.GraphPetersen()
        Console.WriteLine("SpanningTreeCount: " & GraphInvariants.SpanningTreeCount(petersen).ToString())
        Console.WriteLine("Girth: " & GraphInvariants.Girth(petersen))
        Try
            GraphInvariants.Diameter(GraphInvariants.GraphEmpty(0))
        Catch ex As RiceMathException
            Console.WriteLine("Diameter(empty): " & ex.Kind.ToString())
        End Try
    End Sub
End Module
```

## Errors and number types

A failed C call throws `RiceMathException`. No status number goes back to you.
`Kind` is an `ErrorKind` enum: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or
`UnknownError`. `Field` names the input at fault and `Reason` explains the error.
`ArgumentPosition` is the zero-based position of the argument, or null.
`Expected`, `Found` and `Index` are `ulong?`; `ExpectedValue` and `FoundValue` are `double?`.
A field is null when the C library gave no value for it. The process continues after an error,
and an output span stays unchanged when the C library rejects a call.

Exact counts use `UInt128`. A polynomial is a `Poly` with its signed coefficients, starting at
the constant term. A Tutte polynomial is a `Tutte` with its degrees and coefficients.
A `Graph` holds the number of vertices and 32 adjacency bitsets. `Center` and `Periphery`
return a bitset in a `uint`. Other counts and distances are `int` or `ulong`.
Units are counts or numbers of edges along paths. Spectra and polynomial coefficients have no
physical units.

## Functions

All methods below are static on `GraphInvariants`. Parameters named `g` take a `Graph`.
Vertex indices start at zero. Each spectrum method has an overload for `Span<double>` and
one for `Span<float>`; it returns the number of values written. `MaximumMatching` returns an
array of endpoint pairs. The C library has no callback and no solve function, so no
delegate is needed. Names that end in `_f32` for exact results give the same result as the
name without the suffix, and one method serves both.

These C functions have no method of their own, for the reason given:

- `rm_graphinv_error_kind`: takes a numeric status code. C# never returns a status code, so the exception carries the kind as an enum.
- `rm_graphinv_error_kind_name`: takes a numeric status code. C# never returns a status code, so the exception carries the kind as an enum.
- `rm_graphinv_line_graph_f32`: gives the same result as `line_graph`, so `LineGraph` serves both names.
- `rm_graphinv_chromatic_index_f32`: gives the same result as `chromatic_index`, so `ChromaticIndex` serves both names.
- `rm_graphinv_acyclic_orientation_count_f32`: gives the same result as `acyclic_orientation_count`, so `AcyclicOrientationCount` serves both names.
- `rm_graphinv_labeled_rooted_tree_count_f32`: gives the same result as `labeled_rooted_tree_count`, so `LabeledRootedTreeCount` serves both names.
- `rm_graphinv_labeled_forest_count_f32`: gives the same result as `labeled_forest_count`, so `LabeledForestCount` serves both names.
- `rm_graphinv_unlabeled_rooted_tree_count_f32`: gives the same result as `unlabeled_rooted_tree_count`, so `UnlabeledRootedTreeCount` serves both names.
- `rm_graphinv_unlabeled_connected_graph_count_f32`: gives the same result as `unlabeled_connected_graph_count`, so `UnlabeledConnectedGraphCount` serves both names.
- `rm_graphinv_unlabeled_forest_count_f32`: gives the same result as `unlabeled_forest_count`, so `UnlabeledForestCount` serves both names.
- `rm_graphinv_labeled_even_graph_count_f32`: gives the same result as `labeled_even_graph_count`, so `LabeledEvenGraphCount` serves both names.
- `rm_graphinv_labeled_bicoloured_graph_count_f32`: gives the same result as `labeled_bicoloured_graph_count`, so `LabeledBicolouredGraphCount` serves both names.
- `rm_graphinv_domination_polynomial_f32`: gives the same result as `domination_polynomial`, so `DominationPolynomial` serves both names.
- `rm_graphinv_domination_number_f32`: gives the same result as `domination_number`, so `DominationNumber` serves both names.
- `rm_graphinv_independent_domination_number_f32`: gives the same result as `independent_domination_number`, so `IndependentDominationNumber` serves both names.
- `rm_graphinv_vertex_cover_number_f32`: gives the same result as `vertex_cover_number`, so `VertexCoverNumber` serves both names.
- `rm_graphinv_matching_number_f32`: gives the same result as `matching_number`, so `MatchingNumber` serves both names.
- `rm_graphinv_hosoya_index_f32`: gives the same result as `hosoya_index`, so `HosoyaIndex` serves both names.
- `rm_graphinv_edge_cover_number_f32`: gives the same result as `edge_cover_number`, so `EdgeCoverNumber` serves both names.
- `rm_graphinv_center_f32`: gives the same result as `center`, so `Center` serves both names.
- `rm_graphinv_periphery_f32`: gives the same result as `periphery`, so `Periphery` serves both names.
- `rm_graphinv_is_bipartite_f32`: gives the same result as `is_bipartite`, so `IsBipartite` serves both names.
- `rm_graphinv_odd_girth_f32`: gives the same result as `odd_girth`, so `OddGirth` serves both names.
- `rm_graphinv_hyper_wiener_index_f32`: gives the same result as `hyper_wiener_index`, so `HyperWienerIndex` serves both names.
- `rm_graphinv_degree_distance_f32`: gives the same result as `degree_distance`, so `DegreeDistance` serves both names.
- `rm_graphinv_gutman_index_f32`: gives the same result as `gutman_index`, so `GutmanIndex` serves both names.
- `rm_graphinv_flow_polynomial_f32`: gives the same result as `flow_polynomial`, so `FlowPolynomial` serves both names.
- `rm_graphinv_reliability_polynomial_f32`: gives the same result as `reliability_polynomial`, so `ReliabilityPolynomial` serves both names.
- `rm_graphinv_eccentricity_f32`: gives the same result as `eccentricity`, so `Eccentricity` serves both names.
- `rm_graphinv_maximum_matching_f32`: gives the same result as `maximum_matching`, so `MaximumMatching` serves both names.
- `rm_graphinv_proper_colouring_count_f32`: gives the same result as `proper_colouring_count`, so `ProperColouringCount` serves both names.

### Version

**In plain words:** Returns the core version as a static nul-terminated string.

**C#:** `string Version()`.

### GraphEmpty

**In plain words:** Builds an empty graph.

**C#:** `Graph GraphEmpty(int n)`.

### GraphPath

**In plain words:** Builds a path.

**C#:** `Graph GraphPath(int n)`.

### GraphCycle

**In plain words:** Builds a cycle.

**C#:** `Graph GraphCycle(int n)`.

### GraphComplete

**In plain words:** Builds a complete graph.

**C#:** `Graph GraphComplete(int n)`.

### GraphStar

**In plain words:** Builds a star.

**C#:** `Graph GraphStar(int n)`.

### GraphWheel

**In plain words:** Builds a wheel.

**C#:** `Graph GraphWheel(int n)`.

### GraphHypercube

**In plain words:** Builds a hypercube.

**C#:** `Graph GraphHypercube(int dimension)`.

### GraphCompleteBipartite

**In plain words:** Builds a complete bipartite graph.

**C#:** `Graph GraphCompleteBipartite(int first, int second)`.

### GraphGrid

**In plain words:** Builds a rectangular grid.

**C#:** `Graph GraphGrid(int rows, int columns)`.

### GraphPetersen

**In plain words:** Builds the Petersen graph.

**C#:** `Graph GraphPetersen()`.

### GraphFromEdges

**In plain words:** Builds a graph from `edge_count` pairs in edges.

**C#:** `Graph GraphFromEdges(int n, ReadOnlySpan<int> edges)`.

### AdjacencySpectrum

**In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written, which is the number of vertices. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**C#:** `int AdjacencySpectrum(in Graph g, Span<double> output)`.

**C# overload:** `int AdjacencySpectrum(in Graph g, Span<float> output)`.

### LaplacianSpectrum

**In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**C#:** `int LaplacianSpectrum(in Graph g, Span<double> output)`.

**C# overload:** `int LaplacianSpectrum(in Graph g, Span<float> output)`.

### SignlessLaplacianSpectrum

**In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**C#:** `int SignlessLaplacianSpectrum(in Graph g, Span<double> output)`.

**C# overload:** `int SignlessLaplacianSpectrum(in Graph g, Span<float> output)`.

### NormalizedLaplacianSpectrum

**In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**C#:** `int NormalizedLaplacianSpectrum(in Graph g, Span<double> output)`.

**C# overload:** `int NormalizedLaplacianSpectrum(in Graph g, Span<float> output)`.

### CharacteristicPolynomial

**In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**C#:** `Poly CharacteristicPolynomial(in Graph g)`.

### LaplacianCharacteristicPolynomial

**In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**C#:** `Poly LaplacianCharacteristicPolynomial(in Graph g)`.

### ChromaticPolynomial

**In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial in the number of colours, with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**C#:** `Poly ChromaticPolynomial(in Graph g)`.

### MatchingPolynomial

**In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**C#:** `Poly MatchingPolynomial(in Graph g)`.

### IndependencePolynomial

**In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**C#:** `Poly IndependencePolynomial(in Graph g)`.

### CliquePolynomial

**In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**C#:** `Poly CliquePolynomial(in Graph g)`.

### TuttePolynomial

**In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

**Inputs:** `g`: a graph with 0 to 24 edges and at most 32 vertices.

**Result:** A polynomial in two variables, with whole-number coefficients.

**It fails when:** the graph has more than 24 edges.

**C#:** `Tutte TuttePolynomial(in Graph g)`.

### ChromaticNumber

**In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of colours.

**It fails when:** it never fails for a valid graph.

**C#:** `int ChromaticNumber(in Graph g)`.

### IndependenceNumber

**In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**C#:** `int IndependenceNumber(in Graph g)`.

### CliqueNumber

**In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**C#:** `int CliqueNumber(in Graph g)`.

### ComponentCount

**In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** it never fails for a valid graph.

**C#:** `int ComponentCount(in Graph g)`.

### Diameter

**In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**C#:** `int Diameter(in Graph g)`.

### Radius

**In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**C#:** `int Radius(in Graph g)`.

### Girth

**In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no cycle.

**C#:** `int Girth(in Graph g)`.

### TriangleCount

**In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**C#:** `ulong TriangleCount(in Graph g)`.

### WienerIndex

**In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number.

**It fails when:** the graph has no vertices, or the graph is not connected.

**C#:** `ulong WienerIndex(in Graph g)`.

### PerfectMatchingCount

**In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**C#:** `UInt128 PerfectMatchingCount(in Graph g)`.

### SpanningTreeCount

**In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** the count is above the largest 128-bit whole number (for example, the complete graph on 32 vertices).

**C#:** `UInt128 SpanningTreeCount(in Graph g)`.

### LabeledGraphCount

**In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**C#:** `UInt128 LabeledGraphCount(int n)`.

### ConnectedLabeledGraphCount

**In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**C#:** `UInt128 ConnectedLabeledGraphCount(int n)`.

### LabeledTreeCount

**In plain words:** Tells you how many trees you can build on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 28.

**Result:** A whole number.

**It fails when:** `n` is above 28.

**C#:** `UInt128 LabeledTreeCount(int n)`.

### UnlabeledGraphCount

**In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**C#:** `UInt128 UnlabeledGraphCount(int n)`.

### UnlabeledTreeCount

**In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 84.

**Result:** A whole number.

**It fails when:** `n` is above 84.

**C#:** `UInt128 UnlabeledTreeCount(int n)`.

### SignlessLaplacianCharacteristicPolynomial

**In plain words:** Characteristic polynomial of the signless Laplacian.

**C#:** `Poly SignlessLaplacianCharacteristicPolynomial(in Graph g)`.

### DistanceCharacteristicPolynomial

**In plain words:** Characteristic polynomial of the distance matrix.

**C#:** `Poly DistanceCharacteristicPolynomial(in Graph g)`.

### SeidelCharacteristicPolynomial

**In plain words:** Characteristic polynomial of the Seidel matrix.

**C#:** `Poly SeidelCharacteristicPolynomial(in Graph g)`.

### LineGraph

**In plain words:** Returns line graph. Exact for both ABI names.

**C#:** `Graph LineGraph(in Graph g)`.

### ChromaticIndex

**In plain words:** Returns chromatic index. Exact for both ABI names.

**C#:** `int ChromaticIndex(in Graph g)`.

### AcyclicOrientationCount

**In plain words:** Returns acyclic orientation count. Exact for both ABI names.

**C#:** `UInt128 AcyclicOrientationCount(in Graph g)`.

### LabeledRootedTreeCount

**In plain words:** Returns labeled rooted tree count. Exact for both ABI names.

**C#:** `UInt128 LabeledRootedTreeCount(int n)`.

### LabeledForestCount

**In plain words:** Returns labeled forest count. Exact for both ABI names.

**C#:** `UInt128 LabeledForestCount(int n)`.

### UnlabeledRootedTreeCount

**In plain words:** Returns unlabeled rooted tree count. Exact for both ABI names.

**C#:** `UInt128 UnlabeledRootedTreeCount(int n)`.

### UnlabeledConnectedGraphCount

**In plain words:** Returns unlabeled connected graph count. Exact for both ABI names.

**C#:** `UInt128 UnlabeledConnectedGraphCount(int n)`.

### UnlabeledForestCount

**In plain words:** Returns unlabeled forest count. Exact for both ABI names.

**C#:** `UInt128 UnlabeledForestCount(int n)`.

### LabeledEvenGraphCount

**In plain words:** Returns labeled even graph count. Exact for both ABI names.

**C#:** `UInt128 LabeledEvenGraphCount(int n)`.

### LabeledBicolouredGraphCount

**In plain words:** Returns labeled bicoloured graph count. Exact for both ABI names.

**C#:** `UInt128 LabeledBicolouredGraphCount(int n)`.

### DominationPolynomial

**In plain words:** Returns domination polynomial. Exact for both ABI names.

**C#:** `Poly DominationPolynomial(in Graph g)`.

### DominationNumber

**In plain words:** Returns domination number. Exact for both ABI names.

**C#:** `int DominationNumber(in Graph g)`.

### IndependentDominationNumber

**In plain words:** Returns independent domination number. Exact for both ABI names.

**C#:** `int IndependentDominationNumber(in Graph g)`.

### VertexCoverNumber

**In plain words:** Returns vertex cover number. Exact for both ABI names.

**C#:** `int VertexCoverNumber(in Graph g)`.

### MatchingNumber

**In plain words:** Returns matching number. Exact for both ABI names.

**C#:** `int MatchingNumber(in Graph g)`.

### HosoyaIndex

**In plain words:** Returns hosoya index. Exact for both ABI names.

**C#:** `UInt128 HosoyaIndex(in Graph g)`.

### EdgeCoverNumber

**In plain words:** Returns edge cover number. Exact for both ABI names.

**C#:** `int EdgeCoverNumber(in Graph g)`.

### Center

**In plain words:** Returns center. Exact for both ABI names.

**C#:** `uint Center(in Graph g)`.

### Periphery

**In plain words:** Returns periphery. Exact for both ABI names.

**C#:** `uint Periphery(in Graph g)`.

### IsBipartite

**In plain words:** Returns is bipartite. Exact for both ABI names.

**C#:** `bool IsBipartite(in Graph g)`.

### OddGirth

**In plain words:** Returns odd girth. Exact for both ABI names.

**C#:** `int OddGirth(in Graph g)`.

### HyperWienerIndex

**In plain words:** Returns hyper wiener index. Exact for both ABI names.

**C#:** `ulong HyperWienerIndex(in Graph g)`.

### DegreeDistance

**In plain words:** Returns degree distance. Exact for both ABI names.

**C#:** `ulong DegreeDistance(in Graph g)`.

### GutmanIndex

**In plain words:** Returns gutman index. Exact for both ABI names.

**C#:** `ulong GutmanIndex(in Graph g)`.

### FlowPolynomial

**In plain words:** Returns flow polynomial. Exact for both ABI names.

**C#:** `Poly FlowPolynomial(in Graph g)`.

### ReliabilityPolynomial

**In plain words:** Returns reliability polynomial. Exact for both ABI names.

**C#:** `Poly ReliabilityPolynomial(in Graph g)`.

### Eccentricity

**In plain words:** Returns vertex eccentricity; exact for both ABI names.

**C#:** `int Eccentricity(in Graph g, int v)`.

### MaximumMatching

**In plain words:** Writes maximum matching pairs as consecutive endpoints; `out_len` is capacity in pairs.

**C#:** `(int A, int B)[] MaximumMatching(in Graph g)`.

### ProperColouringCount

**In plain words:** Returns the proper colouring count with k labelled colours.

**C#:** `UInt128 ProperColouringCount(in Graph g, uint k)`.

### WalkCount

**In plain words:** Returns the walk count of length k (at most 128).

**C#:** `UInt128 WalkCount(in Graph g, uint k)`.

### ClosedWalkCount

**In plain words:** Returns the closed walk count of length k (at most 128).

**C#:** `UInt128 ClosedWalkCount(in Graph g, uint k)`.

## Release notes

### 0.1.2

- First release of the C# and .NET binding for the C graph invariants library.
- Exact `UInt128` results, `double` and `float` spectra, and one exception type with the error kind.
- No third-party package.

Source and help: [C# package](https://github.com/ricemath/ricemath-graph-invariants/tree/main/csharp).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
