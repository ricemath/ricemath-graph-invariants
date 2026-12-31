# Visual Basic graph invariants

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-graph-invariants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-graph-invariants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-graph-invariants/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-graph-invariants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-graph-invariants/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-graph-invariants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-graph-invariants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-graph-invariants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-graph-invariants/blob/main/vb/README.md)

This library counts trees, colourings, matchings and graph families. It measures distances
and gives matrix eigenvalues. A graph has at most 32 vertices. Exact results use 128-bit
integers.

Visual Basic has no second package. A Visual Basic program for .NET calls the C# assembly
`RiceMath.GraphInvariants`. The page is for VB.NET with .NET 10 or newer. VBA in Office is not
covered: for Excel, read the page [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md).

## Install

Add the C# package to your project:

```
dotnet add package RiceMath.GraphInvariants
```

If the registry does not have this version, build it from the source. Run these steps in a copy of the repository:

1. Build the C library: `cargo build --release -p ricemath-graph-invariants-capi`
2. In your project file, add a project reference to the C# assembly:
   `<ProjectReference Include="<path of the copy>/csharp/src/RiceMath.GraphInvariants.csproj" />`
3. Set the environment variable `RICEMATH_GRAPH_INVARIANTS_LIB` to the full path of the built C library.
   The file is `target/release/libricemath_graph_invariants_capi.so` on Linux,
   `libricemath_graph_invariants_capi.dylib` on macOS and `ricemath_graph_invariants_capi.dll` on Windows.

The folder `vb/example` has a project file that does this. When no C library is found, the error names
the variable and the expected file name.

## Quick start

Save this as `Program.vb` in a project with the reference above:

```vb
Imports RiceMath.GraphInvariants

Module Example
    Sub Main()
        Dim petersen As Graph = GraphInvariants.GraphPetersen()
        Console.WriteLine("SpanningTreeCount: " & GraphInvariants.SpanningTreeCount(petersen).ToString())
        Console.WriteLine("ChromaticNumber: " & GraphInvariants.ChromaticNumber(petersen).ToString())
        Console.WriteLine("Girth: " & GraphInvariants.Girth(petersen).ToString())
        Try
            GraphInvariants.Diameter(GraphInvariants.GraphEmpty(0))
        Catch ex As RiceMathException
            Console.WriteLine("Diameter(empty): " & ex.Kind.ToString() & " | " & ex.Field & " | " & ex.Reason)
        End Try
    End Sub
End Module
```

The program prints:

```text
SpanningTreeCount: 2000
ChromaticNumber: 3
Girth: 5
Diameter(empty): NoValue |  | the graph has no vertices
```

## Errors and results

A failed call throws `RiceMathException`. Catch it with `Catch ex As RiceMathException`.
`Kind` tells the type of the error: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
`Field` names the input at fault (it can be empty) and `Reason` explains the error.
No status number comes back to you, and the program can continue after an error.

Exact counts have the type `UInt128`: use `.ToString()` to print them. A polynomial is a `Poly` with
signed coefficients, from the constant term. A Tutte polynomial is a `Tutte`. A `Graph` is an
immutable value. Spectrum functions fill an array that you give (`Double()` or `Single()`) and
return the number of values written. This library has no call that gives a measured number with a
standard deviation, so there is no such result to read.

## Functions

All functions are shared members of `GraphInvariants`. Vertex indices start at zero.
Parameters named `g` take a `Graph`. The table has one line for each function.

