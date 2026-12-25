# Java graph invariants

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-graph-invariants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-graph-invariants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-graph-invariants/blob/main/cobol/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-graph-invariants/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-graph-invariants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

This library counts trees, colourings, matchings and graph families. It measures distances
and gives matrix eigenvalues. A graph has at most 32 vertices. Exact results use 128-bit
integers. The package is `com.ricemath.graphinvariants`. It needs Java 22 or later.
It uses the Foreign Function and Memory API with no JNI or third-party package.

## Install

Until then, build it from the source. Run these steps in a copy of the repository:

1. Build the C library: `cargo build --release -p ricemath-graph-invariants-capi`
2. Compile the classes:
   `javac --release 22 -d classes java/src/main/java/com/ricemath/graphinvariants/*.java`
3. Make the jar: `jar --create --file ricemath-graph-invariants.jar -C classes .`
4. Put the jar on your class path. Start Java with
   `-Dricemath.graph-invariants.lib=<full path of the C library>`
   (or set the environment variable `RICEMATH_GRAPH_INVARIANTS_LIB`).
   The C library is in `target/release/`.

When the package is on Maven Central, this command installs it:

Add the dependency with Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-graph-invariants</artifactId>
  <version>0.1.2</version>
</dependency>
```

Or with Gradle (also when the package is on Maven Central):

```groovy
implementation 'com.ricemath:ricemath-graph-invariants:0.1.2'
```

The jar includes the native library for Linux x86_64 and aarch64, macOS x86_64
and aarch64, and Windows x86_64. Use Java 22 or later and a 64-bit JVM.
No separate C library installation is required on these platforms. Windows aarch64
is not bundled. Sources and Javadoc are supplied as separate classifier jars.

The loader tries these locations in order:

1. The file in the system property `ricemath.graph-invariants.lib`.
2. The file in the environment variable `RICEMATH_GRAPH_INVARIANTS_LIB`.
3. A jar resource at `/native/<os>-<arch>/<filename>`, then `/<filename>`.
4. The system library path, set with `java.library.path`.

`<os>` is `linux`, `macos` or `windows`; `<arch>` is `x86_64` or `aarch64`.
JVM aliases `amd64` and `arm64` are normalized. Missing libraries report the platform
and the override property. A bundled library is extracted to a private temporary
directory. At JVM shutdown it is unloaded and the extracted files are removed.

For an offline source build, build the C library and run the packaging checks:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-graph-invariants-capi
bash java/check.sh
```

This creates `target/java/ricemath-graph-invariants.jar` with the current platform's library.

Each calculation uses its own confined arena and releases all call buffers before it returns.
Graph and result records contain immutable Java values and can be shared between threads.
Use a separate output array for each call in progress.

## Quick start

Save this as `Example.java`:

```java
import com.ricemath.graphinvariants.GraphInvariants;

public class Example {
    public static void main(String[] args) {
        var graph = GraphInvariants.graphPetersen();
        System.out.println("spanningTreeCount: " + GraphInvariants.spanningTreeCount(graph).value());
        System.out.println("chromaticNumber: " + GraphInvariants.chromaticNumber(graph));
        System.out.println("girth: " + GraphInvariants.girth(graph));
        try {
            GraphInvariants.diameter(GraphInvariants.graphEmpty(0));
        } catch (GraphInvariants.GraphInvariantsException error) {
            System.out.println("diameter(empty): " + error.kind() + " " + error.reason());
        }
    }
}
```

```text
spanningTreeCount: 2000
chromaticNumber: 3
girth: 5
diameter(empty): NO_VALUE the graph has no vertices
```

Compile and run on Linux:

```sh
javac --release 22 -cp target/java/ricemath-graph-invariants.jar Example.java
java --enable-native-access=ALL-UNNAMED -cp target/java/ricemath-graph-invariants.jar:. Example
```

On Windows, separate class path entries with `;` instead of `:`.

## Errors and number types

