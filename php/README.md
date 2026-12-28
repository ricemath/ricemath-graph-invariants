# PHP graph invariants

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-graph-invariants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-graph-invariants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-graph-invariants/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-graph-invariants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-graph-invariants/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-graph-invariants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-graph-invariants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-graph-invariants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-graph-invariants/blob/main/vb/README.md)

This library counts trees, colourings, matchings and graph families. It measures distances
and gives matrix eigenvalues. A graph has at most 32 vertices. Exact results use 128-bit
integers. The package is `ricemath/graph-invariants`, namespace `RiceMath\GraphInvariants`.
It needs PHP 8.2 or later with the `ffi` extension. It has no other package. It calls the
C library of this project with FFI.

## Install

Build it from the source. Run these steps:

1. Copy the `php/` folder of the repository to your project, or keep the repository where it is.
2. Build the C library: `cargo build --release -p ricemath-graph-invariants-capi`
3. Add the `php/` folder to your `composer.json` as a Composer path repository:

```json
{
    "repositories": [{ "type": "path", "url": "../ricemath-graph-invariants/php" }],
    "require": { "ricemath/graph-invariants": "@dev" }
}
```

4. Run `composer install`. Without Composer, load the classes with
   `require 'php/src/autoload.php';`.
5. Tell the package where the C library is. Set the environment variable
   `RICEMATH_GRAPH_INVARIANTS_LIB` to the full path of the file, or copy the file to `php/lib/`.

The loader tries these places in order:

1. The file in the environment variable `RICEMATH_GRAPH_INVARIANTS_LIB`.
2. The folder `php/lib/` of the package.
3. The system search (`LD_LIBRARY_PATH` on Linux, `DYLD_LIBRARY_PATH` on macOS, `PATH` on Windows).

When no place works, the exception names each place that it tried.

### The FFI setting and a web server

PHP starts with `ffi.enable=preload`. This setting allows FFI in the command line only, and in
files that `opcache.preload` loads. A web server request is blocked. This package makes its FFI
object when the first call runs, so for a web server set `ffi.enable=1` in `php.ini`.
Use `ffi.enable=1` only on a server where no user can send PHP code. For a command line
program, no setting is needed; the test programs of this package use `php -d ffi.enable=1`.
To keep the cost of the first request low, load `php/src/autoload.php` and call
`GraphInvariants::version()` from your preload script, or call it once at the start of a
long-running worker. Each call is independent and keeps no shared state.

## Quick start

Save this as `example.php`:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\GraphInvariants\GraphInvariants;
use RiceMath\GraphInvariants\GraphInvariantsException;

