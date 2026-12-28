# Swift graph invariants

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-graph-invariants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-graph-invariants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-graph-invariants/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-graph-invariants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-graph-invariants/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-graph-invariants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-graph-invariants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-graph-invariants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-graph-invariants/blob/main/vb/README.md)

This library counts trees, colourings, matchings and graph families. It measures distances
and gives matrix eigenvalues. A graph has at most 32 vertices. Exact results use 128-bit
integers. The Swift package is `RiceMathGraphInvariants`. It needs Swift 6 on Linux.
It calls the C library of this project and has no other dependency. The parts for iPhone
and Mac are not in this release.

## Install

Build the C library with cargo. Then use a path dependency on the `swift/` folder.
Run these steps in a copy of the repository:

1. Build the C library: `cargo build --release -p ricemath-graph-invariants-capi`
   (the library is `target/release/libricemath_graph_invariants_capi.so`).
2. In the `Package.swift` of your program, add the dependency and the product:

```swift
dependencies: [.package(path: "../path/to/ricemath-graph-invariants/swift")],
targets: [
    .executableTarget(
        name: "MyProgram",
        dependencies: [.product(name: "RiceMathGraphInvariants", package: "swift")]
    ),
],
```

3. Tell the linker where the C library is. Use the full path of `target/release`:
   `swift build -Xlinker -L/full/path/target/release -Xlinker -rpath -Xlinker /full/path/target/release`

The package is not on a package index. Use the path dependency.

## Quick start

Save this as `main.swift` in an executable target:

```swift
import RiceMathGraphInvariants

do {
    let graph = try graphPetersen()
    print("spanningTreeCount: \(try spanningTreeCount(graph))")
    print("chromaticNumber: \(try chromaticNumber(graph))")
    print("girth: \(try girth(graph))")
    _ = try diameter(try graphEmpty(0))
} catch let error as InvariantsError {
    print("diameter(empty): \(error.kind) \(error.reason)")
}
```

```text
spanningTreeCount: 2000
chromaticNumber: 3
girth: 5
diameter(empty): noValue the graph has no vertices
```

## Errors and number types

A failed C call throws an `InvariantsError`. A call gives no status number. `kind` is an
`ErrorKind`: `invalidInput`, `noValue`, `nullPointer`, `panic` or `unknownError`. `field` names
the input and `reason` explains the error. `code` is the C status code. `set` tells which
numeric details are present: `expected` uses bit 1, `found` bit 2, `index` bit 4,
`expectedValue` bit 8 and `foundValue` bit 16. Read a numeric detail only when its bit is set.
The program continues after an error. A call that fails gives no result.

Exact counts are `UInt128`, `UInt64`, `Int` or `UInt32`. A polynomial is a `Polynomial`
with `coefficients` of type `Int128`, from the constant term. A Tutte polynomial is a `Tutte`
with `coefficient(x:y:)`. A graph is a `Graph` with `n`, `adjacency` and `hasEdge(_:_:)`.
All of these types are `Sendable`, so you can share them between threads.

## Results with a standard deviation

No call in this library gives a standard deviation or a note about uncertainty. Each result
is exact, or it is a list of decimal numbers (a spectrum). A spectrum has a `Double` form and a
`Float` form. Write `as: Float.self` to get the `Float` form. A `Float` result is correct to
about 2^-23 of the largest value. A `Double` result is correct to about 2^-52 of the largest
value, times a small factor for the size of the graph.

## Functions

