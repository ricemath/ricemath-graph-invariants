# Kotlin graph invariants

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-graph-invariants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-graph-invariants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-graph-invariants/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-graph-invariants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-graph-invariants/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-graph-invariants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-graph-invariants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-graph-invariants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-graph-invariants/blob/main/vb/README.md)

This library counts trees, colourings, matchings and graph families. It measures distances
and gives matrix eigenvalues. A graph has at most 32 vertices. Exact results use 128-bit
integers. The Kotlin package is `com.ricemath.graphinvariants.kotlin`. It is a thin layer over
the Java classes of this library: it has named and default arguments and KDoc, and it does no
calculation of its own. Use it on a desktop or server JVM with Java 22 or later. It does not
run on Android.

## Install

Build it from the source folder. Run these steps in a copy of the repository:

1. Build the C library: `cargo build --release -p ricemath-graph-invariants-capi`
2. Compile the Java classes:
   `javac --release 22 -d classes java/src/main/java/com/ricemath/graphinvariants/*.java`
3. Compile the Kotlin layer:
   `kotlinc -jvm-target 22 -cp classes -d classes kotlin/src/main/kotlin/com/ricemath/graphinvariants/kotlin/*.kt`
4. Start the JVM with `--enable-native-access=ALL-UNNAMED`, the folder `classes` and
   `kotlin-stdlib.jar` on the class path, and
   `-Dricemath.graph-invariants.lib=<full path of the C library>`.
   The C library is in `target/release/`.

## Quick start

Save this as `Example.kt`:

```kotlin
import com.ricemath.graphinvariants.kotlin.*

fun main() {
    val graph = graphPetersen()
    println("spanningTreeCount: ${spanningTreeCount(graph).value()}")
    println("chromaticNumber: ${chromaticNumber(graph)}")
    println("girth: ${girth(graph)}")
    println("order of K(2,3): ${graphCompleteBipartite(a = 2, b = 3).n()}")
    try {
        diameter(graphEmpty(0))
    } catch (error: InvariantsException) {
        println("diameter(empty): ${error.kind()} ${error.reason()}")
    }
}
```

```text
spanningTreeCount: 2000
chromaticNumber: 3
girth: 5
order of K(2,3): 5
diameter(empty): NO_VALUE the graph has no vertices
```

Compile and run on Linux:

```sh
kotlinc -jvm-target 22 -cp classes Example.kt -d example
java --enable-native-access=ALL-UNNAMED -cp classes:example:kotlin-stdlib.jar ExampleKt
```

## Errors and number types