| Function | Visual Basic call | What it does |
|---|---|---|
| Version | `GraphInvariants.Version` | Returns the core version as a static nul-terminated string. |
| GraphEmpty | `GraphInvariants.GraphEmpty` | Builds an empty graph. |
| GraphPath | `GraphInvariants.GraphPath` | Builds a path. |
| GraphCycle | `GraphInvariants.GraphCycle` | Builds a cycle. |
| GraphComplete | `GraphInvariants.GraphComplete` | Builds a complete graph. |
| GraphStar | `GraphInvariants.GraphStar` | Builds a star. |
| GraphWheel | `GraphInvariants.GraphWheel` | Builds a wheel. |
| GraphHypercube | `GraphInvariants.GraphHypercube` | Builds a hypercube. |
| GraphCompleteBipartite | `GraphInvariants.GraphCompleteBipartite` | Builds a complete bipartite graph. |
| GraphGrid | `GraphInvariants.GraphGrid` | Builds a rectangular grid. |
| GraphPetersen | `GraphInvariants.GraphPetersen` | Builds the Petersen graph. |
| GraphFromEdges | `GraphInvariants.GraphFromEdges` | Builds a graph from `edge_count` pairs in edges. |
| AdjacencySpectrum | `GraphInvariants.AdjacencySpectrum` | Gives the eigenvalues of the adjacency matrix. |
| LaplacianSpectrum | `GraphInvariants.LaplacianSpectrum` | Gives the eigenvalues of the Laplacian matrix. |
| SignlessLaplacianSpectrum | `GraphInvariants.SignlessLaplacianSpectrum` | Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). |
| NormalizedLaplacianSpectrum | `GraphInvariants.NormalizedLaplacianSpectrum` | Gives the eigenvalues of the normalized Laplacian matrix. |
| CharacteristicPolynomial | `GraphInvariants.CharacteristicPolynomial` | Gives the exact polynomial whose roots are the adjacency eigenvalues. |
| LaplacianCharacteristicPolynomial | `GraphInvariants.LaplacianCharacteristicPolynomial` | Gives the exact polynomial whose roots are the Laplacian eigenvalues. |
| ChromaticPolynomial | `GraphInvariants.ChromaticPolynomial` | Tells you, for each number of colours, how many proper colourings the graph has. |
| MatchingPolynomial | `GraphInvariants.MatchingPolynomial` | Counts the matchings of each size and gives them as one polynomial. |
| IndependencePolynomial | `GraphInvariants.IndependencePolynomial` | Counts the independent sets of each size and gives them as one polynomial. |
| CliquePolynomial | `GraphInvariants.CliquePolynomial` | Counts the cliques of each size and gives them as one polynomial. |
| TuttePolynomial | `GraphInvariants.TuttePolynomial` | Gives the Tutte polynomial of a graph. |
| ChromaticNumber | `GraphInvariants.ChromaticNumber` | Tells you the fewest colours that colour the graph properly. |
| IndependenceNumber | `GraphInvariants.IndependenceNumber` | Tells you the size of the largest independent set. |
| CliqueNumber | `GraphInvariants.CliqueNumber` | Tells you the size of the largest clique. |
| ComponentCount | `GraphInvariants.ComponentCount` | Tells you how many separate pieces the graph has. |
| Diameter | `GraphInvariants.Diameter` | Tells you the longest of all the shortest trips between two vertices. |
| Radius | `GraphInvariants.Radius` | Tells you how far the best-placed vertex is from the vertex that is farthest from it. |
| Girth | `GraphInvariants.Girth` | Tells you the length of the shortest cycle. |
| TriangleCount | `GraphInvariants.TriangleCount` | Tells you how many triangles the graph has. |
| WienerIndex | `GraphInvariants.WienerIndex` | Adds up the shortest distances of all pairs of vertices. |
| PerfectMatchingCount | `GraphInvariants.PerfectMatchingCount` | Tells you how many ways you can pair all vertices so that each vertex is in one pair. |
| SpanningTreeCount | `GraphInvariants.SpanningTreeCount` | Tells you how many different spanning trees a graph has. |
| LabeledGraphCount | `GraphInvariants.LabeledGraphCount` | Tells you how many different graphs you can draw on `n` named vertices. |
| ConnectedLabeledGraphCount | `GraphInvariants.ConnectedLabeledGraphCount` | Tells you how many of the graphs on `n` named vertices are in one piece. |
| LabeledTreeCount | `GraphInvariants.LabeledTreeCount` | Tells you how many trees you can build on `n` named vertices. |
| UnlabeledGraphCount | `GraphInvariants.UnlabeledGraphCount` | Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices. |
| UnlabeledTreeCount | `GraphInvariants.UnlabeledTreeCount` | Tells you how many trees on `n` vertices are different when you ignore the names of the vertices. |
| SignlessLaplacianCharacteristicPolynomial | `GraphInvariants.SignlessLaplacianCharacteristicPolynomial` | Characteristic polynomial of the signless Laplacian. |
| DistanceCharacteristicPolynomial | `GraphInvariants.DistanceCharacteristicPolynomial` | Characteristic polynomial of the distance matrix. |
| SeidelCharacteristicPolynomial | `GraphInvariants.SeidelCharacteristicPolynomial` | Characteristic polynomial of the Seidel matrix. |
| LineGraph | `GraphInvariants.LineGraph` | Returns line graph. |
| ChromaticIndex | `GraphInvariants.ChromaticIndex` | Returns chromatic index. |
| AcyclicOrientationCount | `GraphInvariants.AcyclicOrientationCount` | Returns acyclic orientation count. |
| LabeledRootedTreeCount | `GraphInvariants.LabeledRootedTreeCount` | Returns labeled rooted tree count. |
| LabeledForestCount | `GraphInvariants.LabeledForestCount` | Returns labeled forest count. |
| UnlabeledRootedTreeCount | `GraphInvariants.UnlabeledRootedTreeCount` | Returns unlabeled rooted tree count. |
| UnlabeledConnectedGraphCount | `GraphInvariants.UnlabeledConnectedGraphCount` | Returns unlabeled connected graph count. |
| UnlabeledForestCount | `GraphInvariants.UnlabeledForestCount` | Returns unlabeled forest count. |
| LabeledEvenGraphCount | `GraphInvariants.LabeledEvenGraphCount` | Returns labeled even graph count. |
| LabeledBicolouredGraphCount | `GraphInvariants.LabeledBicolouredGraphCount` | Returns labeled bicoloured graph count. |
| DominationPolynomial | `GraphInvariants.DominationPolynomial` | Returns domination polynomial. |
| DominationNumber | `GraphInvariants.DominationNumber` | Returns domination number. |
| IndependentDominationNumber | `GraphInvariants.IndependentDominationNumber` | Returns independent domination number. |
| VertexCoverNumber | `GraphInvariants.VertexCoverNumber` | Returns vertex cover number. |
| MatchingNumber | `GraphInvariants.MatchingNumber` | Returns matching number. |
| HosoyaIndex | `GraphInvariants.HosoyaIndex` | Returns hosoya index. |
| EdgeCoverNumber | `GraphInvariants.EdgeCoverNumber` | Returns edge cover number. |
| Center | `GraphInvariants.Center` | Returns center. |
| Periphery | `GraphInvariants.Periphery` | Returns periphery. |
| IsBipartite | `GraphInvariants.IsBipartite` | Returns is bipartite. |
| OddGirth | `GraphInvariants.OddGirth` | Returns odd girth. |
| HyperWienerIndex | `GraphInvariants.HyperWienerIndex` | Returns hyper wiener index. |
| DegreeDistance | `GraphInvariants.DegreeDistance` | Returns degree distance. |
| GutmanIndex | `GraphInvariants.GutmanIndex` | Returns gutman index. |
| FlowPolynomial | `GraphInvariants.FlowPolynomial` | Returns flow polynomial. |
| ReliabilityPolynomial | `GraphInvariants.ReliabilityPolynomial` | Returns reliability polynomial. |
| Eccentricity | `GraphInvariants.Eccentricity` | Returns vertex eccentricity; exact for both ABI names. |
| MaximumMatching | `GraphInvariants.MaximumMatching` | Writes maximum matching pairs as consecutive endpoints; `out_len` is capacity in pairs. |
| ProperColouringCount | `GraphInvariants.ProperColouringCount` | Returns the proper colouring count with k labelled colours. |
| WalkCount | `GraphInvariants.WalkCount` | Returns the walk count of length k (at most 128). |
| ClosedWalkCount | `GraphInvariants.ClosedWalkCount` | Returns the closed walk count of length k (at most 128). |