A failed C call throws `GraphInvariants.GraphInvariantsException`. No status number is
returned by a calculation. `kind()` is an `ErrorKind` enum: `INVALID_INPUT`, `NO_VALUE`,
`NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. `field()` names the core input and `reason()`
explains the error. `code()` preserves the C diagnostic and its argument position.
`set()` tells which numeric details are present: `expected()` uses bit 1,
`found()` bit 2, `index()` bit 4, `expectedValue()` bit 8 and `foundValue()` bit 16.
Read a numeric field only when its bit is set. Counts are raw unsigned long bits;
use `Long.toUnsignedString` to display them. Java rejects null references and malformed
endpoint arrays before entering C. Out-of-range uint32 inputs cause `IllegalArgumentException`.
The process continues after errors. Output arrays are unchanged when C rejects a call.

`UInt128(lo, hi).value()` gives a nonnegative `BigInteger`. `Int128(lo, hi).value()`
gives a signed `BigInteger`. `Polynomial` holds its degree and signed coefficients,
starting at the constant term. `Tutte` holds both degrees and all 625 unsigned
coefficients. The coefficient of x^i y^j is `coefficients().get(i * 25 + j)`.
`Graph` holds `n` and an immutable list of 32 adjacency bitsets.
`center` and `periphery` return bitsets in a nonnegative `long`.
Other small counts, distances and indices return `long`. Units are counts or numbers
of edges along paths. Spectra and polynomial coefficients have no physical units.

## Functions

All methods below are static on `GraphInvariants`. Parameters named `g` take a `Graph`.
Parameters for sizes and vertex indices take `long`. A vertex index starts at zero.
Colour counts and walk lengths must fit unsigned 32-bit integers.
Every C export is available. The exact `_f32` aliases have `F32` Java names and return
exact results. Spectrum methods overload `double[]` and `float[]`; the named `F32`
methods also accept `float[]`. They return the number written and keep any unused tail.
`maximumMatching` and `maximumMatchingF32` take a `long[]` of endpoint pairs and return
the written pairs. Its length must be even; twice the graph order is always enough.
Every pair is an edge, no endpoint occurs twice, and the number of pairs is maximum.
There are no callback or solve exports in this C header, so no callback interface is needed.
No header function needs an exception from the binding coverage rule.

### adjacencySpectrum

**In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

**Inputs:** `g`: a graph, 0 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written, which is the number of vertices. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Java:** `int adjacencySpectrum(Graph g, double[] out)`.

### laplacianSpectrum

**In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

**Inputs:** `g`: a graph, 0 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Java:** `int laplacianSpectrum(Graph g, double[] out)`.

### signlessLaplacianSpectrum

**In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

**Inputs:** `g`: a graph, 0 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Java:** `int signlessLaplacianSpectrum(Graph g, double[] out)`.

### normalizedLaplacianSpectrum

**In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

**Inputs:** `g`: a graph, 0 to 32 vertices. `out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number of vertices.

**Result:** The number of values written. The values are in `out`, from low to high.

**It fails when:** `out` is too short, or the method does not settle after 64 sweeps.

**Java:** `int normalizedLaplacianSpectrum(Graph g, double[] out)`.

### spanningTreeCount

**In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** the count is above the largest 128-bit whole number (for example, the complete graph on 32 vertices).

**Java:** `UInt128 spanningTreeCount(Graph g)`.

### characteristicPolynomial

**In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**Java:** `Polynomial characteristicPolynomial(Graph g)`.

### laplacianCharacteristicPolynomial

**In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** a middle number is too big for a 128-bit whole number.

**Java:** `Polynomial laplacianCharacteristicPolynomial(Graph g)`.

### chromaticPolynomial

**In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial in the number of colours, with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Java:** `Polynomial chromaticPolynomial(Graph g)`.

### chromaticNumber

**In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of colours.

**It fails when:** it never fails for a valid graph.

**Java:** `long chromaticNumber(Graph g)`.

### tuttePolynomial

**In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

**Inputs:** `g`: a graph with 0 to 24 edges and at most 32 vertices.

**Result:** A polynomial in two variables, with whole-number coefficients.

**It fails when:** the graph has more than 24 edges.

**Java:** `Tutte tuttePolynomial(Graph g)`.

### matchingPolynomial

**In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Java:** `Polynomial matchingPolynomial(Graph g)`.

### perfectMatchingCount

**In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**Java:** `UInt128 perfectMatchingCount(Graph g)`.

### independencePolynomial

**In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Java:** `Polynomial independencePolynomial(Graph g)`.

### cliquePolynomial

**In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A polynomial with whole-number coefficients.

**It fails when:** it never fails for a valid graph.

**Java:** `Polynomial cliquePolynomial(Graph g)`.

### independenceNumber

**In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**Java:** `long independenceNumber(Graph g)`.