<!-- swift-functions: begin -->
| Function | Inputs (with units) | Result (with unit) |
| --- | --- | --- |
| `graphEmpty` | `n`: whole number (count or vertex index, no unit) | graph (at most 32 vertices) |
| `graphPath` | `n`: whole number (count or vertex index, no unit) | graph (at most 32 vertices) |
| `graphCycle` | `n`: whole number (count or vertex index, no unit) | graph (at most 32 vertices) |
| `graphComplete` | `n`: whole number (count or vertex index, no unit) | graph (at most 32 vertices) |
| `graphStar` | `n`: whole number (count or vertex index, no unit) | graph (at most 32 vertices) |
| `graphWheel` | `n`: whole number (count or vertex index, no unit) | graph (at most 32 vertices) |
| `graphHypercube` | `d`: whole number (count or vertex index, no unit) | graph (at most 32 vertices) |
| `graphCompleteBipartite` | `a`: whole number (count or vertex index, no unit); `b`: whole number (count or vertex index, no unit) | graph (at most 32 vertices) |
| `graphGrid` | `r`: whole number (count or vertex index, no unit); `c`: whole number (count or vertex index, no unit) | graph (at most 32 vertices) |
| `graphPetersen` | none | graph (at most 32 vertices) |
| `graphFromEdges` | `n`: whole number (count or vertex index, no unit); `edges`: list of whole numbers (vertex indices, two for each edge) | graph (at most 32 vertices) |
| `adjacencySpectrum` (also with `as: Float.self`, result `[Float]`; `capacity` is the size of the output buffer, default `g.n`) | `g`: graph (0 to 32 vertices) | decimal numbers, ascending (no unit) |
| `laplacianSpectrum` (also with `as: Float.self`, result `[Float]`; `capacity` is the size of the output buffer, default `g.n`) | `g`: graph (0 to 32 vertices) | decimal numbers, ascending (no unit) |
| `signlessLaplacianSpectrum` (also with `as: Float.self`, result `[Float]`; `capacity` is the size of the output buffer, default `g.n`) | `g`: graph (0 to 32 vertices) | decimal numbers, ascending (no unit) |
| `normalizedLaplacianSpectrum` (also with `as: Float.self`, result `[Float]`; `capacity` is the size of the output buffer, default `g.n`) | `g`: graph (0 to 32 vertices) | decimal numbers, ascending (no unit) |
| `characteristicPolynomial` | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `laplacianCharacteristicPolynomial` | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `chromaticPolynomial` | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `matchingPolynomial` | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `independencePolynomial` | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `cliquePolynomial` | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `tuttePolynomial` | `g`: graph (0 to 32 vertices) | 625 coefficients (no unit) |
| `chromaticNumber` | `g`: graph (0 to 32 vertices) | whole number (count, vertex index or edge count) |
| `independenceNumber` | `g`: graph (0 to 32 vertices) | whole number (count, vertex index or edge count) |
| `cliqueNumber` | `g`: graph (0 to 32 vertices) | whole number (count, vertex index or edge count) |
| `componentCount` | `g`: graph (0 to 32 vertices) | whole number (count, vertex index or edge count) |
| `diameter` | `g`: graph (0 to 32 vertices) | whole number (count, vertex index or edge count) |
| `radius` | `g`: graph (0 to 32 vertices) | whole number (count, vertex index or edge count) |
| `girth` | `g`: graph (0 to 32 vertices) | whole number (count, vertex index or edge count) |
| `triangleCount` | `g`: graph (0 to 32 vertices) | whole number (count) |
| `wienerIndex` | `g`: graph (0 to 32 vertices) | whole number (count) |
| `perfectMatchingCount` | `g`: graph (0 to 32 vertices) | exact count (unsigned 128-bit, no unit) |
| `spanningTreeCount` | `g`: graph (0 to 32 vertices) | exact count (unsigned 128-bit, no unit) |
| `labeledGraphCount` | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `connectedLabeledGraphCount` | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `labeledTreeCount` | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `unlabeledGraphCount` | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `unlabeledTreeCount` | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `signlessLaplacianCharacteristicPolynomial` | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `distanceCharacteristicPolynomial` | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `seidelCharacteristicPolynomial` | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `lineGraph` (also `lineGraphF32`) | `g`: graph (0 to 32 vertices) | graph (at most 32 vertices) |
| `chromaticIndex` (also `chromaticIndexF32`) | `g`: graph (0 to 32 vertices) | whole number (count, vertex index or edge count) |
| `acyclicOrientationCount` (also `acyclicOrientationCountF32`) | `g`: graph (0 to 32 vertices) | exact count (unsigned 128-bit, no unit) |
| `labeledRootedTreeCount` (also `labeledRootedTreeCountF32`) | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `labeledForestCount` (also `labeledForestCountF32`) | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `unlabeledRootedTreeCount` (also `unlabeledRootedTreeCountF32`) | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `unlabeledConnectedGraphCount` (also `unlabeledConnectedGraphCountF32`) | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `unlabeledForestCount` (also `unlabeledForestCountF32`) | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `labeledEvenGraphCount` (also `labeledEvenGraphCountF32`) | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `labeledBicolouredGraphCount` (also `labeledBicolouredGraphCountF32`) | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `dominationPolynomial` (also `dominationPolynomialF32`) | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `dominationNumber` (also `dominationNumberF32`) | `g`: graph (0 to 32 vertices) | whole number (count, vertex index or edge count) |
| `independentDominationNumber` (also `independentDominationNumberF32`) | `g`: graph (0 to 32 vertices) | whole number (count, vertex index or edge count) |
| `vertexCoverNumber` (also `vertexCoverNumberF32`) | `g`: graph (0 to 32 vertices) | whole number (count, vertex index or edge count) |
| `matchingNumber` (also `matchingNumberF32`) | `g`: graph (0 to 32 vertices) | whole number (count, vertex index or edge count) |
| `hosoyaIndex` (also `hosoyaIndexF32`) | `g`: graph (0 to 32 vertices) | exact count (unsigned 128-bit, no unit) |
| `edgeCoverNumber` (also `edgeCoverNumberF32`) | `g`: graph (0 to 32 vertices) | whole number (count, vertex index or edge count) |
| `center` (also `centerF32`) | `g`: graph (0 to 32 vertices) | whole number (set of vertices, one bit for each vertex) |
| `periphery` (also `peripheryF32`) | `g`: graph (0 to 32 vertices) | whole number (set of vertices, one bit for each vertex) |
| `isBipartite` (also `isBipartiteF32`) | `g`: graph (0 to 32 vertices) | true or false |
| `oddGirth` (also `oddGirthF32`) | `g`: graph (0 to 32 vertices) | whole number (count, vertex index or edge count) |
| `hyperWienerIndex` (also `hyperWienerIndexF32`) | `g`: graph (0 to 32 vertices) | whole number (count) |
| `degreeDistance` (also `degreeDistanceF32`) | `g`: graph (0 to 32 vertices) | whole number (count) |
| `gutmanIndex` (also `gutmanIndexF32`) | `g`: graph (0 to 32 vertices) | whole number (count) |
| `flowPolynomial` (also `flowPolynomialF32`) | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `reliabilityPolynomial` (also `reliabilityPolynomialF32`) | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `eccentricity` (also `eccentricityF32`) | `g`: graph (0 to 32 vertices); `v`: whole number (count or vertex index, no unit) | whole number (count, vertex index or edge count) |
| `maximumMatching` (also `maximumMatchingF32`) | `g`: graph (0 to 32 vertices) | vertex pairs (vertex indices) |
| `properColouringCount` (also `properColouringCountF32`) | `g`: graph (0 to 32 vertices); `k`: whole number (no unit) | exact count (unsigned 128-bit, no unit) |
| `walkCount` | `g`: graph (0 to 32 vertices); `k`: whole number (no unit) | exact count (unsigned 128-bit, no unit) |
| `closedWalkCount` | `g`: graph (0 to 32 vertices); `k`: whole number (no unit) | exact count (unsigned 128-bit, no unit) |

