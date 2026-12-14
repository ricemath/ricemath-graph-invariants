# graphinvariants, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/graph-invariants.svg)](https://pkg.go.dev/ricemath.com/graph-invariants)

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. Roads and towns, computers and cables, or people and friendships are all graphs. The library counts and measures things in a graph. Engineers, scientists and students use it. Most answers are exact whole numbers, with no rounding. Here is one example. Take 4 towns in a ring, joined by 4 roads. The library tells you that there are 4 ways to keep all towns joined with only 3 roads. It also tells you that the two farthest towns are 2 roads apart.

This package is a pure Go port of the Rust crate in this repository. It uses the Go standard library only.

## Words to know

- **Graph:** a set of points (vertices) and links (edges) between some pairs of them.
- **Vertex:** one point of a graph. This library numbers the vertices 0, 1, 2, and so on.
- **Edge:** a link between two vertices.
- **Degree:** the number of edges at a vertex.
- **Connected:** you can go from each vertex to each other vertex along edges.
- **Cycle:** a path along edges that comes back to its start.
- **Tree:** a connected graph with no cycle.
- **Spanning tree:** a tree that uses all vertices of a graph and some of its edges.
- **Matrix:** a table of numbers.
- **Adjacency matrix:** a table with 1 where two vertices are joined and 0 where they are not.
- **Laplacian matrix:** the adjacency table with the degrees on the diagonal and with minus signs for the joins.
- **Eigenvalue:** a special number that a matrix gives. The list of them is the spectrum.
- **Polynomial:** a sum of powers of a variable, each with a number in front. The numbers in front are the coefficients.
- **Matching:** a set of edges that share no vertex.
- **Independent set:** a set of vertices with no edge between any two of them.
- **Clique:** a set of vertices that are all joined to each other.
- **Colouring:** a colour for each vertex, so that joined vertices have different colours.
- **Exact:** the result is a whole number or a whole-number polynomial, with no rounding.

Each function In this page, a polynomial is a list of whole-number coefficients from the constant term upward.

## Install

In your Go module, run:

```sh
go get ricemath.com/graph-invariants@latest
```

- **Go version:** Go 1.24 or newer.
- **Platforms:** the pure Go package builds for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x. It needs no cgo, no C compiler and no other Go module.
- **Import:** `import "ricemath.com/graph-invariants"`. The package name is `graphinvariants`.

See [INSTALL.md](INSTALL.md) for fixed versions, offline builds and work from a clone.

## Quick start

This complete program is the first marked example in [example_test.go](example_test.go).

```go
package main

import (
	"fmt"

	graphinvariants "ricemath.com/graph-invariants"
)

func main() {
	// The first characteristic_polynomial fixture is the graph with no vertices.
	g := graphinvariants.Graph{}
	p, err := graphinvariants.CharacteristicPolynomial(&g)
	if err != nil {
		fmt.Printf("characteristic_polynomial: %v\n", err)
		return
	}
	fmt.Printf("characteristic_polynomial: %.10g\n", float64(p.Coefficient(0).Int64()))
}
```

```text
characteristic_polynomial: 1
```

This program gets two results for a ring of 4 towns.

```go
package main

import (
	"fmt"

	graphinvariants "ricemath.com/graph-invariants"
)

func main() {
	g, err := graphinvariants.GraphCycle(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	trees, err := graphinvariants.SpanningTreeCount(&g)
	if err != nil {
		fmt.Println(err)
		return
	}
	d, err := graphinvariants.Diameter(&g)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println("spanning trees:", trees)
	fmt.Println("diameter:", d)
}
```

```text
spanning trees: 4
diameter: 2
```

This program shows an error. A complete graph on 32 vertices has more spanning trees than a 128-bit whole number can hold.

```go
package main

import (
	"errors"
	"fmt"

	graphinvariants "ricemath.com/graph-invariants"
)

func main() {
	g, err := graphinvariants.GraphComplete(32)
	if err != nil {
		fmt.Println(err)
		return
	}
	_, err = graphinvariants.SpanningTreeCount(&g)
	fmt.Println("error:", err)
	fmt.Println("no value:", errors.Is(err, graphinvariants.ErrNoValue))
	var detail *graphinvariants.NoValueError
	if errors.As(err, &detail) {
		fmt.Println("reason:", detail.Reason)
	}
}
```

```text
error: no value: integer arithmetic overflow
no value: true
reason: integer arithmetic overflow
```

## Functions

A graph has at most 32 vertices. This table is the index. Each name links to its section.