### Version

**In plain words:** Returns the core version as a static nul-terminated string.

**Visual Basic:** `GraphInvariants.Version`.

### GraphEmpty

**In plain words:** Builds an empty graph.

**Visual Basic:** `GraphInvariants.GraphEmpty`.

### GraphPath

**In plain words:** Builds a path.

**Visual Basic:** `GraphInvariants.GraphPath`.

### GraphCycle

**In plain words:** Builds a cycle.

**Visual Basic:** `GraphInvariants.GraphCycle`.

### GraphComplete

**In plain words:** Builds a complete graph.

**Visual Basic:** `GraphInvariants.GraphComplete`.

### GraphStar

**In plain words:** Builds a star.

**Visual Basic:** `GraphInvariants.GraphStar`.

### GraphWheel

**In plain words:** Builds a wheel.

**Visual Basic:** `GraphInvariants.GraphWheel`.

### GraphHypercube

**In plain words:** Builds a hypercube.

**Visual Basic:** `GraphInvariants.GraphHypercube`.

### GraphCompleteBipartite

**In plain words:** Builds a complete bipartite graph.

**Visual Basic:** `GraphInvariants.GraphCompleteBipartite`.

### GraphGrid

**In plain words:** Builds a rectangular grid.

**Visual Basic:** `GraphInvariants.GraphGrid`.