### adjacencySpectrum

**In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

**Inputs:** `g`: a graph, 0 to 32 vertices. `capacity`: optional size of the output buffer (default: the number of vertices); `as: Float.self` gives `Float` values.

**Result:** The values written, which is the number of vertices. The result lists the values from low to high.

**It fails when:** `capacity` is too small, or the method does not settle after 64 sweeps.

**Swift:** `func adjacencySpectrum(_ g: Graph, capacity: Int? = nil) throws -> [Double]`.

### laplacianSpectrum

**In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

**Inputs:** `g`: a graph, 0 to 32 vertices. `capacity`: optional size of the output buffer (default: the number of vertices); `as: Float.self` gives `Float` values.

**Result:** The values written. The result lists the values from low to high.

**It fails when:** `capacity` is too small, or the method does not settle after 64 sweeps.

**Swift:** `func laplacianSpectrum(_ g: Graph, capacity: Int? = nil) throws -> [Double]`.

### signlessLaplacianSpectrum

**In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

**Inputs:** `g`: a graph, 0 to 32 vertices. `capacity`: optional size of the output buffer (default: the number of vertices); `as: Float.self` gives `Float` values.

**Result:** The values written. The result lists the values from low to high.

**It fails when:** `capacity` is too small, or the method does not settle after 64 sweeps.

