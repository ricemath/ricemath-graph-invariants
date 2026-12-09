# Pure Go package

`go/` ports every public invariant of the Rust crate to package `graphinvariants`.
It uses the Go standard library only and does not call the C library.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, errors, graphs, polynomials and shared helpers | done |
| 2 | Spectra | done |
| 3 | Characteristic polynomials and walks | done |
| 4 | Chromatic functions and graph family counts | done |
| 5 | Independence, clique, domination and matching functions | done |
| 6 | Distance and cycle invariants | done |
| 7 | Spanning trees and Tutte, flow and reliability polynomials | done |
| 8 | Document, checked examples and README | done |
| 9 | cgo package | done |

## Use

The module path is `github.com/ricemath/ricemath-graph-invariants-rust/go`,
and the package name is `graphinvariants`. Use Go 1.24 or newer.
The package is not published. Use a clone and a `replace` line in your own
`go.mod`, replacing the local path below with the clone's `go/` directory:

```gomod
require github.com/ricemath/ricemath-graph-invariants-rust/go v0.0.0

replace github.com/ricemath/ricemath-graph-invariants-rust/go => ../ricemath-graph-invariants-rust/go
```

Import it with:

```go
import graphinvariants "github.com/ricemath/ricemath-graph-invariants-rust/go"
```

There are no third-party Go modules, no `go.sum`, and no native library to link.

## API

Graphs are simple, undirected and unweighted, with at most `MaxVertices = 32`
vertices numbered `0..n-1`. Use a constructor or the zero value `Graph{}` for
no vertices. Invariant functions take `*Graph`; pass a nonnil pointer.
Graph edits return a copy, leaving the input unchanged. Expensive recursions
(chromatic, Tutte, matching, independence and domination) can take exponential
time; the size limits are not promises of practical running time.

| Rust type, error variant or constant | Go name | Representation |
|---|---|---|
| `Graph` | `Graph` | Fixed adjacency bitsets; zero value has no vertices |
| `Edges` | `Edges[T]` | Iterator; `Graph.Edges()` returns `Edges[float64]` |
| `Float` | `Float` | Type set `~float32 \| ~float64`, including defined types |
| `IntPoly` | `IntPoly` | Signed 128-bit coefficients stored with `math/big.Int` |
| `TuttePoly` | `TuttePoly` | `uint64` bivariate coefficients |
| `Error` | `error` | Standard Go error interface |
| `Error::InvalidInput` | `InvalidInputError`, `ErrInvalidInput` | Pointer detail and sentinel |
| `Error::NoValue` | `NoValueError`, `ErrNoValue` | Pointer detail and sentinel |
| `MAX_VERTICES` | `MaxVertices` | 32 vertices |
| `MAX_TUTTE_EDGES` | `MaxTutteEdges` | 24 edges |
| `MAX_DOMINATION_VERTICES` | `MaxDominationVertices` | 24 vertices |
| crate version | `Version` | Version of the ported crate |
| `i128`, `u128` | `*big.Int` | Signed or unsigned 128-bit bounds remain checked |

Polynomial coefficients run from the constant term upward. `IntPoly` has degree
at most 32. Returned `*big.Int` coefficients and counts are independent values;
use their integer methods rather than converting large results to floats.
`IntPoly.Evaluate` and `TuttePoly.Evaluate` check signed 128-bit intermediates,
including an overflow that later cancellation would remove. Tutte coefficients
have x and y degrees at most 24.

Vertex counts, edge counts, colour counts, polynomial variables, coefficients
and eigenvalues have no physical units. Distances, eccentricity, diameter,
radius and girth count edges. Wiener indices sum distances over unordered
vertex pairs; degree distance and Gutman index weight distances by vertex
degrees. Center and periphery return vertex bitsets. Matching and cover numbers
count edges or vertices as appropriate. Family enumeration functions return
counts of graphs, trees or forests.

Constructors and methods map as follows. Constructors return `(Graph, error)`
except `GraphPetersen`, which returns `Graph`.