### cliqueNumber

**In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of vertices.

**It fails when:** it never fails for a valid graph.

**Java:** `long cliqueNumber(Graph g)`.

### labeledGraphCount

**In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Java:** `UInt128 labeledGraphCount(long n)`.

### connectedLabeledGraphCount

**In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Java:** `UInt128 connectedLabeledGraphCount(long n)`.

### labeledTreeCount

**In plain words:** Tells you how many trees you can build on `n` named vertices.

**Inputs:** `n`: a count of vertices, from 0 to 28.

**Result:** A whole number.

**It fails when:** `n` is above 28.

**Java:** `UInt128 labeledTreeCount(long n)`.

### unlabeledGraphCount

**In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 16.

**Result:** A whole number.

**It fails when:** `n` is above 16.

**Java:** `UInt128 unlabeledGraphCount(long n)`.

### unlabeledTreeCount

**In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

**Inputs:** `n`: a count of vertices, from 0 to 84.

**Result:** A whole number.

**It fails when:** `n` is above 84.

**Java:** `UInt128 unlabeledTreeCount(long n)`.

### componentCount

**In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number. A graph with no vertices gives 0.

**It fails when:** it never fails for a valid graph.

**Java:** `long componentCount(Graph g)`.

### diameter

**In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Java:** `long diameter(Graph g)`.

### radius

**In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Java:** `long radius(Graph g)`.

### wienerIndex

**In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

**Inputs:** `g`: a connected graph, 1 to 32 vertices.

**Result:** A whole number.

**It fails when:** the graph has no vertices, or the graph is not connected.

**Java:** `long wienerIndex(Graph g)`.

### girth

**In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number of edges.

**It fails when:** the graph has no cycle.

**Java:** `long girth(Graph g)`.

### triangleCount

**In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

**Inputs:** `g`: a graph, 0 to 32 vertices.

**Result:** A whole number.

**It fails when:** it never fails for a valid graph.

**Java:** `long triangleCount(Graph g)`.

### signlessLaplacianCharacteristicPolynomial

Gives the characteristic polynomial of the degrees-plus-adjacency matrix.