**Swift:** `func signlessLaplacianSpectrum(_ g: Graph, capacity: Int? = nil) throws -> [Double]`.

### normalizedLaplacianSpectrum

**In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

**Inputs:** `g`: a graph, 0 to 32 vertices. `capacity`: optional size of the output buffer (default: the number of vertices); `as: Float.self` gives `Float` values.

**Result:** The values written. The result lists the values from low to high.

**It fails when:** `capacity` is too small, or the method does not settle after 64 sweeps.

**Swift:** `func normalizedLaplacianSpectrum(_ g: Graph, capacity: Int? = nil) throws -> [Double]`.

### spanningTreeCount

**In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** the count is above the largest 128-bit whole number (for example, the complete graph on 32 vertices).

**Swift:** `func spanningTreeCount(_ g: Graph) throws -> UInt128`.

### characteristicPolynomial

**In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**Swift:** `func characteristicPolynomial(_ g: Graph) throws -> Polynomial`.

### laplacianCharacteristicPolynomial

**In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**Swift:** `func laplacianCharacteristicPolynomial(_ g: Graph) throws -> Polynomial`.

### chromaticPolynomial

**In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial in the number of colours, with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Swift:** `func chromaticPolynomial(_ g: Graph) throws -> Polynomial`.

### chromaticNumber

**In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of colours.

**It fails when:** it never fails for a valid graph.

**Swift:** `func chromaticNumber(_ g: Graph) throws -> Int`.

### tuttePolynomial

**In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

**Inputs:** `g`: a graph with 0 to 24 edges and at most 32 vertices.

**Result:** A polynomial in two variables, with whole-number coefficients.

**It fails when:** the graph has more than 24 edges.

**Swift:** `func tuttePolynomial(_ g: Graph) throws -> Tutte`.

### matchingPolynomial

**In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Swift:** `func matchingPolynomial(_ g: Graph) throws -> Polynomial`.

### perfectMatchingCount

**In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**Swift:** `func perfectMatchingCount(_ g: Graph) throws -> UInt128`.

### independencePolynomial

**In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Swift:** `func independencePolynomial(_ g: Graph) throws -> Polynomial`.

### cliquePolynomial

**In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Swift:** `func cliquePolynomial(_ g: Graph) throws -> Polynomial`.

### independenceNumber

**In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**Swift:** `func independenceNumber(_ g: Graph) throws -> Int`.

### cliqueNumber

**In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**Swift:** `func cliqueNumber(_ g: Graph) throws -> Int`.

### labeledGraphCount

**In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Swift:** `func labeledGraphCount(_ n: Int) throws -> UInt128`.

### connectedLabeledGraphCount

**In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Swift:** `func connectedLabeledGraphCount(_ n: Int) throws -> UInt128`.

### labeledTreeCount

**In plain words:** Tells you how many trees you can build on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 28.

**Result:** A whole number.

**It fails when:** `n` is above 28.

**Swift:** `func labeledTreeCount(_ n: Int) throws -> UInt128`.

### unlabeledGraphCount

**In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Swift:** `func unlabeledGraphCount(_ n: Int) throws -> UInt128`.

### unlabeledTreeCount

**In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 84.

**Result:** A whole number.

**It fails when:** `n` is above 84.

**Swift:** `func unlabeledTreeCount(_ n: Int) throws -> UInt128`.

### componentCount

**In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** it never fails for a valid graph.

**Swift:** `func componentCount(_ g: Graph) throws -> Int`.

### diameter

**In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Swift:** `func diameter(_ g: Graph) throws -> Int`.

### radius

**In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Swift:** `func radius(_ g: Graph) throws -> Int`.

### wienerIndex

**In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Swift:** `func wienerIndex(_ g: Graph) throws -> UInt64`.

### girth

**In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no cycle.

**Swift:** `func girth(_ g: Graph) throws -> Int`.

### triangleCount

**In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**Swift:** `func triangleCount(_ g: Graph) throws -> UInt64`.

### signlessLaplacianCharacteristicPolynomial

Gives the characteristic polynomial of the degrees-plus-adjacency matrix.

**Swift:** `func signlessLaplacianCharacteristicPolynomial(_ g: Graph) throws -> Polynomial`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `Int128` coefficients, starting at power zero; dimensionless.