| Rust function or method | Go name |
|---|---|
| `Graph::empty` | `GraphEmpty` |
| `Graph::from_edges` | `GraphFromEdges` |
| `Graph::path` | `GraphPath` |
| `Graph::cycle` | `GraphCycle` |
| `Graph::complete` | `GraphComplete` |
| `Graph::complete_bipartite` | `GraphCompleteBipartite` |
| `Graph::star` | `GraphStar` |
| `Graph::wheel` | `GraphWheel` |
| `Graph::hypercube` | `GraphHypercube` |
| `Graph::grid` | `GraphGrid` |
| `Graph::petersen` | `GraphPetersen` |
| `Graph::order` | `Graph.Order` |
| `Graph::size` | `Graph.Size` |
| `Graph::has_edge` | `Graph.HasEdge` |
| `Graph::neighbors` | `Graph.Neighbors` |
| `Graph::degree` | `Graph.Degree` |
| `Graph::vertex_set` | `Graph.VertexSet` |
| `Graph::complement` | `Graph.Complement` |
| `Graph::edges` | `Graph.Edges` |
| `Graph::without_edge` | `Graph.WithoutEdge` |
| `Graph::with_edge` | `Graph.WithEdge` |
| `Graph::without_vertex` | `Graph.WithoutVertex` |
| `Graph::contract` | `Graph.Contract` |
| `Edges::next` | `Edges.Next` |
| `IntPoly::from_coefficients` | `IntPolyFromCoefficients` |
| `IntPoly::coefficients` | `IntPoly.Coefficients` |
| `IntPoly::coefficient` | `IntPoly.Coefficient` |
| `IntPoly::degree` | `IntPoly.Degree` |
| `IntPoly::evaluate` | `IntPoly.Evaluate` |
| `TuttePoly::from_coefficients` | `TuttePolyFromCoefficients` |
| `TuttePoly::coefficient` | `TuttePoly.Coefficient` |
| `TuttePoly::x_degree` | `TuttePoly.XDegree` |
| `TuttePoly::y_degree` | `TuttePoly.YDegree` |
| `TuttePoly::evaluate` | `TuttePoly.Evaluate` |

`GraphFromEdges` takes `n int` and `[][2]int` endpoint pairs, rejecting invalid
endpoints, loops and repeated edges. `Edges.Next` returns `([2]int, bool)` in
lexicographic order. The polynomial constructors copy their inputs:
`IntPolyFromCoefficients` accepts `[]*big.Int`, while
`TuttePolyFromCoefficients` accepts `(dx, dy int, c []uint64)` with y varying
fastest. See the comments in [`go/`](../go/) for argument checks and limits.

The 61 invariant functions map directly to these Go names:

| Rust function | Go function |
|---|---|
| `characteristic_polynomial` | `CharacteristicPolynomial` |
| `laplacian_characteristic_polynomial` | `LaplacianCharacteristicPolynomial` |
| `signless_laplacian_characteristic_polynomial` | `SignlessLaplacianCharacteristicPolynomial` |
| `distance_characteristic_polynomial` | `DistanceCharacteristicPolynomial` |
| `seidel_characteristic_polynomial` | `SeidelCharacteristicPolynomial` |
| `walk_count` | `WalkCount` |
| `closed_walk_count` | `ClosedWalkCount` |
| `chromatic_polynomial` | `ChromaticPolynomial` |
| `chromatic_number` | `ChromaticNumber` |
| `line_graph` | `LineGraph` |
| `chromatic_index` | `ChromaticIndex` |
| `acyclic_orientation_count` | `AcyclicOrientationCount` |
| `proper_colouring_count` | `ProperColouringCount` |
| `labeled_graph_count` | `LabeledGraphCount` |
| `connected_labeled_graph_count` | `ConnectedLabeledGraphCount` |
| `labeled_tree_count` | `LabeledTreeCount` |
| `unlabeled_graph_count` | `UnlabeledGraphCount` |
| `unlabeled_tree_count` | `UnlabeledTreeCount` |
| `labeled_rooted_tree_count` | `LabeledRootedTreeCount` |
| `labeled_forest_count` | `LabeledForestCount` |
| `unlabeled_rooted_tree_count` | `UnlabeledRootedTreeCount` |
| `unlabeled_connected_graph_count` | `UnlabeledConnectedGraphCount` |
| `unlabeled_forest_count` | `UnlabeledForestCount` |
| `labeled_even_graph_count` | `LabeledEvenGraphCount` |
| `labeled_bicoloured_graph_count` | `LabeledBicolouredGraphCount` |
| `independence_polynomial` | `IndependencePolynomial` |
| `clique_polynomial` | `CliquePolynomial` |
| `independence_number` | `IndependenceNumber` |
| `clique_number` | `CliqueNumber` |
| `domination_polynomial` | `DominationPolynomial` |
| `domination_number` | `DominationNumber` |
| `independent_domination_number` | `IndependentDominationNumber` |
| `vertex_cover_number` | `VertexCoverNumber` |
| `matching_polynomial` | `MatchingPolynomial` |
| `perfect_matching_count` | `PerfectMatchingCount` |
| `matching_number` | `MatchingNumber` |
| `maximum_matching` | `MaximumMatching` |
| `hosoya_index` | `HosoyaIndex` |
| `edge_cover_number` | `EdgeCoverNumber` |
| `component_count` | `ComponentCount` |
| `diameter` | `Diameter` |
| `radius` | `Radius` |
| `wiener_index` | `WienerIndex` |
| `girth` | `Girth` |
| `triangle_count` | `TriangleCount` |
| `eccentricity` | `Eccentricity` |
| `center` | `Center` |
| `periphery` | `Periphery` |
| `is_bipartite` | `IsBipartite` |
| `odd_girth` | `OddGirth` |
| `hyper_wiener_index` | `HyperWienerIndex` |
| `degree_distance` | `DegreeDistance` |
| `gutman_index` | `GutmanIndex` |
| `adjacency_spectrum` | `AdjacencySpectrum` |
| `laplacian_spectrum` | `LaplacianSpectrum` |
| `signless_laplacian_spectrum` | `SignlessLaplacianSpectrum` |
| `normalized_laplacian_spectrum` | `NormalizedLaplacianSpectrum` |
| `spanning_tree_count` | `SpanningTreeCount` |
| `tutte_polynomial` | `TuttePolynomial` |
| `flow_polynomial` | `FlowPolynomial` |
| `reliability_polynomial` | `ReliabilityPolynomial` |