A failed call throws `InvariantsException`. A calculation returns no status number.
`kind()` is `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
`field()` names the input and `reason()` explains the error. `set()` tells which numeric
details are present: `expected()` uses bit 1, `found()` bit 2, `index()` bit 4,
`expectedValue()` bit 8 and `foundValue()` bit 16. Read a numeric detail only when its
bit is set. The program continues after an error. An output array does not change when
the library rejects the call.

This library has no result with a standard deviation and no uncertain form, so there is
no note to read. `UInt128.value()` gives an exact non-negative `BigInteger`. A `Polynomial`
holds its coefficients from the constant term. A `Tutte` holds 625 coefficients; the
coefficient of x^i y^j is at index `i * 25 + j`. Counts, distances and indices are `Long`.
They have no physical unit: a distance is a number of edges.

## Functions

All functions are in the package `com.ricemath.graphinvariants.kotlin`. A parameter named
`g` takes a `Graph`. An output array named `out` has a default: a new array of the right
size. The `float` forms (`F32` names, or an overload with `FloatArray`) share the line of
the `double` form. This library has no `bulk` call and no `batch` call.

<!-- kotlin-functions: begin -->
| Function | Inputs (with units) | Result (with unit) |
| --- | --- | --- |
| `errorKind` | `code`: whole number (no unit) | error kind |
| `errorKindName` | `code`: whole number (no unit) | text |
| `version` | none | text |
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
| `graphFromEdges` | `n`: whole number (count or vertex index, no unit); `edges`: array of whole numbers (vertex indices) | graph (at most 32 vertices) |
| `adjacencySpectrum` (also `adjacencySpectrumF32`) | `g`: graph (0 to 32 vertices); `out`: array of decimal numbers (no unit) | number of values written (count) |
| `laplacianSpectrum` (also `laplacianSpectrumF32`) | `g`: graph (0 to 32 vertices); `out`: array of decimal numbers (no unit) | number of values written (count) |
| `signlessLaplacianSpectrum` (also `signlessLaplacianSpectrumF32`) | `g`: graph (0 to 32 vertices); `out`: array of decimal numbers (no unit) | number of values written (count) |
| `normalizedLaplacianSpectrum` (also `normalizedLaplacianSpectrumF32`) | `g`: graph (0 to 32 vertices); `out`: array of decimal numbers (no unit) | number of values written (count) |
| `characteristicPolynomial` | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `laplacianCharacteristicPolynomial` | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `chromaticPolynomial` | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `matchingPolynomial` | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `independencePolynomial` | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `cliquePolynomial` | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `tuttePolynomial` | `g`: graph (0 to 32 vertices) | 625 coefficients (no unit) |
| `chromaticNumber` | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `independenceNumber` | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `cliqueNumber` | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `componentCount` | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `diameter` | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `radius` | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `girth` | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `triangleCount` | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `wienerIndex` | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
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
| `chromaticIndex` (also `chromaticIndexF32`) | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `acyclicOrientationCount` (also `acyclicOrientationCountF32`) | `g`: graph (0 to 32 vertices) | exact count (unsigned 128-bit, no unit) |
| `labeledRootedTreeCount` (also `labeledRootedTreeCountF32`) | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `labeledForestCount` (also `labeledForestCountF32`) | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `unlabeledRootedTreeCount` (also `unlabeledRootedTreeCountF32`) | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `unlabeledConnectedGraphCount` (also `unlabeledConnectedGraphCountF32`) | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `unlabeledForestCount` (also `unlabeledForestCountF32`) | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `labeledEvenGraphCount` (also `labeledEvenGraphCountF32`) | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `labeledBicolouredGraphCount` (also `labeledBicolouredGraphCountF32`) | `n`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `dominationPolynomial` (also `dominationPolynomialF32`) | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `dominationNumber` (also `dominationNumberF32`) | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `independentDominationNumber` (also `independentDominationNumberF32`) | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `vertexCoverNumber` (also `vertexCoverNumberF32`) | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `matchingNumber` (also `matchingNumberF32`) | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `hosoyaIndex` (also `hosoyaIndexF32`) | `g`: graph (0 to 32 vertices) | exact count (unsigned 128-bit, no unit) |
| `edgeCoverNumber` (also `edgeCoverNumberF32`) | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `center` (also `centerF32`) | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `periphery` (also `peripheryF32`) | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `isBipartite` (also `isBipartiteF32`) | `g`: graph (0 to 32 vertices) | true or false |
| `oddGirth` (also `oddGirthF32`) | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `hyperWienerIndex` (also `hyperWienerIndexF32`) | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `degreeDistance` (also `degreeDistanceF32`) | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `gutmanIndex` (also `gutmanIndexF32`) | `g`: graph (0 to 32 vertices) | whole number (count, or number of edges for a distance) |
| `flowPolynomial` (also `flowPolynomialF32`) | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `reliabilityPolynomial` (also `reliabilityPolynomialF32`) | `g`: graph (0 to 32 vertices) | coefficients from the constant term (no unit) |
| `eccentricity` (also `eccentricityF32`) | `g`: graph (0 to 32 vertices); `v`: whole number (count or vertex index, no unit) | whole number (count, or number of edges for a distance) |
| `maximumMatching` (also `maximumMatchingF32`) | `g`: graph (0 to 32 vertices); `out`: array of whole numbers (vertex indices) | vertex pairs (vertex indices) |
| `properColouringCount` (also `properColouringCountF32`) | `g`: graph (0 to 32 vertices); `k`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `walkCount` | `g`: graph (0 to 32 vertices); `k`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |
| `closedWalkCount` | `g`: graph (0 to 32 vertices); `k`: whole number (count or vertex index, no unit) | exact count (unsigned 128-bit, no unit) |

### adjacencySpectrum

**In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

**Inputs:** `g`: a graph, 0 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written, which is the number of vertices. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Kotlin:** `fun adjacencySpectrum(g: Graph, out: DoubleArray = DoubleArray(g.n())): Int`.

### laplacianSpectrum

**In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

**Inputs:** `g`: a graph, 0 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Kotlin:** `fun laplacianSpectrum(g: Graph, out: DoubleArray = DoubleArray(g.n())): Int`.

### signlessLaplacianSpectrum

**In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

**Inputs:** `g`: a graph, 0 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Kotlin:** `fun signlessLaplacianSpectrum(g: Graph, out: DoubleArray = DoubleArray(g.n())): Int`.

### normalizedLaplacianSpectrum

**In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

**Inputs:** `g`: a graph, 0 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Kotlin:** `fun normalizedLaplacianSpectrum(g: Graph, out: DoubleArray = DoubleArray(g.n())): Int`.

### spanningTreeCount

**In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** the count is above the largest 128-bit whole number (for example, the complete graph on 32 vertices).

**Kotlin:** `fun spanningTreeCount(g: Graph): UInt128`.

### characteristicPolynomial

**In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**Kotlin:** `fun characteristicPolynomial(g: Graph): Polynomial`.

### laplacianCharacteristicPolynomial

**In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**Kotlin:** `fun laplacianCharacteristicPolynomial(g: Graph): Polynomial`.

### chromaticPolynomial

**In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial in the number of colours, with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Kotlin:** `fun chromaticPolynomial(g: Graph): Polynomial`.

### chromaticNumber

**In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of colours.

**It fails when:** it never fails for a valid graph.

**Kotlin:** `fun chromaticNumber(g: Graph): Long`.

### tuttePolynomial

**In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

**Inputs:** `g`: a graph with 0 to 24 edges and at most 32 vertices.

**Result:** A polynomial in two variables, with whole-number coefficients.

**It fails when:** the graph has more than 24 edges.

**Kotlin:** `fun tuttePolynomial(g: Graph): Tutte`.

### matchingPolynomial

**In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Kotlin:** `fun matchingPolynomial(g: Graph): Polynomial`.

### perfectMatchingCount

**In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**Kotlin:** `fun perfectMatchingCount(g: Graph): UInt128`.

### independencePolynomial

**In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Kotlin:** `fun independencePolynomial(g: Graph): Polynomial`.

### cliquePolynomial

**In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Kotlin:** `fun cliquePolynomial(g: Graph): Polynomial`.

### independenceNumber

**In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**Kotlin:** `fun independenceNumber(g: Graph): Long`.

### cliqueNumber

**In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**Kotlin:** `fun cliqueNumber(g: Graph): Long`.

### labeledGraphCount

**In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Kotlin:** `fun labeledGraphCount(n: Long): UInt128`.

### connectedLabeledGraphCount

**In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Kotlin:** `fun connectedLabeledGraphCount(n: Long): UInt128`.

### labeledTreeCount

**In plain words:** Tells you how many trees you can build on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 28.

**Result:** A whole number.

**It fails when:** `n` is above 28.

**Kotlin:** `fun labeledTreeCount(n: Long): UInt128`.

### unlabeledGraphCount

**In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Kotlin:** `fun unlabeledGraphCount(n: Long): UInt128`.

### unlabeledTreeCount

**In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 84.

**Result:** A whole number.

**It fails when:** `n` is above 84.

**Kotlin:** `fun unlabeledTreeCount(n: Long): UInt128`.

### componentCount

**In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** it never fails for a valid graph.

**Kotlin:** `fun componentCount(g: Graph): Long`.

### diameter

**In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Kotlin:** `fun diameter(g: Graph): Long`.

### radius

**In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Kotlin:** `fun radius(g: Graph): Long`.

### wienerIndex

**In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Kotlin:** `fun wienerIndex(g: Graph): Long`.

### girth

**In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no cycle.

**Kotlin:** `fun girth(g: Graph): Long`.

### triangleCount

**In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**Kotlin:** `fun triangleCount(g: Graph): Long`.

### signlessLaplacianCharacteristicPolynomial

Gives the characteristic polynomial of the degrees-plus-adjacency matrix.

**Kotlin:** `fun signlessLaplacianCharacteristicPolynomial(g: Graph): Polynomial`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `BigInteger` coefficients, starting at power zero; dimensionless.

### distanceCharacteristicPolynomial

Gives the characteristic polynomial of the distance matrix. The graph must be connected.

**Kotlin:** `fun distanceCharacteristicPolynomial(g: Graph): Polynomial`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `BigInteger` coefficients, starting at power zero; dimensionless.

### seidelCharacteristicPolynomial

Gives the characteristic polynomial of the Seidel matrix, with -1 at edges and 1 at other off-diagonal positions.

**Kotlin:** `fun seidelCharacteristicPolynomial(g: Graph): Polynomial`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `BigInteger` coefficients, starting at power zero; dimensionless.

### lineGraph

Makes a graph with one vertex per edge of g. Two new vertices are joined when their edges share an endpoint. The result must fit 32 vertices.

**Kotlin:** `fun lineGraph(g: Graph): Graph`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a new immutable `Graph`; vertex indices start at zero.

### chromaticIndex

Gives the fewest edge colours such that edges that share a vertex have different colours.

**Kotlin:** `fun chromaticIndex(g: Graph): Long`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### acyclicOrientationCount

Counts ways to give each edge a direction with no directed cycle.

**Kotlin:** `fun acyclicOrientationCount(g: Graph): UInt128`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### labeledRootedTreeCount

Counts labeled trees with one chosen root on n vertices.

**Kotlin:** `fun labeledRootedTreeCount(n: Long): UInt128`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### labeledForestCount

Counts labeled forests on n vertices. A forest is a graph with no cycle.

**Kotlin:** `fun labeledForestCount(n: Long): UInt128`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### unlabeledRootedTreeCount

Counts tree shapes with one chosen root on n vertices, without vertex labels.

**Kotlin:** `fun unlabeledRootedTreeCount(n: Long): UInt128`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### unlabeledConnectedGraphCount

Counts connected graph shapes on n vertices, without vertex labels.

**Kotlin:** `fun unlabeledConnectedGraphCount(n: Long): UInt128`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### unlabeledForestCount

Counts forest shapes on n vertices, without vertex labels.

**Kotlin:** `fun unlabeledForestCount(n: Long): UInt128`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### labeledEvenGraphCount

Counts labeled graphs on n vertices in which every vertex has even degree.

**Kotlin:** `fun labeledEvenGraphCount(n: Long): UInt128`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### labeledBicolouredGraphCount

Counts labeled graphs on n vertices together with a proper colouring using two labelled colours.

**Kotlin:** `fun labeledBicolouredGraphCount(n: Long): UInt128`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### dominationPolynomial

Gives a polynomial whose coefficient of x^k counts dominating vertex sets of size k. Every vertex outside such a set has a neighbour in it.

**Kotlin:** `fun dominationPolynomial(g: Graph): Polynomial`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `BigInteger` coefficients, starting at power zero; dimensionless.

### dominationNumber

Gives the smallest number of vertices in a dominating set.

**Kotlin:** `fun dominationNumber(g: Graph): Long`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### independentDominationNumber

Gives the smallest size of a dominating set that also has no joined pair of vertices.

**Kotlin:** `fun independentDominationNumber(g: Graph): Long`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### vertexCoverNumber

Gives the smallest number of vertices that touch every edge.

**Kotlin:** `fun vertexCoverNumber(g: Graph): Long`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### matchingNumber

Gives the largest number of edges with no shared endpoint.

**Kotlin:** `fun matchingNumber(g: Graph): Long`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### hosoyaIndex

Counts all matchings, including the empty matching.

**Kotlin:** `fun hosoyaIndex(g: Graph): UInt128`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### edgeCoverNumber

Gives the smallest number of edges that touch every vertex. An isolated vertex prevents an edge cover.

**Kotlin:** `fun edgeCoverNumber(g: Graph): Long`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### center

Gives a vertex bitset. Bit v is set when vertex v has the smallest eccentricity in the graph.

**Kotlin:** `fun center(g: Graph): Long`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### periphery

Gives a vertex bitset. Bit v is set when vertex v has the greatest eccentricity in the graph.

**Kotlin:** `fun periphery(g: Graph): Long`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### isBipartite

Tells whether the vertices can be split into two parts with each edge joining different parts.

**Kotlin:** `fun isBipartite(g: Graph): Boolean`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `boolean` answer.

### oddGirth

Gives the length of the shortest odd cycle. It fails when no odd cycle exists.

**Kotlin:** `fun oddGirth(g: Graph): Long`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### hyperWienerIndex

Gives half the sum of d + d^2 over unordered pairs of vertices, where d is their distance.

**Kotlin:** `fun hyperWienerIndex(g: Graph): Long`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### degreeDistance

Sums distance times the sum of endpoint degrees over unordered pairs of vertices.

**Kotlin:** `fun degreeDistance(g: Graph): Long`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### gutmanIndex

Sums distance times the product of endpoint degrees over unordered pairs of vertices.

**Kotlin:** `fun gutmanIndex(g: Graph): Long`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### flowPolynomial

Gives the flow polynomial of g. Its value at a positive integer q counts nowhere-zero flows over a group of order q.

**Kotlin:** `fun flowPolynomial(g: Graph): Polynomial`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `BigInteger` coefficients, starting at power zero; dimensionless.

### reliabilityPolynomial

Gives the polynomial for the probability that independently retained edges keep every vertex connected.

**Kotlin:** `fun reliabilityPolynomial(g: Graph): Polynomial`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `BigInteger` coefficients, starting at power zero; dimensionless.

### eccentricity

Gives the greatest distance from vertex v to any vertex. The graph must be connected.

**Kotlin:** `fun eccentricity(g: Graph, v: Long): Long`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit. `v`: a vertex index from 0 through g.n() - 1.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### maximumMatching

Gives endpoint pairs of a largest matching. No vertex occurs in more than one pair.

**Kotlin:** `fun maximumMatching(g: Graph, out: LongArray = LongArray(2 * g.n())): LongArray`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit. `out`: a caller-owned array of endpoint pairs; vertex indices start at zero.

**Result:** a `long[]` of consecutive vertex endpoints; its length is twice the matching size.

### properColouringCount

Counts proper vertex colourings using k labelled colours. Adjacent vertices must have different colours.

**Kotlin:** `fun properColouringCount(g: Graph, k: Long): UInt128`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit. `k`: number of colours or length in edges, as stated above.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### walkCount

Counts all walks of length k, counting all start and end vertices. The length is at most 128.

**Kotlin:** `fun walkCount(g: Graph, k: Long): UInt128`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit. `k`: number of colours or length in edges, as stated above.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### closedWalkCount

Counts walks of length k whose start and end are the same vertex. The length is at most 128.

**Kotlin:** `fun closedWalkCount(g: Graph, k: Long): UInt128`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit. `k`: number of colours or length in edges, as stated above.

**Result:** a `UInt128`; use `.value()` for the exact integer count.
<!-- kotlin-functions: end -->

## Release notes

### 0.1.0

- Kotlin layer over the Java binding, with named and default arguments and KDoc.
- No Kotlin calculation and no own native call.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