### distanceCharacteristicPolynomial

Gives the characteristic polynomial of the distance matrix. The graph must be connected.

**Swift:** `func distanceCharacteristicPolynomial(_ g: Graph) throws -> Polynomial`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `Int128` coefficients, starting at power zero; dimensionless.

### seidelCharacteristicPolynomial

Gives the characteristic polynomial of the Seidel matrix, with -1 at edges and 1 at other off-diagonal positions.

**Swift:** `func seidelCharacteristicPolynomial(_ g: Graph) throws -> Polynomial`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `Int128` coefficients, starting at power zero; dimensionless.

### lineGraph

Makes a graph with one vertex per edge of g. Two new vertices are joined when their edges share an endpoint. The result must fit 32 vertices.

**Swift:** `func lineGraph(_ g: Graph) throws -> Graph`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a new immutable `Graph`; vertex indices start at zero.

### chromaticIndex

Gives the fewest edge colours such that edges that share a vertex have different colours.

**Swift:** `func chromaticIndex(_ g: Graph) throws -> Int`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a whole number (`Int`, `UInt64` or `UInt32`), path length in edges, or vertex bitset as stated above.

### acyclicOrientationCount

Counts ways to give each edge a direction with no directed cycle.

**Swift:** `func acyclicOrientationCount(_ g: Graph) throws -> UInt128`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### labeledRootedTreeCount

Counts labeled trees with one chosen root on n vertices.

**Swift:** `func labeledRootedTreeCount(_ n: Int) throws -> UInt128`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### labeledForestCount

Counts labeled forests on n vertices. A forest is a graph with no cycle.

**Swift:** `func labeledForestCount(_ n: Int) throws -> UInt128`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### unlabeledRootedTreeCount

Counts tree shapes with one chosen root on n vertices, without vertex labels.

**Swift:** `func unlabeledRootedTreeCount(_ n: Int) throws -> UInt128`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### unlabeledConnectedGraphCount

Counts connected graph shapes on n vertices, without vertex labels.

**Swift:** `func unlabeledConnectedGraphCount(_ n: Int) throws -> UInt128`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### unlabeledForestCount

Counts forest shapes on n vertices, without vertex labels.

**Swift:** `func unlabeledForestCount(_ n: Int) throws -> UInt128`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### labeledEvenGraphCount

Counts labeled graphs on n vertices in which every vertex has even degree.

**Swift:** `func labeledEvenGraphCount(_ n: Int) throws -> UInt128`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### labeledBicolouredGraphCount

Counts labeled graphs on n vertices together with a proper colouring using two labelled colours.

**Swift:** `func labeledBicolouredGraphCount(_ n: Int) throws -> UInt128`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### dominationPolynomial

Gives a polynomial whose coefficient of x^k counts dominating vertex sets of size k. Every vertex outside such a set has a neighbour in it.

**Swift:** `func dominationPolynomial(_ g: Graph) throws -> Polynomial`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `Int128` coefficients, starting at power zero; dimensionless.

### dominationNumber

Gives the smallest number of vertices in a dominating set.

**Swift:** `func dominationNumber(_ g: Graph) throws -> Int`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a whole number (`Int`, `UInt64` or `UInt32`), path length in edges, or vertex bitset as stated above.

### independentDominationNumber

Gives the smallest size of a dominating set that also has no joined pair of vertices.

**Swift:** `func independentDominationNumber(_ g: Graph) throws -> Int`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a whole number (`Int`, `UInt64` or `UInt32`), path length in edges, or vertex bitset as stated above.

### vertexCoverNumber

Gives the smallest number of vertices that touch every edge.

**Swift:** `func vertexCoverNumber(_ g: Graph) throws -> Int`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a whole number (`Int`, `UInt64` or `UInt32`), path length in edges, or vertex bitset as stated above.

### matchingNumber

Gives the largest number of edges with no shared endpoint.

**Swift:** `func matchingNumber(_ g: Graph) throws -> Int`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a whole number (`Int`, `UInt64` or `UInt32`), path length in edges, or vertex bitset as stated above.

### hosoyaIndex

Counts all matchings, including the empty matching.

**Swift:** `func hosoyaIndex(_ g: Graph) throws -> UInt128`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### edgeCoverNumber