| Function | What it gives |
|---|---|
| [`AdjacencySpectrum`](#adjacencyspectrum) | Gives the eigenvalues of the adjacency matrix. |
| [`LaplacianSpectrum`](#laplacianspectrum) | Gives the eigenvalues of the Laplacian matrix. |
| [`SignlessLaplacianSpectrum`](#signlesslaplacianspectrum) | Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). |
| [`NormalizedLaplacianSpectrum`](#normalizedlaplacianspectrum) | Gives the eigenvalues of the normalized Laplacian matrix. |
| [`SpanningTreeCount`](#spanningtreecount) | Tells you how many different spanning trees a graph has. |
| [`CharacteristicPolynomial`](#characteristicpolynomial) | Gives the exact polynomial whose roots are the adjacency eigenvalues. |
| [`LaplacianCharacteristicPolynomial`](#laplaciancharacteristicpolynomial) | Gives the exact polynomial whose roots are the Laplacian eigenvalues. |
| [`ChromaticPolynomial`](#chromaticpolynomial) | Tells you, for each number of colours, how many proper colourings the graph has. |
| [`ChromaticNumber`](#chromaticnumber) | Tells you the fewest colours that colour the graph properly. |
| [`TuttePolynomial`](#tuttepolynomial) | Gives the Tutte polynomial of a graph. |
| [`MatchingPolynomial`](#matchingpolynomial) | Counts the matchings of each size and gives them as one polynomial. |
| [`PerfectMatchingCount`](#perfectmatchingcount) | Tells you how many ways you can pair all vertices so that each vertex is in one pair. |
| [`IndependencePolynomial`](#independencepolynomial) | Counts the independent sets of each size and gives them as one polynomial. |
| [`CliquePolynomial`](#cliquepolynomial) | Counts the cliques of each size and gives them as one polynomial. |
| [`IndependenceNumber`](#independencenumber) | Tells you the size of the largest independent set. |
| [`CliqueNumber`](#cliquenumber) | Tells you the size of the largest clique. |
| [`LabeledGraphCount`](#labeledgraphcount) | Tells you how many different graphs you can draw on `n` named vertices. |
| [`ConnectedLabeledGraphCount`](#connectedlabeledgraphcount) | Tells you how many of the graphs on `n` named vertices are in one piece. |
| [`LabeledTreeCount`](#labeledtreecount) | Tells you how many trees you can build on `n` named vertices. |
| [`UnlabeledGraphCount`](#unlabeledgraphcount) | Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices. |
| [`UnlabeledTreeCount`](#unlabeledtreecount) | Tells you how many trees on `n` vertices are different when you ignore the names of the vertices. |
| [`ComponentCount`](#componentcount) | Tells you how many separate pieces the graph has. |
| [`Diameter`](#diameter) | Tells you the longest of all the shortest trips between two vertices. |
| [`Radius`](#radius) | Tells you how far the best-placed vertex is from the vertex that is farthest from it. |
| [`WienerIndex`](#wienerindex) | Adds up the shortest distances of all pairs of vertices. |
| [`Girth`](#girth) | Tells you the length of the shortest cycle. |
| [`TriangleCount`](#trianglecount) | Tells you how many triangles the graph has. |

Build a graph first with a constructor, for example `graphinvariants.GraphCycle(4)`. A constructor returns `(Graph, error)`. Pass the graph to a function as `&g`.

The package also exports these types, constructors and invariant functions.
The [Go reference](https://pkg.go.dev/ricemath.com/graph-invariants) gives their full signatures.

| Name | What it gives |
|---|---|
| `SignlessLaplacianCharacteristicPolynomial` | Returns det(xI-(D+A)), unitless ascending i128 coefficients. |
| `DistanceCharacteristicPolynomial` | Returns det(xI-M), M shortest distances in edges, ascending i128 coefficients. |
| `SeidelCharacteristicPolynomial` | Returns det(xI-(J-I-2A)), unitless ascending i128 coefficients. |
| `WalkCount` | Returns sum of entries of A^k, a dimensionless u128 count of ordered walks; k=0 gives order. |
| `ClosedWalkCount` | Returns trace(A^k), a dimensionless u128 count of walks returning to their origin. |
| `LineGraph` | Returns L(G): one vertex per edge, adjacent iff the edges share an end. |
| `ChromaticIndex` | Returns chi(L(G)), in edge colors; no edges gives zero. |
| `AcyclicOrientationCount` | Returns \|P(G,-1)\|, a unitless u128 count. |
| `ProperColouringCount` | Returns P(G,k), a unitless count using k labeled colors. |
| `InvalidInputError` | Gives the argument name and the reason it is invalid. |
| `NoValueError` | Gives the reason a valid input has no result. |
| `LabeledRootedTreeCount` | Returns n^(n-1), a unitless rooted-tree count (0 at n=0). |
| `LabeledForestCount` | Returns f_n=sum C(n-1,k-1)k^(k-2)f_(n-k), a unitless count (f_0=1). |
| `UnlabeledRootedTreeCount` | Returns r_n with (n-1)r_n=sum_{k=1}^{n-1}(sum_{d\|k}d*r_d)r_(n-k). |
| `UnlabeledConnectedGraphCount` | Returns the inverse Euler transform of unlabeled graph counts, unitless. |
| `UnlabeledForestCount` | Returns the Euler transform f_n=sum_{k=1}^n(sum_{d\|k}d*t_d)f_(n-k)/n. |
| `LabeledEvenGraphCount` | Returns 2^((n-1)(n-2)/2), a unitless count, with 1 at n=0,1. |
| `LabeledBicolouredGraphCount` | Returns sum C(n,k)2^(k(n-k)), counting graphs with chosen labeled colors. |
| `Graph` | Is a simple undirected graph on vertices 0..n; its zero value has no vertices. |
| `GraphEmpty` | Constructs n isolated vertices; InvalidInputError names n outside 0..32. |
| `GraphFromEdges` | Checks n then endpoint range, loops, repeats; InvalidInputError names n or edges. |
| `GraphPath` | Constructs 0-1-...-(n-1), n vertices; invalid n gives InvalidInputError. |
| `GraphCycle` | Closes the n-vertex path; InvalidInputError names n unless 3<=n<=32. |
| `GraphComplete` | Constructs K_n, n(n-1)/2 edges; invalid n gives InvalidInputError. |
| `GraphCompleteBipartite` | Builds K_a,b, a*b edges; InvalidInputError names a for invalid counts. |
| `GraphStar` | Constructs K_1,n-1 with center 0; InvalidInputError names n outside 1..32. |
| `GraphWheel` | Builds hub 0 and rim 1..n-1, 2(n-1) edges; InvalidInputError names n outside 4..32. |
| `GraphHypercube` | Builds Q_d with 2^d vertices; InvalidInputError names d outside 0..5 dimensions. |
| `GraphGrid` | Builds r*c vertices labeled i*c+j; InvalidInputError names r for invalid counts. |
| `GraphPetersen` | Builds outer cycle 0..4, spokes i-(i+5), inner star (5+i)-(5+(i+2)%5); no errors. |
| `Edges` | Iterates integer endpoint pairs independently of T; the zero value is exhausted. |
| `Float` | Is the supported floating-point precision, including user-defined types. |
| `DominationPolynomial` | Returns D(G,x)=sum_{N[S]=V} x^\|S\|, in unitless i128 counts. |
| `DominationNumber` | Returns min{k:D(G,x)[k]>0}, in vertices; no vertices gives zero. |
| `IndependentDominationNumber` | Returns min{\|S\|:S independent and N[S]=V}, in vertices. |
| `VertexCoverNumber` | Returns n-alpha(G), the least vertex count meeting every edge. |
| `MatchingNumber` | Returns max{k:m[k]>0}, the maximum matching size in edges. |
| `MaximumMatching` | Writes a maximum matching as [u,v] pairs with u<v and returns its edge count. |
| `HosoyaIndex` | Returns sum m[k]=sum \|mu(G,x)[k]\|, a unitless u128 count including the empty matching. |
| `EdgeCoverNumber` | Returns n-MatchingNumber(G), the least edge count covering all vertices. |
| `Eccentricity` | Is max distance from v, in edges; InvalidInputError names v first, then NoValueError means disconnected. |
| `Center` | Selects eccentricity=radius, as vertex bits; NoValueError means empty or disconnected. |
| `Periphery` | Selects eccentricity=diameter, as vertex bits; NoValueError means empty or disconnected. |
| `IsBipartite` | Reports absence of odd cycles, as a boolean; all graphs are accepted without errors. |
| `OddGirth` | Is min(2d+1) over same-layer BFS edges, in edges; NoValueError means no odd cycle. |
| `HyperWienerIndex` | Sums (d²+d)/2 over unordered pairs, in edge-distance units; NoValueError means empty or disconnected. |
| `DegreeDistance` | Sums (deg(u)+deg(v))*d, in degree-distance units; NoValueError means empty or disconnected. |
| `GutmanIndex` | Sums deg(u)*deg(v)*d, in degree-product-distance units; NoValueError means empty or disconnected. |
| `IntPoly` | Represents sum c[k] x^k with dimensionless signed 128-bit integer coefficients. |
| `IntPolyFromCoefficients` | Constructs sum c[k] x^k in ascending powers (unitless). |
| `TuttePoly` | Represents T(x,y)=sum c[i][j] x^i y^j, with dimensionless u64 counts. |
| `TuttePolyFromCoefficients` | Constructs T from row-major counts, y varying fastest (unitless). |
| `FlowPolynomial` | Returns F(x)=(-1)^(m-n+c) T(0,1-x), in nowhere-zero flows. |
| `ReliabilityPolynomial` | Returns sum_j (sum_i t[i,j]) p^(n-1)(1-p)^(m-n+1-j), the unitless all-terminal connection probability. |

### `AdjacencySpectrum`

- **In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

- **Call:** `func AdjacencySpectrum[T Float](g *Graph, out []T) (int, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 1 to 32 vertices | 1 to 32 vertices |
  | `out` | `[]float32` or `[]float64` | none | the array that gets the eigenvalues | at least as many slots as vertices |

- **Result:** `(int, error)`, unit: none. The number of values written, which is the number of vertices. The values are in `out`, from low to high. For single precision, pass `make([]float32, g.Order())`. All the steps then use `float32`.

- **Errors:**
  - `ErrInvalidInput`: `out` is too short. Pass an array with at least as many slots as vertices.
  - `ErrNoValue`: the method does not settle after 64 sweeps. The graph gives no result. Try a different graph.

- **Example:**

```go
g, err := graphinvariants.GraphComplete(3)
if err != nil {
	fmt.Println(err)
	return
}
out := make([]float64, g.Order())
count, err := graphinvariants.AdjacencySpectrum(&g, out)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%d values: %.4f\n", count, out)
```

```text
3 values: [-1.0000 -1.0000 2.0000]
```

- **Method:** Cyclic Jacobi iteration.

### `LaplacianSpectrum`

- **In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

- **Call:** `func LaplacianSpectrum[T Float](g *Graph, out []T) (int, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 1 to 32 vertices | 1 to 32 vertices |
  | `out` | `[]float32` or `[]float64` | none | the array that gets the eigenvalues | at least as many slots as vertices |

- **Result:** `(int, error)`, unit: none. The number of values written. The values are in `out`, from low to high. For single precision, pass `make([]float32, g.Order())`. All the steps then use `float32`.

- **Errors:**
  - `ErrInvalidInput`: `out` is too short. Pass an array with at least as many slots as vertices.
  - `ErrNoValue`: the method does not settle after 64 sweeps. The graph gives no result. Try a different graph.

- **Example:**

```go
g, err := graphinvariants.GraphComplete(4)
if err != nil {
	fmt.Println(err)
	return
}
out := make([]float64, g.Order())
count, err := graphinvariants.LaplacianSpectrum(&g, out)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%d values, the largest is %.4f\n", count, out[count-1])
```

```text
4 values, the largest is 4.0000
```

- **Method:** Cyclic Jacobi iteration.

### `SignlessLaplacianSpectrum`

- **In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

- **Call:** `func SignlessLaplacianSpectrum[T Float](g *Graph, out []T) (int, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 1 to 32 vertices | 1 to 32 vertices |
  | `out` | `[]float32` or `[]float64` | none | the array that gets the eigenvalues | at least as many slots as vertices |

- **Result:** `(int, error)`, unit: none. The number of values written. The values are in `out`, from low to high. For single precision, pass `make([]float32, g.Order())`. All the steps then use `float32`.

- **Errors:**
  - `ErrInvalidInput`: `out` is too short. Pass an array with at least as many slots as vertices.
  - `ErrNoValue`: the method does not settle after 64 sweeps. The graph gives no result. Try a different graph.

- **Example:**

```go
g, err := graphinvariants.GraphComplete(3)
if err != nil {
	fmt.Println(err)
	return
}
out := make([]float64, g.Order())
count, err := graphinvariants.SignlessLaplacianSpectrum(&g, out)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%d values: %.4f\n", count, out)
```

```text
3 values: [1.0000 1.0000 4.0000]
```

- **Method:** Cyclic Jacobi iteration.

### `NormalizedLaplacianSpectrum`

- **In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

- **Call:** `func NormalizedLaplacianSpectrum[T Float](g *Graph, out []T) (int, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 1 to 32 vertices | 1 to 32 vertices |
  | `out` | `[]float32` or `[]float64` | none | the array that gets the eigenvalues | at least as many slots as vertices |

- **Result:** `(int, error)`, unit: none. The number of values written. The values are in `out`, from low to high. For single precision, pass `make([]float32, g.Order())`. All the steps then use `float32`.

- **Errors:**
  - `ErrInvalidInput`: `out` is too short. Pass an array with at least as many slots as vertices.
  - `ErrNoValue`: the method does not settle after 64 sweeps. The graph gives no result. Try a different graph.

- **Example:**

```go
g, err := graphinvariants.GraphComplete(3)
if err != nil {
	fmt.Println(err)
	return
}
out := make([]float64, g.Order())
count, err := graphinvariants.NormalizedLaplacianSpectrum(&g, out)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%d values, the largest is %.4f\n", count, out[count-1])
```

```text
3 values, the largest is 1.5000
```

- **Method:** Cyclic Jacobi iteration.

### `SpanningTreeCount`

- **In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

- **Call:** `func SpanningTreeCount(g *Graph) (*big.Int, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `(*big.Int, error)`, unit: spanning trees. A whole number. A graph with no vertices gives 0.

- **Errors:**
  - `ErrNoValue`: the result does not fit in a 128-bit whole number. Use a smaller graph.

- **Example:**

```go
g, err := graphinvariants.GraphCycle(4)
if err != nil {
	fmt.Println(err)
	return
}
n, err := graphinvariants.SpanningTreeCount(&g)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(n)
```

```text
4
```

- **Method:** Determinant of a reduced Laplacian matrix, with three prime moduli (the matrix-tree theorem).

### `CharacteristicPolynomial`

- **In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

- **Call:** `func CharacteristicPolynomial(g *Graph) (IntPoly, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `(IntPoly, error)`, unit: none. A polynomial with whole-number coefficients. The coefficients run from the constant term upward. `IntPoly` has the methods `Coefficients`, `Coefficient(k)`, `Degree` and `Evaluate`.

- **Errors:**
  - `ErrNoValue`: the result does not fit in a 128-bit whole number. Use a smaller graph.

- **Example:**

```go
g, err := graphinvariants.GraphCycle(4)
if err != nil {
	fmt.Println(err)
	return
}
p, err := graphinvariants.CharacteristicPolynomial(&g)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(p.Coefficients())
```

```text
[0 0 -4 0 1]
```

- **Method:** Faddeev-LeVerrier recursion.

### `LaplacianCharacteristicPolynomial`

- **In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

- **Call:** `func LaplacianCharacteristicPolynomial(g *Graph) (IntPoly, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `(IntPoly, error)`, unit: none. A polynomial with whole-number coefficients. The coefficients run from the constant term upward. `IntPoly` has the methods `Coefficients`, `Coefficient(k)`, `Degree` and `Evaluate`.

- **Errors:**
  - `ErrNoValue`: the result does not fit in a 128-bit whole number. Use a smaller graph.

- **Example:**

```go
g, err := graphinvariants.GraphComplete(3)
if err != nil {
	fmt.Println(err)
	return
}
p, err := graphinvariants.LaplacianCharacteristicPolynomial(&g)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(p.Coefficients())
```

```text
[0 9 -6 1]
```

- **Method:** Faddeev-LeVerrier recursion.

### `ChromaticPolynomial`

- **In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

- **Call:** `func ChromaticPolynomial(g *Graph) IntPoly`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `IntPoly`, unit: none. A polynomial in the number of colours, with whole-number coefficients. The coefficients run from the constant term upward. `IntPoly` has the methods `Coefficients`, `Coefficient(k)`, `Degree` and `Evaluate`.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```go
g, err := graphinvariants.GraphCycle(4)
if err != nil {
	fmt.Println(err)
	return
}
p := graphinvariants.ChromaticPolynomial(&g)
fmt.Println(p.Coefficients())
```

```text
[0 -3 6 -4 1]
```

- **Method:** Deletion and contraction of edges.

### `ChromaticNumber`

- **In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

- **Call:** `func ChromaticNumber(g *Graph) int`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `int`, unit: colours. A whole number of colours.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```go
g, err := graphinvariants.GraphCycle(4)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(graphinvariants.ChromaticNumber(&g))
```

```text
2
```

- **Method:** Search for the smallest number of colours that works.

### `TuttePolynomial`

- **In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

- **Call:** `func TuttePolynomial(g *Graph) (TuttePoly, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph with 0 to 24 edges and at most 32 vertices | 0 to 24 edges |

- **Result:** `(TuttePoly, error)`, unit: none. A polynomial in two variables, with whole-number coefficients. `TuttePoly` has the methods `Coefficient(i, j)` (a `uint64`, the coefficient of x^i y^j), `XDegree` and `YDegree`.

- **Errors:**
  - `ErrInvalidInput`: the graph has more than 24 edges. Use a graph with at most 24 edges.

- **Example:**

```go
g, err := graphinvariants.GraphComplete(3)
if err != nil {
	fmt.Println(err)
	return
}
p, err := graphinvariants.TuttePolynomial(&g)
if err != nil {
	fmt.Println(err)
	return
}
for i := 0; i <= p.XDegree(); i++ {
	for j := 0; j <= p.YDegree(); j++ {
		if c := p.Coefficient(i, j); c != 0 {
			fmt.Printf("%d * x^%d * y^%d\n", c, i, j)
		}
	}
}
```

```text
1 * x^0 * y^1
1 * x^1 * y^0
1 * x^2 * y^0
```

- **Method:** Deletion and contraction of edges.

### `MatchingPolynomial`

- **In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

- **Call:** `func MatchingPolynomial(g *Graph) IntPoly`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `IntPoly`, unit: none. A polynomial with whole-number coefficients. The coefficients run from the constant term upward. `IntPoly` has the methods `Coefficients`, `Coefficient(k)`, `Degree` and `Evaluate`.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```go
g, err := graphinvariants.GraphCycle(4)
if err != nil {
	fmt.Println(err)
	return
}
p := graphinvariants.MatchingPolynomial(&g)
fmt.Println(p.Coefficients())
```

```text
[2 0 -4 0 1]
```

- **Method:** Recursion on edges and vertices.

### `PerfectMatchingCount`

- **In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

- **Call:** `func PerfectMatchingCount(g *Graph) *big.Int`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `*big.Int`, unit: perfect matchings. A whole number.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```go
g, err := graphinvariants.GraphCycle(4)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(graphinvariants.PerfectMatchingCount(&g))
```

```text
2
```

- **Method:** Recursion on sets of vertices.

### `IndependencePolynomial`

- **In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

- **Call:** `func IndependencePolynomial(g *Graph) IntPoly`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `IntPoly`, unit: none. A polynomial with whole-number coefficients. The coefficients run from the constant term upward. `IntPoly` has the methods `Coefficients`, `Coefficient(k)`, `Degree` and `Evaluate`.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```go
g, err := graphinvariants.GraphCycle(4)
if err != nil {
	fmt.Println(err)
	return
}
p := graphinvariants.IndependencePolynomial(&g)
fmt.Println(p.Coefficients())
```

```text
[1 4 2]
```

- **Method:** Recursion on vertices.

### `CliquePolynomial`

- **In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

- **Call:** `func CliquePolynomial(g *Graph) IntPoly`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `IntPoly`, unit: none. A polynomial with whole-number coefficients. The coefficients run from the constant term upward. `IntPoly` has the methods `Coefficients`, `Coefficient(k)`, `Degree` and `Evaluate`.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```go
g, err := graphinvariants.GraphComplete(3)
if err != nil {
	fmt.Println(err)
	return
}
p := graphinvariants.CliquePolynomial(&g)
fmt.Println(p.Coefficients())
```

```text
[1 3 3 1]
```

- **Method:** Recursion on vertices.

### `IndependenceNumber`

- **In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

- **Call:** `func IndependenceNumber(g *Graph) int`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `int`, unit: vertices. A whole number of vertices.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```go
g, err := graphinvariants.GraphCycle(4)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(graphinvariants.IndependenceNumber(&g))
```

```text
2
```

- **Method:** Search over sets of vertices.

### `CliqueNumber`

- **In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

- **Call:** `func CliqueNumber(g *Graph) int`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `int`, unit: vertices. A whole number of vertices.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```go
g, err := graphinvariants.GraphComplete(4)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(graphinvariants.CliqueNumber(&g))
```

```text
4
```

- **Method:** Search over sets of vertices.

### `LabeledGraphCount`

- **In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

- **Call:** `func LabeledGraphCount(n int) (*big.Int, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | vertices | the number of vertices | from 0 to 16 |

- **Result:** `(*big.Int, error)`, unit: graphs. A whole number.

- **Errors:**
  - `ErrInvalidInput`: `n` is above 16. Use `n` from 0 to 16.

- **Example:**

```go
n, err := graphinvariants.LabeledGraphCount(4)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(n)
```

```text
64
```

- **Method:** The formula 2 to the power of n(n-1)/2.

### `ConnectedLabeledGraphCount`

- **In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

- **Call:** `func ConnectedLabeledGraphCount(n int) (*big.Int, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | vertices | the number of vertices | from 0 to 16 |

- **Result:** `(*big.Int, error)`, unit: graphs. A whole number.

- **Errors:**
  - `ErrInvalidInput`: `n` is above 16. Use `n` from 0 to 16.

- **Example:**

```go
n, err := graphinvariants.ConnectedLabeledGraphCount(4)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(n)
```

```text
38
```

- **Method:** A recurrence over the sizes of the pieces.

### `LabeledTreeCount`

- **In plain words:** Tells you how many trees you can build on `n` named vertices.

- **Call:** `func LabeledTreeCount(n int) (*big.Int, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | vertices | the number of vertices | from 0 to 28 |

- **Result:** `(*big.Int, error)`, unit: trees. A whole number.

- **Errors:**
  - `ErrInvalidInput`: `n` is above 28. Use `n` from 0 to 28.

- **Example:**

```go
n, err := graphinvariants.LabeledTreeCount(5)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(n)
```

```text
125
```

- **Method:** Cayley's formula: n to the power of n-2.

### `UnlabeledGraphCount`

- **In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

- **Call:** `func UnlabeledGraphCount(n int) (*big.Int, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | vertices | the number of vertices | from 0 to 16 |

- **Result:** `(*big.Int, error)`, unit: graphs. A whole number.

- **Errors:**
  - `ErrInvalidInput`: `n` is above 16. Use `n` from 0 to 16.

- **Example:**

```go
n, err := graphinvariants.UnlabeledGraphCount(5)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(n)
```

```text
34
```

- **Method:** Counting by the cycle types of the renamings of vertices.

### `UnlabeledTreeCount`

- **In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

- **Call:** `func UnlabeledTreeCount(n int) (*big.Int, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | vertices | the number of vertices | from 0 to 84 |

- **Result:** `(*big.Int, error)`, unit: trees. A whole number.

- **Errors:**
  - `ErrInvalidInput`: `n` is above 84. Use `n` from 0 to 84.

- **Example:**

```go
n, err := graphinvariants.UnlabeledTreeCount(10)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(n)
```

```text
106
```

- **Method:** Counting of rooted trees, then a correction for the root.

### `ComponentCount`

- **In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

- **Call:** `func ComponentCount(g *Graph) int`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `int`, unit: components. A whole number. A graph with no vertices gives 0.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```go
g, err := graphinvariants.GraphFromEdges(4, [][2]int{{0, 1}, {2, 3}})
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(graphinvariants.ComponentCount(&g))
```

```text
2
```

- **Method:** Search from each vertex that is not yet reached.

### `Diameter`

- **In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

- **Call:** `func Diameter(g *Graph) (int, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a connected graph, 1 to 32 vertices | 1 to 32 vertices |

- **Result:** `(int, error)`, unit: edges. A whole number of edges.

- **Errors:**
  - `ErrNoValue`: the graph has no vertices, or the graph is not connected. Use a graph that is not empty and is connected.

- **Example:**

```go
g, err := graphinvariants.GraphPath(4)
if err != nil {
	fmt.Println(err)
	return
}
n, err := graphinvariants.Diameter(&g)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(n)
```

```text
3
```

- **Method:** Breadth-first search from each vertex.

### `Radius`

- **In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

- **Call:** `func Radius(g *Graph) (int, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a connected graph, 1 to 32 vertices | 1 to 32 vertices |

- **Result:** `(int, error)`, unit: edges. A whole number of edges.

- **Errors:**
  - `ErrNoValue`: the graph has no vertices, or the graph is not connected. Use a graph that is not empty and is connected.

- **Example:**

```go
g, err := graphinvariants.GraphPath(4)
if err != nil {
	fmt.Println(err)
	return
}
n, err := graphinvariants.Radius(&g)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(n)
```

```text
2
```

- **Method:** Breadth-first search from each vertex.

### `WienerIndex`

- **In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

- **Call:** `func WienerIndex(g *Graph) (uint64, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a connected graph, 1 to 32 vertices | 1 to 32 vertices |

- **Result:** `(uint64, error)`, unit: edges, summed over pairs. A whole number.

- **Errors:**
  - `ErrNoValue`: the graph has no vertices, or the graph is not connected. Use a graph that is not empty and is connected.

- **Example:**

```go
g, err := graphinvariants.GraphPath(4)
if err != nil {
	fmt.Println(err)
	return
}
n, err := graphinvariants.WienerIndex(&g)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(n)
```

```text
10
```

- **Method:** Breadth-first search from each vertex.

### `Girth`

- **In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

- **Call:** `func Girth(g *Graph) (int, error)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `(int, error)`, unit: edges. A whole number of edges.

- **Errors:**
  - `ErrNoValue`: the graph has no cycle. Use a graph that has a cycle.

- **Example:**

```go
g, err := graphinvariants.GraphCycle(4)
if err != nil {
	fmt.Println(err)
	return
}
n, err := graphinvariants.Girth(&g)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(n)
```

```text
4
```

- **Method:** Breadth-first search from each vertex.

### `TriangleCount`

- **In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

- **Call:** `func TriangleCount(g *Graph) uint64`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `*Graph` | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `uint64`, unit: triangles. A whole number.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```go
g, err := graphinvariants.GraphComplete(4)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(graphinvariants.TriangleCount(&g))
```

```text
4
```

- **Method:** Count of shared neighbours on each edge.

## Errors

Errors use the standard Go `error` value. There are two kinds. Each has a sentinel value and a detail type:

| Sentinel | Detail type | Fields | Text |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | `invalid input {name}: {reason}` |
| `ErrNoValue` | `*NoValueError` | `Reason` | `no value: {reason}` |

- **Invalid input:** an argument is wrong. Examples: a graph size above the limit, a bad edge list, an output slice that is too short, or a number out of range. Correct the argument.
- **No value:** the input is valid, but the answer does not exist or does not fit. Examples: an integer overflow, a disconnected graph for a distance, or a graph with no cycle for the girth.

Test the kind with `errors.Is`. Read the fields with `errors.As` and a pointer to a detail pointer. Both work through wrapping with `fmt.Errorf("context: %w", err)`:

```go
if errors.Is(err, graphinvariants.ErrNoValue) {
	// the answer does not exist or does not fit
}
var detail *graphinvariants.InvalidInputError
if errors.As(err, &detail) {
	fmt.Println(detail.Name, detail.Reason)
}
```

The Quick start has a complete program for an error. A graph with no vertices has zero spanning trees. Its characteristic polynomial is 1.

## Number types

- **Counts and exact results:** `*big.Int` from `math/big`. Use its methods. Do not turn a large result into a float.
- **Small counts:** `int` or `uint64`, for example the vertex count and the Wiener index.
- **Polynomials:** `IntPoly` has signed 128-bit coefficients, kept as `*big.Int`, from the constant term upward. `TuttePoly` has `uint64` coefficients.
- **Spectra:** `float32` or `float64`, the type of the slice that you pass.
- **Graphs:** `Graph` is a value type. Edits return a copy. A graph has at most 32 vertices (`MaxVertices`).

## Accuracy

- **Exact results** are whole numbers or whole-number polynomials. The tests compare them with reference values from other tools. They must be equal.
- **Spectra** are decimal numbers. The tests compare them with values from high-precision tools. The largest error was 5.201 (double precision) and 5.971 (single precision), in units of machine epsilon times the size of the matrix values. The test limit is 64 of these units.
- The Go tests keep every result inside the same limit. Go uses its own maths library, so the last bits of a spectrum can differ from those of other languages. Compare spectra with a bound, not with `==`.

## Release notes

Newest first. This list shows what a Go user can see. The Go list is in [CHANGELOG.md](CHANGELOG.md).

- **0.1.1:** first Go release. It has all the functions, the graph builders, `IntPoly` and `TuttePoly`, the two error kinds, and spectra in `float32` and `float64`.

Release tags have the form `go/vX.Y.Z`, for example `go/v0.1.1`. The version is the version of the Rust crate that this module ports. Version v0 makes no stability promise.

## Help

Read the [package documentation](https://pkg.go.dev/ricemath.com/graph-invariants) and the [Go guide](https://github.com/ricemath/ricemath-graph-invariants/blob/HEAD/docs/go.md). See [CONTRIBUTING.md](CONTRIBUTING.md) to work on the port.

The licence is MIT OR Apache-2.0. Choose [LICENSE-MIT](LICENSE-MIT) or [LICENSE-APACHE](LICENSE-APACHE) in this folder.

To report a fault or ask a question, use the [issues page](https://github.com/ricemath/ricemath-graph-invariants/issues).

## Technical notes

This part is for people who work on the package. Users do not need it.

- The package `go/` ports every public invariant of the Rust crate. It uses the Go standard library only and does not call the C library. Name map from Rust to Go, for every function and method: [docs/go.md](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/go.md).
- Other Go names: the graph builders (`GraphEmpty`, `GraphFromEdges`, `GraphPath`, `GraphCycle`, `GraphComplete`, `GraphCompleteBipartite`, `GraphStar`, `GraphWheel`, `GraphHypercube`, `GraphGrid`, `GraphPetersen`), the graph methods (`Order`, `Size`, `HasEdge`, `Neighbors`, `Degree`, `VertexSet`, `Complement`, `Edges`, `WithoutEdge`, `WithEdge`, `WithoutVertex`, `Contract`), and the constants `MaxVertices` (32), `MaxTutteEdges` (24) and `MaxDominationVertices` (24). The package has 61 invariant functions. This page shows the 27 functions of the core set.
- Limits: expensive recursions (chromatic, Tutte, matching, independence and domination) can take exponential time. The size limits are not promises of running time.
- Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product before the addition, so no processor fuses the two steps into one. Go `math` functions are not the Rust `libm` functions, so spectrum bits can differ.
- Tests: the Go tests replay the generated reference tables that the Rust tests also use. Property tests check graph families, identities, limits and error cases. `TestEveryRustFunctionHasAGoFunction` checks the function map. `TestDocsGoNamesEveryFunction` and `TestDocsGoHoldsTheExample` check docs/go.md. `TestReadmeExamplesRun` runs every example of this page and compares the output with the page.
- Gate steps for Go (from `go/`): `go build ./...`, `go vet ./...`, `gofumpt -l go` and `goimports -l go` (no output), `staticcheck ./...`, `golangci-lint run ./...`, `CGO_ENABLED=1 go test -race -count=1 ./...`, and cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- The cgo package `go/cgo` (import path `ricemath.com/graph-invariants/cgo`, package `graphinvariantscgo`) calls the C library. Build the C library first: `cargo build --release -p ricemath-graph-invariants-capi`. It needs a C compiler. With `CGO_ENABLED=0` only the package comment is built. Choose pure Go by default. Choose cgo when you need the same spectrum bits as the Rust code.
- Ownership and concurrency: constants and sentinel errors are read-only. `Graph`, `IntPoly` and `TuttePoly` are value types, safe to share between goroutines. Use one `Edges` iterator from one goroutine. Errors are new values owned by the caller. Functions read their input, keep nothing and share no state, so concurrent calls are safe.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