### GraphPetersen

**In plain words:** Builds the Petersen graph.

**Visual Basic:** `GraphInvariants.GraphPetersen`.

### GraphFromEdges

**In plain words:** Builds a graph from `edge_count` pairs in edges.

**Visual Basic:** `GraphInvariants.GraphFromEdges`.

### AdjacencySpectrum

**In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written, which is the number of vertices. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Visual Basic:** `GraphInvariants.AdjacencySpectrum`.

### LaplacianSpectrum

**In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Visual Basic:** `GraphInvariants.LaplacianSpectrum`.

### SignlessLaplacianSpectrum

**In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Visual Basic:** `GraphInvariants.SignlessLaplacianSpectrum`.

### NormalizedLaplacianSpectrum

**In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

**Inputs:** `g`: a graph, 1 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Visual Basic:** `GraphInvariants.NormalizedLaplacianSpectrum`.

### CharacteristicPolynomial

**In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**Visual Basic:** `GraphInvariants.CharacteristicPolynomial`.

### LaplacianCharacteristicPolynomial

**In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**Visual Basic:** `GraphInvariants.LaplacianCharacteristicPolynomial`.

### ChromaticPolynomial

**In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial in the number of colours, with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Visual Basic:** `GraphInvariants.ChromaticPolynomial`.

### MatchingPolynomial

**In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Visual Basic:** `GraphInvariants.MatchingPolynomial`.

### IndependencePolynomial

**In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Visual Basic:** `GraphInvariants.IndependencePolynomial`.

### CliquePolynomial

**In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Visual Basic:** `GraphInvariants.CliquePolynomial`.

### TuttePolynomial

**In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

**Inputs:** `g`: a graph with 0 to 24 edges and at most 32 vertices.

**Result:** A polynomial in two variables, with whole-number coefficients.

**It fails when:** the graph has more than 24 edges.

**Visual Basic:** `GraphInvariants.TuttePolynomial`.

### ChromaticNumber

**In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of colours.

**It fails when:** it never fails for a valid graph.

**Visual Basic:** `GraphInvariants.ChromaticNumber`.

### IndependenceNumber

**In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**Visual Basic:** `GraphInvariants.IndependenceNumber`.

### CliqueNumber

**In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**Visual Basic:** `GraphInvariants.CliqueNumber`.

### ComponentCount

**In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** it never fails for a valid graph.

**Visual Basic:** `GraphInvariants.ComponentCount`.

### Diameter

**In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Visual Basic:** `GraphInvariants.Diameter`.

### Radius

**In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Visual Basic:** `GraphInvariants.Radius`.

### Girth

**In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no cycle.

**Visual Basic:** `GraphInvariants.Girth`.

### TriangleCount

**In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**Visual Basic:** `GraphInvariants.TriangleCount`.

### WienerIndex

**In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Visual Basic:** `GraphInvariants.WienerIndex`.

### PerfectMatchingCount

**In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**Visual Basic:** `GraphInvariants.PerfectMatchingCount`.

### SpanningTreeCount

**In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** the count is above the largest 128-bit whole number (for example, the complete graph on 32 vertices).

**Visual Basic:** `GraphInvariants.SpanningTreeCount`.

### LabeledGraphCount

**In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Visual Basic:** `GraphInvariants.LabeledGraphCount`.

### ConnectedLabeledGraphCount

**In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Visual Basic:** `GraphInvariants.ConnectedLabeledGraphCount`.

### LabeledTreeCount

**In plain words:** Tells you how many trees you can build on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 28.

**Result:** A whole number.

**It fails when:** `n` is above 28.

**Visual Basic:** `GraphInvariants.LabeledTreeCount`.

### UnlabeledGraphCount

**In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Visual Basic:** `GraphInvariants.UnlabeledGraphCount`.

### UnlabeledTreeCount

**In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 84.

**Result:** A whole number.

**It fails when:** `n` is above 84.

**Visual Basic:** `GraphInvariants.UnlabeledTreeCount`.