Gives the smallest number of edges that touch every vertex. An isolated vertex prevents an edge cover.

**Swift:** `func edgeCoverNumber(_ g: Graph) throws -> Int`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a whole number (`Int`, `UInt64` or `UInt32`), path length in edges, or vertex bitset as stated above.

### center

Gives a vertex bitset. Bit v is set when vertex v has the smallest eccentricity in the graph.

**Swift:** `func center(_ g: Graph) throws -> UInt32`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a whole number (`Int`, `UInt64` or `UInt32`), path length in edges, or vertex bitset as stated above.

### periphery

Gives a vertex bitset. Bit v is set when vertex v has the greatest eccentricity in the graph.

**Swift:** `func periphery(_ g: Graph) throws -> UInt32`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a whole number (`Int`, `UInt64` or `UInt32`), path length in edges, or vertex bitset as stated above.

### isBipartite

Tells whether the vertices can be split into two parts with each edge joining different parts.

**Swift:** `func isBipartite(_ g: Graph) throws -> Bool`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `boolean` answer.

### oddGirth

Gives the length of the shortest odd cycle. It fails when no odd cycle exists.

**Swift:** `func oddGirth(_ g: Graph) throws -> Int`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a whole number (`Int`, `UInt64` or `UInt32`), path length in edges, or vertex bitset as stated above.

### hyperWienerIndex

Gives half the sum of d + d^2 over unordered pairs of vertices, where d is their distance.

**Swift:** `func hyperWienerIndex(_ g: Graph) throws -> UInt64`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a whole number (`Int`, `UInt64` or `UInt32`), path length in edges, or vertex bitset as stated above.

### degreeDistance

Sums distance times the sum of endpoint degrees over unordered pairs of vertices.

**Swift:** `func degreeDistance(_ g: Graph) throws -> UInt64`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a whole number (`Int`, `UInt64` or `UInt32`), path length in edges, or vertex bitset as stated above.

### gutmanIndex

Sums distance times the product of endpoint degrees over unordered pairs of vertices.

**Swift:** `func gutmanIndex(_ g: Graph) throws -> UInt64`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a whole number (`Int`, `UInt64` or `UInt32`), path length in edges, or vertex bitset as stated above.

### flowPolynomial

Gives the flow polynomial of g. Its value at a positive integer q counts nowhere-zero flows over a group of order q.

**Swift:** `func flowPolynomial(_ g: Graph) throws -> Polynomial`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `Int128` coefficients, starting at power zero; dimensionless.

### reliabilityPolynomial

Gives the polynomial for the probability that independently retained edges keep every vertex connected.

**Swift:** `func reliabilityPolynomial(_ g: Graph) throws -> Polynomial`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `Int128` coefficients, starting at power zero; dimensionless.

### eccentricity

Gives the greatest distance from vertex v to any vertex. The graph must be connected.

**Swift:** `func eccentricity(_ g: Graph, _ v: Int) throws -> Int`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit. `v`: a vertex index from 0 through g.n() - 1.

**Result:** a whole number (`Int`, `UInt64` or `UInt32`), path length in edges, or vertex bitset as stated above.

### maximumMatching

Gives endpoint pairs of a largest matching. No vertex occurs in more than one pair.

**Swift:** `func maximumMatching(_ g: Graph) throws -> [Int]`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit. no other input; vertex indices start at zero.

**Result:** an `[Int]` of consecutive vertex endpoints; its length is twice the matching size.

### properColouringCount

Counts proper vertex colourings using k labelled colours. Adjacent vertices must have different colours.

**Swift:** `func properColouringCount(_ g: Graph, _ k: UInt32) throws -> UInt128`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit. `k`: number of colours or length in edges, as stated above.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### walkCount

Counts all walks of length k, counting all start and end vertices. The length is at most 128.

**Swift:** `func walkCount(_ g: Graph, _ k: UInt32) throws -> UInt128`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit. `k`: number of colours or length in edges, as stated above.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### closedWalkCount

Counts walks of length k whose start and end are the same vertex. The length is at most 128.

**Swift:** `func closedWalkCount(_ g: Graph, _ k: UInt32) throws -> UInt128`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit. `k`: number of colours or length in edges, as stated above.

**Result:** a `UInt128`; use `.value()` for the exact integer count.
<!-- swift-functions: end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