Spectra accept `out []T` with `T` satisfying `Float` (`float32` or `float64`).
They write the first `g.Order()` entries in ascending order and return
`(count int, err error)`; later entries stay unchanged. Choose precision with
`make([]float32, g.Order())` or `make([]float64, g.Order())`.
Exact functions return integers or polynomials, with an additional `error`
where the Rust API is fallible. `MaximumMatching` writes endpoint pairs into
a caller slice and returns the number written and an error.

## Errors

There are two sentinels and two detail types:

| Sentinel | Detail type | Fields | Text (the Rust `Display` format) |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | `invalid input {name}: {reason}` |
| `ErrNoValue` | `*NoValueError` | `Reason` | `no value: {reason}` |

Use `errors.Is(err, graphinvariants.ErrInvalidInput)` or
`errors.Is(err, graphinvariants.ErrNoValue)` to classify an error, and
`errors.As` with a pointer to a detail pointer to read its fields. Both work
through wrapping with `fmt.Errorf("context: %w", err)`. The example below shows
both operations for an overflow. Inputs are checked in argument order.

Invalid input includes unsupported graph sizes, malformed edge lists, short
output slices and out-of-range enumeration arguments. No value includes
integer overflow, failure of Jacobi convergence, disconnected distance inputs
and girth without a cycle. Empty or disconnected graphs have zero spanning
trees; the empty characteristic polynomial is one.

## Results and bits

The Go functions take the steps of the Rust code. Go's `math` transcendental
functions use Go algorithms rather than the Rust `libm` algorithms; the Go
helpers compute the `float32` operations through `float64` and convert back.
A Go result can therefore differ from Rust in the last bits: the spectra are
not guaranteed to be bit-identical to Rust.

The Go tests hold every fixture result within its row's tolerance, with the
same bounds as the Rust tests. Exact integers must be equal. Spectrum rows
use maximum absolute error at most `k * epsilon * scale`, with the precision's
epsilon and the row's `k` and `scale`. These checks measure the fixtures and do
not establish an error guarantee for every graph.

Products that feed a sum are written `T(x*y) + z` (and likewise for subtraction).
The explicit conversion rounds the product before addition so no architecture
fuses these operations into an FMA. This keeps the arithmetic steps separate.

## Tests

The Go tests replay `tests/fixtures/exact.tsv`, `tests/fixtures/values.tsv` and
`tests/fixtures/values_f32.tsv`. These generated fixtures are shared with Rust.
Property tests check graph families, identities, limits and error cases.
`TestEveryRustFunctionHasAGoFunction` checks the 61-function port map;
`TestDocsGoNamesEveryFunction` checks this document against that map.
`TestDocsGoHoldsTheExample` checks the two marked code blocks and output below.
The five executable examples are in [`go/example_test.go`](../go/example_test.go).

From the repository root run `tools/gate.sh`. Its Go steps use the following
commands (from `go/` unless a path says otherwise):