$graph = GraphInvariants::graphPetersen();
echo 'spanningTreeCount: ', GraphInvariants::spanningTreeCount($graph), "\n";
echo 'chromaticNumber: ', GraphInvariants::chromaticNumber($graph), "\n";
echo 'girth: ', GraphInvariants::girth($graph), "\n";
try {
    GraphInvariants::diameter(GraphInvariants::graphEmpty(0));
} catch (GraphInvariantsException $error) {
    echo 'diameter(empty): ', $error->kind->value, ' ', $error->reason, "\n";
}
```

```text
spanningTreeCount: 2000
chromaticNumber: 3
girth: 5
diameter(empty): no_value the graph has no vertices
```

Run it:

```sh
RICEMATH_GRAPH_INVARIANTS_LIB=target/release/libricemath_graph_invariants_capi.so php -d ffi.enable=1 example.php
```

## Errors

A failed C call throws `GraphInvariantsException`. No status number is returned by a
calculation. These members tell what went wrong:

- `kind`: an `ErrorKind` enum: `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`,
  or `Load` when the C library cannot be loaded. `kind->value` is the text, for example `no_value`.
- `field`: the name of the input that is wrong. `reason`: the explanation in words.
- `getCode()`: the status of the C call, that is the kind plus 256 times the position of the argument.
- `set`: the bits that tell which numbers are present: `expected` is bit 1, `found` bit 2,
  `index` bit 4, `expectedValue` bit 8 and `foundValue` bit 16. Read a number only when its bit is set.

`NoValue` means the question has no answer for this graph (for example the diameter of a graph
with no vertex). `InvalidInput` means that an argument is out of range (for example 33 vertices).
A negative size or an odd list of edge endpoints throws `InvalidArgumentException` before the call.
The process continues after an error.

## Results and numbers

Counts that can be large return `UInt128`; `(string) $value` gives the exact decimal text.
`Int128` is the signed form. A `Polynomial` has `degree` and `coefficients`, starting at the
constant term. A `Tutte` has both degrees, and `coefficient($i, $j)` gives the coefficient
of x^i y^j. A `Graph` has `n` and `adjacency` (32 bit sets); `hasEdge($u, $v)` tells if two
vertices are joined. Small counts and distances return `int`. Vertex indices start at zero.

No function of this library gives a result with a standard deviation and a note. Exact
results are exact. A spectrum is a list of `float` eigenvalues, from low to high, rounded to
the nearest 64-bit value (the `F32` name gives the 32-bit value). So there is no standard
deviation to read.

## Functions

All methods are static on `GraphInvariants`. A method that takes a graph takes a `Graph`.
Every C function has a method. The name is the C name in camel case, without the prefix
`rm_graphinv_`. A function with an `_f32` form shares the line of its table: the exact results
are the same; for a spectrum the `F32` name gives `float` values with 32-bit rounding.
A spectrum method takes the length of the output (default: the number of vertices).
`maximumMatching` gives the vertex pairs as one flat list of numbers.

<!-- BEGIN GENERATED FUNCTION TABLE -->
| PHP method | C function | Inputs (unit) | Result (unit) |
| --- | --- | --- | --- |
| `errorKind` | `rm_graphinv_error_kind` | `code`: status of a C call (no unit) | an `ErrorKind` |
| `errorKindName` | `rm_graphinv_error_kind_name` | `code`: status of a C call (no unit) | a `string` |
| `version` | `rm_graphinv_version` | none | a `string` |
| `graphEmpty` | `rm_graphinv_graph_empty` | `n`: number of vertices (count) | a `Graph` (vertices, no unit) |
| `graphPath` | `rm_graphinv_graph_path` | `n`: number of vertices (count) | a `Graph` (vertices, no unit) |
| `graphCycle` | `rm_graphinv_graph_cycle` | `n`: number of vertices (count) | a `Graph` (vertices, no unit) |
| `graphComplete` | `rm_graphinv_graph_complete` | `n`: number of vertices (count) | a `Graph` (vertices, no unit) |
| `graphStar` | `rm_graphinv_graph_star` | `n`: number of vertices (count) | a `Graph` (vertices, no unit) |
| `graphWheel` | `rm_graphinv_graph_wheel` | `n`: number of vertices (count) | a `Graph` (vertices, no unit) |
| `graphHypercube` | `rm_graphinv_graph_hypercube` | `d`: dimension (count) | a `Graph` (vertices, no unit) |
| `graphCompleteBipartite` | `rm_graphinv_graph_complete_bipartite` | `a`: size of the first part (count of vertices); `b`: size of the second part (count of vertices) | a `Graph` (vertices, no unit) |
| `graphGrid` | `rm_graphinv_graph_grid` | `r`: rows (count); `c`: columns (count) | a `Graph` (vertices, no unit) |
| `graphPetersen` | `rm_graphinv_graph_petersen` | none | a `Graph` (vertices, no unit) |
| `graphFromEdges` | `rm_graphinv_graph_from_edges` | `n`: number of vertices (count); `edges`: list of vertex index pairs (vertex indices) | a `Graph` (vertices, no unit) |
| `adjacencySpectrum`, `adjacencySpectrumF32` | `rm_graphinv_adjacency_spectrum`, `rm_graphinv_adjacency_spectrum_f32` | `g`: a `Graph` (0 to 32 vertices); `outLen`: length of the output (count of values), default the order | a list of `float`: eigenvalues, no unit, from low to high |
| `laplacianSpectrum`, `laplacianSpectrumF32` | `rm_graphinv_laplacian_spectrum`, `rm_graphinv_laplacian_spectrum_f32` | `g`: a `Graph` (0 to 32 vertices); `outLen`: length of the output (count of values), default the order | a list of `float`: eigenvalues, no unit, from low to high |
| `signlessLaplacianSpectrum`, `signlessLaplacianSpectrumF32` | `rm_graphinv_signless_laplacian_spectrum`, `rm_graphinv_signless_laplacian_spectrum_f32` | `g`: a `Graph` (0 to 32 vertices); `outLen`: length of the output (count of values), default the order | a list of `float`: eigenvalues, no unit, from low to high |
| `normalizedLaplacianSpectrum`, `normalizedLaplacianSpectrumF32` | `rm_graphinv_normalized_laplacian_spectrum`, `rm_graphinv_normalized_laplacian_spectrum_f32` | `g`: a `Graph` (0 to 32 vertices); `outLen`: length of the output (count of values), default the order | a list of `float`: eigenvalues, no unit, from low to high |
| `characteristicPolynomial` | `rm_graphinv_characteristic_polynomial` | `g`: a `Graph` (0 to 32 vertices) | a `Polynomial`, coefficients as `Int128` (no unit) |
| `laplacianCharacteristicPolynomial` | `rm_graphinv_laplacian_characteristic_polynomial` | `g`: a `Graph` (0 to 32 vertices) | a `Polynomial`, coefficients as `Int128` (no unit) |
| `chromaticPolynomial` | `rm_graphinv_chromatic_polynomial` | `g`: a `Graph` (0 to 32 vertices) | a `Polynomial`, coefficients as `Int128` (no unit) |
| `matchingPolynomial` | `rm_graphinv_matching_polynomial` | `g`: a `Graph` (0 to 32 vertices) | a `Polynomial`, coefficients as `Int128` (no unit) |
| `independencePolynomial` | `rm_graphinv_independence_polynomial` | `g`: a `Graph` (0 to 32 vertices) | a `Polynomial`, coefficients as `Int128` (no unit) |
| `cliquePolynomial` | `rm_graphinv_clique_polynomial` | `g`: a `Graph` (0 to 32 vertices) | a `Polynomial`, coefficients as `Int128` (no unit) |
| `tuttePolynomial` | `rm_graphinv_tutte_polynomial` | `g`: a `Graph` (0 to 32 vertices) | a `Tutte` polynomial, coefficients without unit |
| `chromaticNumber` | `rm_graphinv_chromatic_number` | `g`: a `Graph` (0 to 32 vertices) | an `int` (count) |
| `independenceNumber` | `rm_graphinv_independence_number` | `g`: a `Graph` (0 to 32 vertices) | an `int` (count) |
| `cliqueNumber` | `rm_graphinv_clique_number` | `g`: a `Graph` (0 to 32 vertices) | an `int` (count) |
| `componentCount` | `rm_graphinv_component_count` | `g`: a `Graph` (0 to 32 vertices) | an `int` (count) |
| `diameter` | `rm_graphinv_diameter` | `g`: a `Graph` (0 to 32 vertices) | an `int`: number of edges along paths |
| `radius` | `rm_graphinv_radius` | `g`: a `Graph` (0 to 32 vertices) | an `int`: number of edges along paths |
| `girth` | `rm_graphinv_girth` | `g`: a `Graph` (0 to 32 vertices) | an `int`: number of edges along paths |
| `triangleCount` | `rm_graphinv_triangle_count` | `g`: a `Graph` (0 to 32 vertices) | an `int` (count) |
| `wienerIndex` | `rm_graphinv_wiener_index` | `g`: a `Graph` (0 to 32 vertices) | an `int`: number of edges along paths |
| `perfectMatchingCount` | `rm_graphinv_perfect_matching_count` | `g`: a `Graph` (0 to 32 vertices) | a `UInt128` (count) |
| `spanningTreeCount` | `rm_graphinv_spanning_tree_count` | `g`: a `Graph` (0 to 32 vertices) | a `UInt128` (count) |
| `labeledGraphCount` | `rm_graphinv_labeled_graph_count` | `n`: number of vertices (count) | a `UInt128` (count) |
| `connectedLabeledGraphCount` | `rm_graphinv_connected_labeled_graph_count` | `n`: number of vertices (count) | a `UInt128` (count) |
| `labeledTreeCount` | `rm_graphinv_labeled_tree_count` | `n`: number of vertices (count) | a `UInt128` (count) |
| `unlabeledGraphCount` | `rm_graphinv_unlabeled_graph_count` | `n`: number of vertices (count) | a `UInt128` (count) |
| `unlabeledTreeCount` | `rm_graphinv_unlabeled_tree_count` | `n`: number of vertices (count) | a `UInt128` (count) |
| `signlessLaplacianCharacteristicPolynomial` | `rm_graphinv_signless_laplacian_characteristic_polynomial` | `g`: a `Graph` (0 to 32 vertices) | a `Polynomial`, coefficients as `Int128` (no unit) |
| `distanceCharacteristicPolynomial` | `rm_graphinv_distance_characteristic_polynomial` | `g`: a `Graph` (0 to 32 vertices) | a `Polynomial`, coefficients as `Int128` (no unit) |
| `seidelCharacteristicPolynomial` | `rm_graphinv_seidel_characteristic_polynomial` | `g`: a `Graph` (0 to 32 vertices) | a `Polynomial`, coefficients as `Int128` (no unit) |
| `lineGraph`, `lineGraphF32` | `rm_graphinv_line_graph`, `rm_graphinv_line_graph_f32` | `g`: a `Graph` (0 to 32 vertices) | a `Graph` (vertices, no unit) |
| `chromaticIndex`, `chromaticIndexF32` | `rm_graphinv_chromatic_index`, `rm_graphinv_chromatic_index_f32` | `g`: a `Graph` (0 to 32 vertices) | an `int` (count) |
| `acyclicOrientationCount`, `acyclicOrientationCountF32` | `rm_graphinv_acyclic_orientation_count`, `rm_graphinv_acyclic_orientation_count_f32` | `g`: a `Graph` (0 to 32 vertices) | a `UInt128` (count) |
| `labeledRootedTreeCount`, `labeledRootedTreeCountF32` | `rm_graphinv_labeled_rooted_tree_count`, `rm_graphinv_labeled_rooted_tree_count_f32` | `n`: number of vertices (count) | a `UInt128` (count) |
| `labeledForestCount`, `labeledForestCountF32` | `rm_graphinv_labeled_forest_count`, `rm_graphinv_labeled_forest_count_f32` | `n`: number of vertices (count) | a `UInt128` (count) |
| `unlabeledRootedTreeCount`, `unlabeledRootedTreeCountF32` | `rm_graphinv_unlabeled_rooted_tree_count`, `rm_graphinv_unlabeled_rooted_tree_count_f32` | `n`: number of vertices (count) | a `UInt128` (count) |
| `unlabeledConnectedGraphCount`, `unlabeledConnectedGraphCountF32` | `rm_graphinv_unlabeled_connected_graph_count`, `rm_graphinv_unlabeled_connected_graph_count_f32` | `n`: number of vertices (count) | a `UInt128` (count) |
| `unlabeledForestCount`, `unlabeledForestCountF32` | `rm_graphinv_unlabeled_forest_count`, `rm_graphinv_unlabeled_forest_count_f32` | `n`: number of vertices (count) | a `UInt128` (count) |
| `labeledEvenGraphCount`, `labeledEvenGraphCountF32` | `rm_graphinv_labeled_even_graph_count`, `rm_graphinv_labeled_even_graph_count_f32` | `n`: number of vertices (count) | a `UInt128` (count) |
| `labeledBicolouredGraphCount`, `labeledBicolouredGraphCountF32` | `rm_graphinv_labeled_bicoloured_graph_count`, `rm_graphinv_labeled_bicoloured_graph_count_f32` | `n`: number of vertices (count) | a `UInt128` (count) |
| `dominationPolynomial`, `dominationPolynomialF32` | `rm_graphinv_domination_polynomial`, `rm_graphinv_domination_polynomial_f32` | `g`: a `Graph` (0 to 32 vertices) | a `Polynomial`, coefficients as `Int128` (no unit) |
| `dominationNumber`, `dominationNumberF32` | `rm_graphinv_domination_number`, `rm_graphinv_domination_number_f32` | `g`: a `Graph` (0 to 32 vertices) | an `int` (count) |
| `independentDominationNumber`, `independentDominationNumberF32` | `rm_graphinv_independent_domination_number`, `rm_graphinv_independent_domination_number_f32` | `g`: a `Graph` (0 to 32 vertices) | an `int` (count) |
| `vertexCoverNumber`, `vertexCoverNumberF32` | `rm_graphinv_vertex_cover_number`, `rm_graphinv_vertex_cover_number_f32` | `g`: a `Graph` (0 to 32 vertices) | an `int` (count) |
| `matchingNumber`, `matchingNumberF32` | `rm_graphinv_matching_number`, `rm_graphinv_matching_number_f32` | `g`: a `Graph` (0 to 32 vertices) | an `int` (count) |
| `hosoyaIndex`, `hosoyaIndexF32` | `rm_graphinv_hosoya_index`, `rm_graphinv_hosoya_index_f32` | `g`: a `Graph` (0 to 32 vertices) | a `UInt128` (count) |
| `edgeCoverNumber`, `edgeCoverNumberF32` | `rm_graphinv_edge_cover_number`, `rm_graphinv_edge_cover_number_f32` | `g`: a `Graph` (0 to 32 vertices) | an `int` (count) |
| `center`, `centerF32` | `rm_graphinv_center`, `rm_graphinv_center_f32` | `g`: a `Graph` (0 to 32 vertices) | an `int`, a set of vertices as bits (no unit) |
| `periphery`, `peripheryF32` | `rm_graphinv_periphery`, `rm_graphinv_periphery_f32` | `g`: a `Graph` (0 to 32 vertices) | an `int`, a set of vertices as bits (no unit) |
| `isBipartite`, `isBipartiteF32` | `rm_graphinv_is_bipartite`, `rm_graphinv_is_bipartite_f32` | `g`: a `Graph` (0 to 32 vertices) | a `bool` |
| `oddGirth`, `oddGirthF32` | `rm_graphinv_odd_girth`, `rm_graphinv_odd_girth_f32` | `g`: a `Graph` (0 to 32 vertices) | an `int`: number of edges along paths |
| `hyperWienerIndex`, `hyperWienerIndexF32` | `rm_graphinv_hyper_wiener_index`, `rm_graphinv_hyper_wiener_index_f32` | `g`: a `Graph` (0 to 32 vertices) | an `int`: number of edges along paths |
| `degreeDistance`, `degreeDistanceF32` | `rm_graphinv_degree_distance`, `rm_graphinv_degree_distance_f32` | `g`: a `Graph` (0 to 32 vertices) | an `int`: number of edges along paths |
| `gutmanIndex`, `gutmanIndexF32` | `rm_graphinv_gutman_index`, `rm_graphinv_gutman_index_f32` | `g`: a `Graph` (0 to 32 vertices) | an `int`: number of edges along paths |
| `flowPolynomial`, `flowPolynomialF32` | `rm_graphinv_flow_polynomial`, `rm_graphinv_flow_polynomial_f32` | `g`: a `Graph` (0 to 32 vertices) | a `Polynomial`, coefficients as `Int128` (no unit) |
| `reliabilityPolynomial`, `reliabilityPolynomialF32` | `rm_graphinv_reliability_polynomial`, `rm_graphinv_reliability_polynomial_f32` | `g`: a `Graph` (0 to 32 vertices) | a `Polynomial`, coefficients as `Int128` (no unit) |
| `eccentricity`, `eccentricityF32` | `rm_graphinv_eccentricity`, `rm_graphinv_eccentricity_f32` | `g`: a `Graph` (0 to 32 vertices); `v`: vertex index (from 0) | an `int`: number of edges along paths |
| `maximumMatching`, `maximumMatchingF32` | `rm_graphinv_maximum_matching`, `rm_graphinv_maximum_matching_f32` | `g`: a `Graph` (0 to 32 vertices); `capacity`: number of pairs (count), default the order | a list of `int`: the vertex pairs, 2 numbers for each pair |
| `properColouringCount`, `properColouringCountF32` | `rm_graphinv_proper_colouring_count`, `rm_graphinv_proper_colouring_count_f32` | `g`: a `Graph` (0 to 32 vertices); `k`: colours (count) | a `UInt128` (count) |
| `walkCount` | `rm_graphinv_walk_count` | `g`: a `Graph` (0 to 32 vertices); `k`: walk length (number of edges) | a `UInt128` (count) |
| `closedWalkCount` | `rm_graphinv_closed_walk_count` | `g`: a `Graph` (0 to 32 vertices); `k`: walk length (number of edges) | a `UInt128` (count) |

### adjacencySpectrum

**In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

**PHP:** `adjacencySpectrum(Graph $g, ?int $outLen = null): array`.

### laplacianSpectrum

**In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

**PHP:** `laplacianSpectrum(Graph $g, ?int $outLen = null): array`.

### signlessLaplacianSpectrum

**In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

**PHP:** `signlessLaplacianSpectrum(Graph $g, ?int $outLen = null): array`.

### normalizedLaplacianSpectrum

**In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

**PHP:** `normalizedLaplacianSpectrum(Graph $g, ?int $outLen = null): array`.

### characteristicPolynomial

**In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

**PHP:** `characteristicPolynomial(Graph $g): Polynomial`.

### laplacianCharacteristicPolynomial

**In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

**PHP:** `laplacianCharacteristicPolynomial(Graph $g): Polynomial`.

### chromaticPolynomial

**In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

**PHP:** `chromaticPolynomial(Graph $g): Polynomial`.

### matchingPolynomial

**In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

**PHP:** `matchingPolynomial(Graph $g): Polynomial`.

### independencePolynomial

**In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

**PHP:** `independencePolynomial(Graph $g): Polynomial`.

### cliquePolynomial

**In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

**PHP:** `cliquePolynomial(Graph $g): Polynomial`.

### tuttePolynomial

**In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

**PHP:** `tuttePolynomial(Graph $g): Tutte`.

### chromaticNumber

**In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

**PHP:** `chromaticNumber(Graph $g): int`.

### independenceNumber

**In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

**PHP:** `independenceNumber(Graph $g): int`.

### cliqueNumber

**In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

**PHP:** `cliqueNumber(Graph $g): int`.

### componentCount

**In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

**PHP:** `componentCount(Graph $g): int`.

### diameter

**In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

**PHP:** `diameter(Graph $g): int`.

### radius

**In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

**PHP:** `radius(Graph $g): int`.

### girth

**In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

**PHP:** `girth(Graph $g): int`.

### triangleCount

**In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

**PHP:** `triangleCount(Graph $g): int`.

### wienerIndex

**In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

**PHP:** `wienerIndex(Graph $g): int`.

### perfectMatchingCount

**In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

**PHP:** `perfectMatchingCount(Graph $g): UInt128`.

### spanningTreeCount

**In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

**PHP:** `spanningTreeCount(Graph $g): UInt128`.

### labeledGraphCount

**In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

**PHP:** `labeledGraphCount(int $n): UInt128`.

### connectedLabeledGraphCount

**In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

**PHP:** `connectedLabeledGraphCount(int $n): UInt128`.

### labeledTreeCount

**In plain words:** Tells you how many trees you can build on `n` named vertices.

**PHP:** `labeledTreeCount(int $n): UInt128`.

### unlabeledGraphCount

**In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

**PHP:** `unlabeledGraphCount(int $n): UInt128`.

### unlabeledTreeCount

**In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

**PHP:** `unlabeledTreeCount(int $n): UInt128`.

Not in this language: Graph::empty, Graph::from_edges
<!-- END GENERATED FUNCTION TABLE -->

## Release notes

### 0.2.0

- First PHP package, over the C library with FFI. It needs PHP 8.2 or later.
- Exact 128-bit integer results, `float` spectra, and detailed exceptions.
- No other PHP package is needed.

Source and help: [PHP package](https://github.com/ricemath/ricemath-graph-invariants/tree/main/php).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