### SignlessLaplacianCharacteristicPolynomial

**In plain words:** Characteristic polynomial of the signless Laplacian.

**Visual Basic:** `GraphInvariants.SignlessLaplacianCharacteristicPolynomial`.

### DistanceCharacteristicPolynomial

**In plain words:** Characteristic polynomial of the distance matrix.

**Visual Basic:** `GraphInvariants.DistanceCharacteristicPolynomial`.

### SeidelCharacteristicPolynomial

**In plain words:** Characteristic polynomial of the Seidel matrix.

**Visual Basic:** `GraphInvariants.SeidelCharacteristicPolynomial`.

### LineGraph

**In plain words:** Returns line graph. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.LineGraph`.

### ChromaticIndex

**In plain words:** Returns chromatic index. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.ChromaticIndex`.

### AcyclicOrientationCount

**In plain words:** Returns acyclic orientation count. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.AcyclicOrientationCount`.

### LabeledRootedTreeCount

**In plain words:** Returns labeled rooted tree count. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.LabeledRootedTreeCount`.

### LabeledForestCount

**In plain words:** Returns labeled forest count. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.LabeledForestCount`.

### UnlabeledRootedTreeCount

**In plain words:** Returns unlabeled rooted tree count. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.UnlabeledRootedTreeCount`.

### UnlabeledConnectedGraphCount

**In plain words:** Returns unlabeled connected graph count. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.UnlabeledConnectedGraphCount`.

### UnlabeledForestCount

**In plain words:** Returns unlabeled forest count. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.UnlabeledForestCount`.

### LabeledEvenGraphCount

**In plain words:** Returns labeled even graph count. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.LabeledEvenGraphCount`.

### LabeledBicolouredGraphCount

**In plain words:** Returns labeled bicoloured graph count. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.LabeledBicolouredGraphCount`.

### DominationPolynomial

**In plain words:** Returns domination polynomial. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.DominationPolynomial`.

### DominationNumber

**In plain words:** Returns domination number. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.DominationNumber`.

### IndependentDominationNumber

**In plain words:** Returns independent domination number. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.IndependentDominationNumber`.

### VertexCoverNumber

**In plain words:** Returns vertex cover number. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.VertexCoverNumber`.

### MatchingNumber

**In plain words:** Returns matching number. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.MatchingNumber`.

### HosoyaIndex

**In plain words:** Returns hosoya index. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.HosoyaIndex`.

### EdgeCoverNumber

**In plain words:** Returns edge cover number. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.EdgeCoverNumber`.

### Center

**In plain words:** Returns center. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.Center`.

### Periphery

**In plain words:** Returns periphery. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.Periphery`.

### IsBipartite

**In plain words:** Returns is bipartite. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.IsBipartite`.

### OddGirth

**In plain words:** Returns odd girth. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.OddGirth`.

### HyperWienerIndex

**In plain words:** Returns hyper wiener index. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.HyperWienerIndex`.

### DegreeDistance

**In plain words:** Returns degree distance. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.DegreeDistance`.

### GutmanIndex

**In plain words:** Returns gutman index. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.GutmanIndex`.

### FlowPolynomial

**In plain words:** Returns flow polynomial. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.FlowPolynomial`.

### ReliabilityPolynomial

**In plain words:** Returns reliability polynomial. Exact for both ABI names.

**Visual Basic:** `GraphInvariants.ReliabilityPolynomial`.

### Eccentricity

**In plain words:** Returns vertex eccentricity; exact for both ABI names.

**Visual Basic:** `GraphInvariants.Eccentricity`.

### MaximumMatching

**In plain words:** Writes maximum matching pairs as consecutive endpoints; `out_len` is capacity in pairs.

**Visual Basic:** `GraphInvariants.MaximumMatching`.

### ProperColouringCount

**In plain words:** Returns the proper colouring count with k labelled colours.

**Visual Basic:** `GraphInvariants.ProperColouringCount`.

### WalkCount

**In plain words:** Returns the walk count of length k (at most 128).

**Visual Basic:** `GraphInvariants.WalkCount`.

### ClosedWalkCount

**In plain words:** Returns the closed walk count of length k (at most 128).

**Visual Basic:** `GraphInvariants.ClosedWalkCount`.

## Release notes

Install with `dotnet add package RiceMath.GraphInvariants`. If the registry does not have this version, build it from the source as in Install.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