```sh
go build ./...
go vet ./...
# From the repository root; both commands must print nothing:
gofumpt -l go
goimports -l go
# Back in go/:
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
CGO_ENABLED=0 GOOS=linux GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=darwin GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=windows GOARCH=amd64 go build ./...
CGO_ENABLED=0 GOOS=js GOARCH=wasm go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

`golangci-lint` uses [`go/.golangci.yml`](../go/.golangci.yml). The gate skips
optional tools when absent. Without a C compiler it runs ordinary Go tests
with `CGO_ENABLED=0` in place of the race detector. Cross builds cover
linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x.
The package itself needs no cgo.

Run just the examples and document checks from `go/` with:

```sh
go test -race -run 'Example|Docs' -v ./...
```

## Example

These bodies come from `ExampleCharacteristicPolynomial` and `Example_errors`.
Use the import above plus `fmt` and `errors`. The graph inputs are those of the
first good characteristic-polynomial fixture and the first spanning-tree error
fixture. The other three examples use their functions' first good fixture rows.
Numeric values print with 10 significant digits (`%.10g`). These small values
fit exactly in the float conversions used for display.

```go
// The first characteristic_polynomial fixture is the graph with no vertices.
g := graphinvariants.Graph{}
p, err := graphinvariants.CharacteristicPolynomial(&g)
if err != nil {
	fmt.Printf("characteristic_polynomial: %v\n", err)
	return
}
fmt.Printf("characteristic_polynomial: %.10g\n", float64(p.Coefficient(0).Int64()))
```

```go
// The first spanning_tree_count error fixture is the complete graph on 32 vertices.
g, err := graphinvariants.GraphComplete(32)
if err != nil {
	fmt.Printf("graph: %v\n", err)
	return
}
_, err = graphinvariants.SpanningTreeCount(&g)
fmt.Printf("spanning_tree_count: %v\n", err)
fmt.Printf("errors.Is(ErrNoValue): %t\n", errors.Is(err, graphinvariants.ErrNoValue))
var detail *graphinvariants.NoValueError
if errors.As(err, &detail) {
	fmt.Printf("errors.As(*NoValueError): %s\n", detail.Reason)
}
```

<!-- expected output of go/example_test.go -->
```text
characteristic_polynomial: 1
spanning_tree_count: no value: integer arithmetic overflow
errors.Is(ErrNoValue): true
errors.As(*NoValueError): integer arithmetic overflow
```

## cgo package

Import `github.com/ricemath/ricemath-graph-invariants-rust/go/cgo`
(package `graphinvariantscgo`) for Rust results through the C library. Build
its static library from the repository root before building the Go package:

```sh
cargo build --release -p ricemath-graph-invariants-capi
```

Enable cgo and provide a C compiler. The wrapper uses the pure Go `Graph`,
`IntPoly`, `TuttePoly`, error types, and `*big.Int` counts. The four spectra
have `float64` functions and `F32` variants. Its package comment lists the
invariants without C exports; these remain available in the pure Go package.
Errors copy the input name and reason from a separate C detail per call.
Infallible Go signatures stay infallible; an unexpected C failure panics.
With `CGO_ENABLED=0`, only package documentation is built.

One run of `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/`,
on Intel Xeon E5-2699 v4, gave:

| Benchmark | ns/op |
|---|---:|
| BenchmarkSpanningTreeCountGo | 2164 |
| BenchmarkSpanningTreeCountCgo | 19788 |
| BenchmarkCharacteristicPolynomialGo | 54513 |
| BenchmarkCharacteristicPolynomialCgo | 103892 |

These are single-iteration measurements of the first successful fixture rows
(both graphs have no vertices); they include cold call costs and do not predict
performance for larger graphs. Choose pure Go by default for portability and
simple builds. Choose cgo when Rust's implementation and spectrum bits matter.
The agreement tests check every original exact row and both spectrum tables;
this run found 856 exact value rows and 204 spectrum value rows per precision
with identical bits.

## Ownership and concurrency per member

The first row whose names or `prefix*` pattern match a public member states its rule.
`tests/sverif.rs` (`example_census`) checks that every public member matches a row.

| Members | Ownership | Concurrency |
|---|---|---|
| `MaxVertices`, `MaxDominationVertices`, `MaxTutteEdges`, `Version`, `ErrInvalidInput`, `ErrNoValue` | Package constants and sentinel error values; never modify the sentinels. | Read from any goroutine. |
| `Graph`, `IntPoly`, `TuttePoly`, `Float` | Value types; edits and constructors return copies and never alias caller slices. | A value is safe to share between goroutines. |
| `Edges`, `Next` | An iterator owned by the caller. | Use one iterator from one goroutine. |
| `InvalidInputError`, `NoValueError`, `Error`, `Is` | Each error is a new value owned by the caller; the cgo package copies the C detail into it. | Safe to read from any goroutine. |
| `*` (functions and methods of `go` and `go/cgo`) | Inputs are read, not kept; results are new caller-owned values. The cgo package uses a separate C detail per call. | No shared state; concurrent calls are safe (`go test -race` runs the tests). |