**Java:** `Polynomial signlessLaplacianCharacteristicPolynomial(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `BigInteger` coefficients, starting at power zero; dimensionless.

### distanceCharacteristicPolynomial

Gives the characteristic polynomial of the distance matrix. The graph must be connected.

**Java:** `Polynomial distanceCharacteristicPolynomial(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `BigInteger` coefficients, starting at power zero; dimensionless.

### seidelCharacteristicPolynomial

Gives the characteristic polynomial of the Seidel matrix, with -1 at edges and 1 at other off-diagonal positions.

**Java:** `Polynomial seidelCharacteristicPolynomial(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `BigInteger` coefficients, starting at power zero; dimensionless.

### lineGraph

Makes a graph with one vertex per edge of g. Two new vertices are joined when their edges share an endpoint. The result must fit 32 vertices.

**Java:** `Graph lineGraph(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a new immutable `Graph`; vertex indices start at zero.

### chromaticIndex

Gives the fewest edge colours such that edges that share a vertex have different colours.

**Java:** `long chromaticIndex(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### acyclicOrientationCount

Counts ways to give each edge a direction with no directed cycle.

**Java:** `UInt128 acyclicOrientationCount(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### labeledRootedTreeCount

Counts labeled trees with one chosen root on n vertices.

**Java:** `UInt128 labeledRootedTreeCount(long n)`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### labeledForestCount

Counts labeled forests on n vertices. A forest is a graph with no cycle.

**Java:** `UInt128 labeledForestCount(long n)`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### unlabeledRootedTreeCount

Counts tree shapes with one chosen root on n vertices, without vertex labels.

**Java:** `UInt128 unlabeledRootedTreeCount(long n)`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### unlabeledConnectedGraphCount

Counts connected graph shapes on n vertices, without vertex labels.

**Java:** `UInt128 unlabeledConnectedGraphCount(long n)`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### unlabeledForestCount

Counts forest shapes on n vertices, without vertex labels.

**Java:** `UInt128 unlabeledForestCount(long n)`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### labeledEvenGraphCount

Counts labeled graphs on n vertices in which every vertex has even degree.

**Java:** `UInt128 labeledEvenGraphCount(long n)`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### labeledBicolouredGraphCount

Counts labeled graphs on n vertices together with a proper colouring using two labelled colours.

**Java:** `UInt128 labeledBicolouredGraphCount(long n)`.

**Inputs:** `n`: number of vertices; an integer count, within the C family limit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### dominationPolynomial

Gives a polynomial whose coefficient of x^k counts dominating vertex sets of size k. Every vertex outside such a set has a neighbour in it.

**Java:** `Polynomial dominationPolynomial(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `BigInteger` coefficients, starting at power zero; dimensionless.

### dominationNumber

Gives the smallest number of vertices in a dominating set.

**Java:** `long dominationNumber(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### independentDominationNumber

Gives the smallest size of a dominating set that also has no joined pair of vertices.

**Java:** `long independentDominationNumber(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### vertexCoverNumber

Gives the smallest number of vertices that touch every edge.

**Java:** `long vertexCoverNumber(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### matchingNumber

Gives the largest number of edges with no shared endpoint.

**Java:** `long matchingNumber(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### hosoyaIndex

Counts all matchings, including the empty matching.

**Java:** `UInt128 hosoyaIndex(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### edgeCoverNumber

Gives the smallest number of edges that touch every vertex. An isolated vertex prevents an edge cover.

**Java:** `long edgeCoverNumber(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### center

Gives a vertex bitset. Bit v is set when vertex v has the smallest eccentricity in the graph.

**Java:** `long center(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### periphery

Gives a vertex bitset. Bit v is set when vertex v has the greatest eccentricity in the graph.

**Java:** `long periphery(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### isBipartite

Tells whether the vertices can be split into two parts with each edge joining different parts.

**Java:** `boolean isBipartite(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `boolean` answer.

### oddGirth

Gives the length of the shortest odd cycle. It fails when no odd cycle exists.

**Java:** `long oddGirth(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### hyperWienerIndex

Gives half the sum of d + d^2 over unordered pairs of vertices, where d is their distance.

**Java:** `long hyperWienerIndex(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### degreeDistance

Sums distance times the sum of endpoint degrees over unordered pairs of vertices.

**Java:** `long degreeDistance(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### gutmanIndex

Sums distance times the product of endpoint degrees over unordered pairs of vertices.

**Java:** `long gutmanIndex(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### flowPolynomial

Gives the flow polynomial of g. Its value at a positive integer q counts nowhere-zero flows over a group of order q.

**Java:** `Polynomial flowPolynomial(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `BigInteger` coefficients, starting at power zero; dimensionless.

### reliabilityPolynomial

Gives the polynomial for the probability that independently retained edges keep every vertex connected.

**Java:** `Polynomial reliabilityPolynomial(Graph g)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit.

**Result:** a `Polynomial` of signed `BigInteger` coefficients, starting at power zero; dimensionless.

### eccentricity

Gives the greatest distance from vertex v to any vertex. The graph must be connected.

**Java:** `long eccentricity(Graph g, long v)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit. `v`: a vertex index from 0 through g.n() - 1.

**Result:** a `long` integer count, path length in edges, or vertex bitset as stated above.

### maximumMatching

Gives endpoint pairs of a largest matching. No vertex occurs in more than one pair.

**Java:** `long[] maximumMatching(Graph g, long[] out)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit. `out`: a caller-owned array of endpoint pairs; vertex indices start at zero.

**Result:** a `long[]` of consecutive vertex endpoints; its length is twice the matching size.

### properColouringCount

Counts proper vertex colourings using k labelled colours. Adjacent vertices must have different colours.

**Java:** `UInt128 properColouringCount(Graph g, long k)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit. `k`: number of colours or length in edges, as stated above.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### walkCount

Counts all walks of length k, counting all start and end vertices. The length is at most 128.

**Java:** `UInt128 walkCount(Graph g, long k)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit. `k`: number of colours or length in edges, as stated above.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

### closedWalkCount

Counts walks of length k whose start and end are the same vertex. The length is at most 128.

**Java:** `UInt128 closedWalkCount(Graph g, long k)`.

**Inputs:** `g`: a graph with at most 32 vertices; no physical unit. `k`: number of colours or length in edges, as stated above.

**Result:** a `UInt128`; use `.value()` for the exact integer count.

## C function map

All inputs use counts, vertex indices or dimensionless values. Results are detached Java values.

| C function | Java method and result |
| --- | --- |
| `rm_graphinv_error_kind` | `ErrorKind errorKind(int code)` |
| `rm_graphinv_error_kind_name` | `String errorKindName(int code)` |
| `rm_graphinv_version` | `String version()` |
| `rm_graphinv_graph_empty` | `Graph graphEmpty(long n)` |
| `rm_graphinv_graph_path` | `Graph graphPath(long n)` |
| `rm_graphinv_graph_cycle` | `Graph graphCycle(long n)` |
| `rm_graphinv_graph_complete` | `Graph graphComplete(long n)` |
| `rm_graphinv_graph_star` | `Graph graphStar(long n)` |
| `rm_graphinv_graph_wheel` | `Graph graphWheel(long n)` |
| `rm_graphinv_graph_hypercube` | `Graph graphHypercube(long d)` |
| `rm_graphinv_graph_complete_bipartite` | `Graph graphCompleteBipartite(long a, long b)` |
| `rm_graphinv_graph_grid` | `Graph graphGrid(long r, long c)` |
| `rm_graphinv_graph_petersen` | `Graph graphPetersen()` |
| `rm_graphinv_graph_from_edges` | `Graph graphFromEdges(long n, long[] edges)` |
| `rm_graphinv_adjacency_spectrum` | `int adjacencySpectrum(Graph g, double[] out)` |
| `rm_graphinv_adjacency_spectrum_f32` | `int adjacencySpectrumF32(Graph g, float[] out)` |
| `rm_graphinv_laplacian_spectrum` | `int laplacianSpectrum(Graph g, double[] out)` |
| `rm_graphinv_laplacian_spectrum_f32` | `int laplacianSpectrumF32(Graph g, float[] out)` |
| `rm_graphinv_signless_laplacian_spectrum` | `int signlessLaplacianSpectrum(Graph g, double[] out)` |
| `rm_graphinv_signless_laplacian_spectrum_f32` | `int signlessLaplacianSpectrumF32(Graph g, float[] out)` |
| `rm_graphinv_normalized_laplacian_spectrum` | `int normalizedLaplacianSpectrum(Graph g, double[] out)` |
| `rm_graphinv_normalized_laplacian_spectrum_f32` | `int normalizedLaplacianSpectrumF32(Graph g, float[] out)` |
| `rm_graphinv_characteristic_polynomial` | `Polynomial characteristicPolynomial(Graph g)` |
| `rm_graphinv_laplacian_characteristic_polynomial` | `Polynomial laplacianCharacteristicPolynomial(Graph g)` |
| `rm_graphinv_chromatic_polynomial` | `Polynomial chromaticPolynomial(Graph g)` |
| `rm_graphinv_matching_polynomial` | `Polynomial matchingPolynomial(Graph g)` |
| `rm_graphinv_independence_polynomial` | `Polynomial independencePolynomial(Graph g)` |
| `rm_graphinv_clique_polynomial` | `Polynomial cliquePolynomial(Graph g)` |
| `rm_graphinv_tutte_polynomial` | `Tutte tuttePolynomial(Graph g)` |
| `rm_graphinv_chromatic_number` | `long chromaticNumber(Graph g)` |
| `rm_graphinv_independence_number` | `long independenceNumber(Graph g)` |
| `rm_graphinv_clique_number` | `long cliqueNumber(Graph g)` |
| `rm_graphinv_component_count` | `long componentCount(Graph g)` |
| `rm_graphinv_diameter` | `long diameter(Graph g)` |
| `rm_graphinv_radius` | `long radius(Graph g)` |
| `rm_graphinv_girth` | `long girth(Graph g)` |
| `rm_graphinv_triangle_count` | `long triangleCount(Graph g)` |
| `rm_graphinv_wiener_index` | `long wienerIndex(Graph g)` |
| `rm_graphinv_perfect_matching_count` | `UInt128 perfectMatchingCount(Graph g)` |
| `rm_graphinv_spanning_tree_count` | `UInt128 spanningTreeCount(Graph g)` |
| `rm_graphinv_labeled_graph_count` | `UInt128 labeledGraphCount(long n)` |
| `rm_graphinv_connected_labeled_graph_count` | `UInt128 connectedLabeledGraphCount(long n)` |
| `rm_graphinv_labeled_tree_count` | `UInt128 labeledTreeCount(long n)` |
| `rm_graphinv_unlabeled_graph_count` | `UInt128 unlabeledGraphCount(long n)` |
| `rm_graphinv_unlabeled_tree_count` | `UInt128 unlabeledTreeCount(long n)` |
| `rm_graphinv_signless_laplacian_characteristic_polynomial` | `Polynomial signlessLaplacianCharacteristicPolynomial(Graph g)` |
| `rm_graphinv_distance_characteristic_polynomial` | `Polynomial distanceCharacteristicPolynomial(Graph g)` |
| `rm_graphinv_seidel_characteristic_polynomial` | `Polynomial seidelCharacteristicPolynomial(Graph g)` |
| `rm_graphinv_line_graph` | `Graph lineGraph(Graph g)` |
| `rm_graphinv_line_graph_f32` | `Graph lineGraphF32(Graph g)` |
| `rm_graphinv_chromatic_index` | `long chromaticIndex(Graph g)` |
| `rm_graphinv_chromatic_index_f32` | `long chromaticIndexF32(Graph g)` |
| `rm_graphinv_acyclic_orientation_count` | `UInt128 acyclicOrientationCount(Graph g)` |
| `rm_graphinv_acyclic_orientation_count_f32` | `UInt128 acyclicOrientationCountF32(Graph g)` |
| `rm_graphinv_labeled_rooted_tree_count` | `UInt128 labeledRootedTreeCount(long n)` |
| `rm_graphinv_labeled_rooted_tree_count_f32` | `UInt128 labeledRootedTreeCountF32(long n)` |
| `rm_graphinv_labeled_forest_count` | `UInt128 labeledForestCount(long n)` |
| `rm_graphinv_labeled_forest_count_f32` | `UInt128 labeledForestCountF32(long n)` |
| `rm_graphinv_unlabeled_rooted_tree_count` | `UInt128 unlabeledRootedTreeCount(long n)` |
| `rm_graphinv_unlabeled_rooted_tree_count_f32` | `UInt128 unlabeledRootedTreeCountF32(long n)` |
| `rm_graphinv_unlabeled_connected_graph_count` | `UInt128 unlabeledConnectedGraphCount(long n)` |
| `rm_graphinv_unlabeled_connected_graph_count_f32` | `UInt128 unlabeledConnectedGraphCountF32(long n)` |
| `rm_graphinv_unlabeled_forest_count` | `UInt128 unlabeledForestCount(long n)` |
| `rm_graphinv_unlabeled_forest_count_f32` | `UInt128 unlabeledForestCountF32(long n)` |
| `rm_graphinv_labeled_even_graph_count` | `UInt128 labeledEvenGraphCount(long n)` |
| `rm_graphinv_labeled_even_graph_count_f32` | `UInt128 labeledEvenGraphCountF32(long n)` |
| `rm_graphinv_labeled_bicoloured_graph_count` | `UInt128 labeledBicolouredGraphCount(long n)` |
| `rm_graphinv_labeled_bicoloured_graph_count_f32` | `UInt128 labeledBicolouredGraphCountF32(long n)` |
| `rm_graphinv_domination_polynomial` | `Polynomial dominationPolynomial(Graph g)` |
| `rm_graphinv_domination_polynomial_f32` | `Polynomial dominationPolynomialF32(Graph g)` |
| `rm_graphinv_domination_number` | `long dominationNumber(Graph g)` |
| `rm_graphinv_domination_number_f32` | `long dominationNumberF32(Graph g)` |
| `rm_graphinv_independent_domination_number` | `long independentDominationNumber(Graph g)` |
| `rm_graphinv_independent_domination_number_f32` | `long independentDominationNumberF32(Graph g)` |
| `rm_graphinv_vertex_cover_number` | `long vertexCoverNumber(Graph g)` |
| `rm_graphinv_vertex_cover_number_f32` | `long vertexCoverNumberF32(Graph g)` |
| `rm_graphinv_matching_number` | `long matchingNumber(Graph g)` |
| `rm_graphinv_matching_number_f32` | `long matchingNumberF32(Graph g)` |
| `rm_graphinv_hosoya_index` | `UInt128 hosoyaIndex(Graph g)` |
| `rm_graphinv_hosoya_index_f32` | `UInt128 hosoyaIndexF32(Graph g)` |
| `rm_graphinv_edge_cover_number` | `long edgeCoverNumber(Graph g)` |
| `rm_graphinv_edge_cover_number_f32` | `long edgeCoverNumberF32(Graph g)` |
| `rm_graphinv_center` | `long center(Graph g)` |
| `rm_graphinv_center_f32` | `long centerF32(Graph g)` |
| `rm_graphinv_periphery` | `long periphery(Graph g)` |
| `rm_graphinv_periphery_f32` | `long peripheryF32(Graph g)` |
| `rm_graphinv_is_bipartite` | `boolean isBipartite(Graph g)` |
| `rm_graphinv_is_bipartite_f32` | `boolean isBipartiteF32(Graph g)` |
| `rm_graphinv_odd_girth` | `long oddGirth(Graph g)` |
| `rm_graphinv_odd_girth_f32` | `long oddGirthF32(Graph g)` |
| `rm_graphinv_hyper_wiener_index` | `long hyperWienerIndex(Graph g)` |
| `rm_graphinv_hyper_wiener_index_f32` | `long hyperWienerIndexF32(Graph g)` |
| `rm_graphinv_degree_distance` | `long degreeDistance(Graph g)` |
| `rm_graphinv_degree_distance_f32` | `long degreeDistanceF32(Graph g)` |
| `rm_graphinv_gutman_index` | `long gutmanIndex(Graph g)` |
| `rm_graphinv_gutman_index_f32` | `long gutmanIndexF32(Graph g)` |
| `rm_graphinv_flow_polynomial` | `Polynomial flowPolynomial(Graph g)` |
| `rm_graphinv_flow_polynomial_f32` | `Polynomial flowPolynomialF32(Graph g)` |
| `rm_graphinv_reliability_polynomial` | `Polynomial reliabilityPolynomial(Graph g)` |
| `rm_graphinv_reliability_polynomial_f32` | `Polynomial reliabilityPolynomialF32(Graph g)` |
| `rm_graphinv_eccentricity` | `long eccentricity(Graph g, long v)` |
| `rm_graphinv_maximum_matching` | `long[] maximumMatching(Graph g, long[] out)` |
| `rm_graphinv_eccentricity_f32` | `long eccentricityF32(Graph g, long v)` |
| `rm_graphinv_maximum_matching_f32` | `long[] maximumMatchingF32(Graph g, long[] out)` |
| `rm_graphinv_proper_colouring_count` | `UInt128 properColouringCount(Graph g, long k)` |
| `rm_graphinv_proper_colouring_count_f32` | `UInt128 properColouringCountF32(Graph g, long k)` |
| `rm_graphinv_walk_count` | `UInt128 walkCount(Graph g, long k)` |
| `rm_graphinv_closed_walk_count` | `UInt128 closedWalkCount(Graph g, long k)` |

## Building graphs and additional calls

Builders use vertex counts: `graphEmpty(n)`, `graphPath(n)`, `graphCycle(n)`,
`graphComplete(n)`, `graphStar(n)` and `graphWheel(n)`. `graphHypercube(d)` takes
the dimension and makes 2^d vertices. `graphCompleteBipartite(a, b)` takes the two
part sizes. `graphGrid(r, c)` takes row and column counts. `graphPetersen()` takes
no input. All return a `Graph`. `graphFromEdges(n, edges)` takes consecutive endpoint
pairs in a `long[]`; loops, duplicates and vertices outside 0 to n-1 are rejected.
The graph order must be at most 32. A cycle needs at least 3 vertices; a wheel needs 4.

The C function map also lists the extra graph counts, polynomials and distance measures.
They use the same graph and result types as their base operations. `eccentricity(g, v)`
takes a vertex and returns its greatest distance to any vertex. `properColouringCount(g, k)`
takes a colour count and returns an exact `UInt128`. `walkCount(g, k)` and
`closedWalkCount(g, k)` count walks of length k (at most 128) and return `UInt128`.
`lineGraph(g)` returns a graph whose vertices are the original edges, limited to 32.
`isBipartite(g)` returns a boolean. Family counts take the number of vertices and return
`UInt128`. Integer overflow throws `NO_VALUE`. `version()` returns the core version;
`errorKind(code)` decodes a C diagnostic to an enum and `errorKindName(code)` gives its name.

## Release notes

### 0.1.0

- Java 22 FFM binding for the C graph invariants library.
- Exact integer records, float and double spectra, and detailed unchecked errors.
- No third-party Java dependency.

Source and help: [Java package](https://github.com/ricemath/ricemath-graph-invariants/tree/main/java).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
