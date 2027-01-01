# @ricemath/graph-invariants, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-graph-invariants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-graph-invariants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-graph-invariants/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-graph-invariants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-graph-invariants/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-graph-invariants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-graph-invariants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-graph-invariants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-graph-invariants/blob/main/vb/README.md)

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. Roads and towns, computers and cables, or people and friendships are all graphs. The library counts and measures things in a graph. Engineers, scientists and students use it. Most answers are exact whole numbers, with no rounding. Here is one example. Take 4 towns in a ring, joined by 4 roads. The library tells you that there are 4 ways to keep all towns joined with only 3 roads. It also tells you that the two farthest towns are 2 roads apart.

This package gives you these functions in JavaScript and TypeScript, for Node and for the browser. Every number comes from the packaged .wasm file (WebAssembly, a compact code format that runs in Node and in browsers). The JavaScript code computes nothing itself.

## Install

```sh
npm install @ricemath/graph-invariants
```

- Supported: Node 22 or later, and browsers that run WebAssembly.
- The package is an ES module only. Use `import`, not `require`.
- TypeScript types come with the package.

```js
import { load } from '@ricemath/graph-invariants';
```

## Quick start

Example (Node). It gets a result:

```js
import { load } from '@ricemath/graph-invariants';

const m = await load();
const g = m.graphs.petersen();
console.log(m.spanningTreeCount(g)); // 2000n
console.log(m.chromaticNumber(g)); // 3
console.log(m.labeledTreeCount(10)); // 100000000n
```

Example (error). It shows an error. A graph with no vertices has no diameter:

<!-- page-error -->
```js
import { load, GraphError } from '@ricemath/graph-invariants';

const m = await load();
try {
  m.diameter(m.graphs.empty(0));
} catch (e) {
  console.log(e instanceof GraphError, e.code, e.kindName, e.reason); // true 2 no_value the graph has no vertices
}
```

Example (browser). Call `load()` with no argument. It fetches `ricemath_graph_invariants_wasm.wasm` from the folder of graph-invariants.js.
A bundler can move the .wasm file. Then fetch the file yourself and pass the bytes, or pass a `WebAssembly.Module`.

```js
import { load } from '@ricemath/graph-invariants';

const bytes = await (await fetch('/assets/ricemath_graph_invariants_wasm.wasm')).arrayBuffer();
const m = await load(bytes);
```

## Functions

`load()` returns an object `m` with these members. A graph has at most 32 vertices. The examples below use this setup:

<!-- page-setup -->
```js
const g = m.graphs.petersen();
```

Index of the functions:

- [`graphs.empty`](#graphsempty)
- [`graphs.fromEdges`](#graphsfromedges)
- [`adjacencySpectrum`](#adjacencyspectrum)
- [`laplacianSpectrum`](#laplacianspectrum)
- [`signlessLaplacianSpectrum`](#signlesslaplacianspectrum)
- [`normalizedLaplacianSpectrum`](#normalizedlaplacianspectrum)
- [`spanningTreeCount`](#spanningtreecount)
- [`characteristicPolynomial`](#characteristicpolynomial)
- [`laplacianCharacteristicPolynomial`](#laplaciancharacteristicpolynomial)
- [`chromaticPolynomial`](#chromaticpolynomial)
- [`chromaticNumber`](#chromaticnumber)
- [`tuttePolynomial`](#tuttepolynomial)
- [`matchingPolynomial`](#matchingpolynomial)
- [`perfectMatchingCount`](#perfectmatchingcount)
- [`independencePolynomial`](#independencepolynomial)
- [`cliquePolynomial`](#cliquepolynomial)
- [`independenceNumber`](#independencenumber)
- [`cliqueNumber`](#cliquenumber)
- [`labeledGraphCount`](#labeledgraphcount)
- [`connectedLabeledGraphCount`](#connectedlabeledgraphcount)
- [`labeledTreeCount`](#labeledtreecount)
- [`unlabeledGraphCount`](#unlabeledgraphcount)
- [`unlabeledTreeCount`](#unlabeledtreecount)
- [`componentCount`](#componentcount)
- [`diameter`](#diameter)
- [`radius`](#radius)
- [`wienerIndex`](#wienerindex)
- [`girth`](#girth)
- [`triangleCount`](#trianglecount)

Other graph constructors make a graph from `n`: `graphs.path(n)`, `graphs.cycle(n)`, `graphs.complete(n)`, `graphs.star(n)`, `graphs.wheel(n)`, `graphs.hypercube(d)`, `graphs.completeBipartite(a, b)`, `graphs.grid(r, c)` and `graphs.petersen()`.
The `f32` object holds the four spectrum functions with single precision. Each of them is in the section of its double-precision function.

### `graphs.empty`

- **In plain words:** Makes a graph with `n` vertices and no edge. Use it as a start, then add edges.

- **Call:** `m.graphs.empty(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | vertices | The number of vertices. | 0 to 32 |

- **Result:** A `Graph` object. `n` is the number of vertices. `adjacency` is a `Uint32Array`. Bit `v` of `adjacency[u]` is 1 when `u` and `v` are joined.
- **Errors:** Throws `GraphError` of kind `invalid_input` when `n` is above 32. Correct the number or the pair that is out of range.
- **Example:**

<!-- page-example -->
```js
const e = m.graphs.empty(3);
console.log(e.n, e.adjacency.slice(0, e.n).join(' ')); // 3 0 0 0
```

- **Method:** Checks `n`, then fills a fixed table with no edge.

### `graphs.fromEdges`

- **In plain words:** Makes a graph from a list of pairs of vertices. Use it to enter your own network.

- **Call:** `m.graphs.fromEdges(n, edges)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | vertices | The number of vertices. | 0 to 32 |
  | `edges` | `[number, number][]` | vertex numbers | The pairs of joined vertices. | Each number is 0 to `n` minus 1. No pair joins a vertex to itself. |

- **Result:** A `Graph` object. `n` is the number of vertices. `adjacency` is a `Uint32Array`. Bit `v` of `adjacency[u]` is 1 when `u` and `v` are joined.
- **Errors:** Throws `GraphError` of kind `invalid_input` when `n` is above 32, a vertex number is `n` or more, or a pair joins a vertex to itself. Correct the number or the pair that is out of range.
- **Example:**

<!-- page-example -->
```js
const p = m.graphs.fromEdges(4, [[0, 1], [1, 2], [2, 3]]);
console.log(p.n, p.adjacency.slice(0, p.n).join(' ')); // 4 2 5 10 4
```

- **Method:** Checks each pair, then sets the edge in a fixed table.

### `adjacencySpectrum`

- **In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

- **Call:** `m.adjacencySpectrum(g)` and `m.f32.adjacencySpectrum(g)` for single precision (f32)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 1 to 32 vertices |

- **Result:** `Float64Array`, no unit. It holds the eigenvalues from low to high, one for each vertex. `f32` gives the same type, with values that single precision holds. In words: The number of values written, which is the number of vertices. The values are in `out`, from low to high.
- **Errors:** Throws `GraphError` of kind `invalid_input` when `out` is too short, or the method does not settle after 64 sweeps. Give a larger `out` array.
- **Example:**

<!-- page-example -->
```js
console.log(Array.from(m.adjacencySpectrum(g), (v) => v.toFixed(6)).join(' ')); // -2.000000 -2.000000 -2.000000 -2.000000 1.000000 1.000000 1.000000 1.000000 1.000000 3.000000
console.log(Array.from(m.f32.adjacencySpectrum(g), (v) => v.toFixed(6)).join(' ')); // -2.000000 -2.000000 -2.000000 -2.000000 0.999999 1.000000 1.000000 1.000000 1.000000 3.000000
```

- **Method:** Cyclic Jacobi iteration.

### `laplacianSpectrum`

- **In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

- **Call:** `m.laplacianSpectrum(g)` and `m.f32.laplacianSpectrum(g)` for single precision (f32)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 1 to 32 vertices |

- **Result:** `Float64Array`, no unit. It holds the eigenvalues from low to high, one for each vertex. `f32` gives the same type, with values that single precision holds. In words: The number of values written. The values are in `out`, from low to high.
- **Errors:** Throws `GraphError` of kind `invalid_input` when `out` is too short, or the method does not settle after 64 sweeps. Give a larger `out` array.
- **Example:**

<!-- page-example -->
```js
console.log(Array.from(m.laplacianSpectrum(g), (v) => v.toFixed(6)).join(' ')); // 0.000000 2.000000 2.000000 2.000000 2.000000 2.000000 5.000000 5.000000 5.000000 5.000000
console.log(Array.from(m.f32.laplacianSpectrum(g), (v) => v.toFixed(6)).join(' ')); // -0.000000 2.000000 2.000000 2.000000 2.000000 2.000000 5.000000 5.000000 5.000001 5.000001
```

- **Method:** Cyclic Jacobi iteration.

### `signlessLaplacianSpectrum`

- **In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

- **Call:** `m.signlessLaplacianSpectrum(g)` and `m.f32.signlessLaplacianSpectrum(g)` for single precision (f32)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 1 to 32 vertices |

- **Result:** `Float64Array`, no unit. It holds the eigenvalues from low to high, one for each vertex. `f32` gives the same type, with values that single precision holds. In words: The number of values written. The values are in `out`, from low to high.
- **Errors:** Throws `GraphError` of kind `invalid_input` when `out` is too short, or the method does not settle after 64 sweeps. Give a larger `out` array.
- **Example:**

<!-- page-example -->
```js
console.log(Array.from(m.signlessLaplacianSpectrum(g), (v) => v.toFixed(6)).join(' ')); // 1.000000 1.000000 1.000000 1.000000 4.000000 4.000000 4.000000 4.000000 4.000000 6.000000
console.log(Array.from(m.f32.signlessLaplacianSpectrum(g), (v) => v.toFixed(6)).join(' ')); // 0.999999 1.000000 1.000000 1.000000 4.000000 4.000000 4.000000 4.000000 4.000000 6.000001
```

- **Method:** Cyclic Jacobi iteration.

### `normalizedLaplacianSpectrum`

- **In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

- **Call:** `m.normalizedLaplacianSpectrum(g)` and `m.f32.normalizedLaplacianSpectrum(g)` for single precision (f32)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 1 to 32 vertices |

- **Result:** `Float64Array`, no unit. It holds the eigenvalues from low to high, one for each vertex. `f32` gives the same type, with values that single precision holds. In words: The number of values written. The values are in `out`, from low to high.
- **Errors:** Throws `GraphError` of kind `invalid_input` when `out` is too short, or the method does not settle after 64 sweeps. Give a larger `out` array.
- **Example:**

<!-- page-example -->
```js
console.log(Array.from(m.normalizedLaplacianSpectrum(g), (v) => v.toFixed(6)).join(' ')); // 0.000000 0.666667 0.666667 0.666667 0.666667 0.666667 1.666667 1.666667 1.666667 1.666667
console.log(Array.from(m.f32.normalizedLaplacianSpectrum(g), (v) => v.toFixed(6)).join(' ')); // -0.000000 0.666667 0.666667 0.666667 0.666667 0.666667 1.666667 1.666667 1.666667 1.666667
```

- **Method:** Cyclic Jacobi iteration.

### `spanningTreeCount`

- **In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

- **Call:** `m.spanningTreeCount(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 0 to 32 vertices |

- **Result:** `bigint`, a count with no unit. In words: A whole number. A graph with no vertices gives 0.
- **Errors:** Throws `GraphError` of kind `no_value` when the count is above the largest 128-bit whole number (for example, the complete graph on 32 vertices). Use a graph with smaller numbers.
- **Example:**

<!-- page-example -->
```js
console.log(m.spanningTreeCount(g)); // 2000n
```

- **Method:** Determinant of a reduced Laplacian matrix, with three prime moduli (the matrix-tree theorem).

### `characteristicPolynomial`

- **In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

- **Call:** `m.characteristicPolynomial(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 0 to 32 vertices |

- **Result:** `bigint[]`, no unit. Index `k` holds the coefficient of `x^k`. In words: A polynomial with whole-number coefficients.
- **Errors:** Throws `GraphError` of kind `no_value` when a middle number is too big for a 128-bit whole number. Use a graph with smaller numbers.
- **Example:**

<!-- page-example -->
```js
console.log(m.characteristicPolynomial(g).join(' ')); // 48 -160 120 120 -165 -24 75 0 -15 0 1
```

- **Method:** Faddeev-LeVerrier recursion.

### `laplacianCharacteristicPolynomial`

- **In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

- **Call:** `m.laplacianCharacteristicPolynomial(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 0 to 32 vertices |

- **Result:** `bigint[]`, no unit. Index `k` holds the coefficient of `x^k`. In words: A polynomial with whole-number coefficients.
- **Errors:** Throws `GraphError` of kind `no_value` when a middle number is too big for a 128-bit whole number. Use a graph with smaller numbers.
- **Example:**

<!-- page-example -->
```js
console.log(m.laplacianCharacteristicPolynomial(g).join(' ')); // 0 -20000 66000 -94800 77640 -39882 13305 -2880 390 -30 1
```

- **Method:** Faddeev-LeVerrier recursion.

### `chromaticPolynomial`

- **In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

- **Call:** `m.chromaticPolynomial(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 0 to 32 vertices |

- **Result:** `bigint[]`, no unit. Index `k` holds the coefficient of `x^k`. In words: A polynomial in the number of colours, with whole-number coefficients.
- **Errors:** None for a valid graph.
- **Example:**

<!-- page-example -->
```js
console.log(m.chromaticPolynomial(g).join(' ')); // 0 -704 2606 -4305 4275 -2861 1353 -455 105 -15 1
```

- **Method:** Deletion and contraction of edges.

### `chromaticNumber`

- **In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

- **Call:** `m.chromaticNumber(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 0 to 32 vertices |

- **Result:** `number`, a whole number. In words: A whole number of colours.
- **Errors:** None for a valid graph.
- **Example:**

<!-- page-example -->
```js
console.log(m.chromaticNumber(g)); // 3
```

- **Method:** Search for the smallest number of colours that works.

### `tuttePolynomial`

- **In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

- **Call:** `m.tuttePolynomial(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph with 0 to 24 edges and at most 32 vertices |

- **Result:** `Tutte` object. `xDegree` and `yDegree` are `number`. `coefficients` is `bigint[][]`: `coefficients[i][j]` is the coefficient of `x^i y^j`. In words: A polynomial in two variables, with whole-number coefficients.
- **Errors:** Throws `GraphError` of kind `invalid_input` when the graph has more than 24 edges. Give a graph with at most 24 edges.
- **Example:**

<!-- page-example -->
```js
const t = m.tuttePolynomial(g);
console.log(t.xDegree, t.yDegree, t.coefficients.flat().reduce((a, b) => a + b, 0n)); // 9 6 2000n
```

- **Method:** Deletion and contraction of edges.

### `matchingPolynomial`

- **In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

- **Call:** `m.matchingPolynomial(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 0 to 32 vertices |

- **Result:** `bigint[]`, no unit. Index `k` holds the coefficient of `x^k`. In words: A polynomial with whole-number coefficients.
- **Errors:** None for a valid graph.
- **Example:**

<!-- page-example -->
```js
console.log(m.matchingPolynomial(g).join(' ')); // -6 0 90 0 -145 0 75 0 -15 0 1
```

- **Method:** Recursion on edges and vertices.

### `perfectMatchingCount`

- **In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

- **Call:** `m.perfectMatchingCount(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 0 to 32 vertices |

- **Result:** `bigint`, a count with no unit. In words: A whole number.
- **Errors:** None for a valid graph.
- **Example:**

<!-- page-example -->
```js
console.log(m.perfectMatchingCount(g)); // 6n
```

- **Method:** Recursion on sets of vertices.

### `independencePolynomial`

- **In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

- **Call:** `m.independencePolynomial(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 0 to 32 vertices |

- **Result:** `bigint[]`, no unit. Index `k` holds the coefficient of `x^k`. In words: A polynomial with whole-number coefficients.
- **Errors:** None for a valid graph.
- **Example:**

<!-- page-example -->
```js
console.log(m.independencePolynomial(g).join(' ')); // 1 10 30 30 5
```

- **Method:** Recursion on vertices.

### `cliquePolynomial`

- **In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

- **Call:** `m.cliquePolynomial(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 0 to 32 vertices |

- **Result:** `bigint[]`, no unit. Index `k` holds the coefficient of `x^k`. In words: A polynomial with whole-number coefficients.
- **Errors:** None for a valid graph.
- **Example:**

<!-- page-example -->
```js
console.log(m.cliquePolynomial(g).join(' ')); // 1 10 15
```

- **Method:** Recursion on vertices.

### `independenceNumber`

- **In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

- **Call:** `m.independenceNumber(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 0 to 32 vertices |

- **Result:** `number`, a whole number. In words: A whole number of vertices.
- **Errors:** None for a valid graph.
- **Example:**

<!-- page-example -->
```js
console.log(m.independenceNumber(g)); // 4
```

- **Method:** Search over sets of vertices.

### `cliqueNumber`

- **In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

- **Call:** `m.cliqueNumber(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 0 to 32 vertices |

- **Result:** `number`, a whole number. In words: A whole number of vertices.
- **Errors:** None for a valid graph.
- **Example:**

<!-- page-example -->
```js
console.log(m.cliqueNumber(g)); // 2
```

- **Method:** Search over sets of vertices.

### `labeledGraphCount`

- **In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

- **Call:** `m.labeledGraphCount(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | vertices | The number of vertices. | a count of vertices, from 0 to 16 |

- **Result:** `bigint`, a count with no unit. In words: A whole number.
- **Errors:** Throws `GraphError` of kind `invalid_input` when `n` is above 16. Give `n` in the range above.
- **Example:**

<!-- page-example -->
```js
console.log(m.labeledGraphCount(10)); // 35184372088832n
```

- **Method:** The formula 2 to the power of n(n-1)/2.

### `connectedLabeledGraphCount`

- **In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

- **Call:** `m.connectedLabeledGraphCount(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | vertices | The number of vertices. | a count of vertices, from 0 to 16 |

- **Result:** `bigint`, a count with no unit. In words: A whole number.
- **Errors:** Throws `GraphError` of kind `invalid_input` when `n` is above 16. Give `n` in the range above.
- **Example:**

<!-- page-example -->
```js
console.log(m.connectedLabeledGraphCount(10)); // 34496488594816n
```

- **Method:** A recurrence over the sizes of the pieces.

### `labeledTreeCount`

- **In plain words:** Tells you how many trees you can build on `n` named vertices.

- **Call:** `m.labeledTreeCount(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | vertices | The number of vertices. | a count of vertices, from 0 to 28 |

- **Result:** `bigint`, a count with no unit. In words: A whole number.
- **Errors:** Throws `GraphError` of kind `invalid_input` when `n` is above 28. Give `n` in the range above.
- **Example:**

<!-- page-example -->
```js
console.log(m.labeledTreeCount(10)); // 100000000n
```

- **Method:** Cayley's formula: n to the power of n-2.

### `unlabeledGraphCount`

- **In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

- **Call:** `m.unlabeledGraphCount(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | vertices | The number of vertices. | a count of vertices, from 0 to 16 |

- **Result:** `bigint`, a count with no unit. In words: A whole number.
- **Errors:** Throws `GraphError` of kind `invalid_input` when `n` is above 16. Give `n` in the range above.
- **Example:**

<!-- page-example -->
```js
console.log(m.unlabeledGraphCount(10)); // 12005168n
```

- **Method:** Counting by the cycle types of the renamings of vertices.

### `unlabeledTreeCount`

- **In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

- **Call:** `m.unlabeledTreeCount(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | vertices | The number of vertices. | a count of vertices, from 0 to 84 |

- **Result:** `bigint`, a count with no unit. In words: A whole number.
- **Errors:** Throws `GraphError` of kind `invalid_input` when `n` is above 84. Give `n` in the range above.
- **Example:**

<!-- page-example -->
```js
console.log(m.unlabeledTreeCount(10)); // 106n
```

- **Method:** Counting of rooted trees, then a correction for the root.

### `componentCount`

- **In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

- **Call:** `m.componentCount(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 0 to 32 vertices |

- **Result:** `number`, a whole number. In words: A whole number. A graph with no vertices gives 0.
- **Errors:** None for a valid graph.
- **Example:**

<!-- page-example -->
```js
console.log(m.componentCount(g)); // 1
```

- **Method:** Search from each vertex that is not yet reached.

### `diameter`

- **In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

- **Call:** `m.diameter(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a connected graph, 1 to 32 vertices |

- **Result:** `number`, a whole number. In words: A whole number of edges.
- **Errors:** Throws `GraphError` of kind `no_value` when the graph has no vertices, or the graph is not connected. Give a connected graph with at least one vertex.
- **Example:**

<!-- page-example -->
```js
console.log(m.diameter(g)); // 2
```

- **Method:** Breadth-first search from each vertex.

### `radius`

- **In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

- **Call:** `m.radius(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a connected graph, 1 to 32 vertices |

- **Result:** `number`, a whole number. In words: A whole number of edges.
- **Errors:** Throws `GraphError` of kind `no_value` when the graph has no vertices, or the graph is not connected. Give a connected graph with at least one vertex.
- **Example:**

<!-- page-example -->
```js
console.log(m.radius(g)); // 2
```

- **Method:** Breadth-first search from each vertex.

### `wienerIndex`

- **In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

- **Call:** `m.wienerIndex(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a connected graph, 1 to 32 vertices |

- **Result:** `bigint`, a count with no unit. In words: A whole number.
- **Errors:** Throws `GraphError` of kind `no_value` when the graph has no vertices, or the graph is not connected. Give a connected graph with at least one vertex.
- **Example:**

<!-- page-example -->
```js
console.log(m.wienerIndex(g)); // 75n
```

- **Method:** Breadth-first search from each vertex.

### `girth`

- **In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

- **Call:** `m.girth(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 0 to 32 vertices |

- **Result:** `number`, a whole number. In words: A whole number of edges.
- **Errors:** Throws `GraphError` of kind `no_value` when the graph has no cycle. Give a graph that has a cycle.
- **Example:**

<!-- page-example -->
```js
console.log(m.girth(g)); // 5
```

- **Method:** Breadth-first search from each vertex.

### `triangleCount`

- **In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

- **Call:** `m.triangleCount(g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` | vertices | The graph. | a graph, 0 to 32 vertices |

- **Result:** `bigint`, a count with no unit. In words: A whole number.
- **Errors:** None for a valid graph.
- **Example:**

<!-- page-example -->
```js
console.log(m.triangleCount(g)); // 0n
```

- **Method:** Count of shared neighbours on each edge.

## Errors

A failed call throws `GraphError`. It extends `Error`. It has these fields:

- `code`: the status number of the call.
- `kind` and `kindName`: the kind, as a number and as a name.
- `position`: the zero-based position of the input that caused the error, or -1 when no input is named.
- `field`: the name of that input.
- `reason`: the reason, in words.

The kinds are in `KIND`: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.

- `invalid_input`: an input is out of range. Correct the input.
- `no_value`: the invariant has no value for this graph, or the value is too big for a 128-bit whole number.
- `BAD_CALL`: an unknown function name or a word that is not a u32, in a low-level `call`.

A Rust panic is a `WebAssembly.RuntimeError`.

## Number types

- Exact integers are `bigint`, never `number`. Keep coefficients and counts as `bigint` when you calculate with them.
- Whole numbers that are small, such as a diameter or a colour count, are `number`.
- Spectra are `Float64Array`, in ascending order. The `f32` object gives f32 values in a `Float64Array` without loss.
- A `Graph` has `n` (a `number`) and `adjacency` (a `Uint32Array`).
- Chromatic, Tutte, matching, independence and clique calculations have exponential cost.

### Which forms exist

The list `docs/number-forms.tsv` says which forms of a number each function has. In this package only the four spectrum functions have a second form: single precision (`f32`), which is the `m.f32` object. It rounds each value to a single-precision number and gives a `Float64Array`. Every other function has only its plain form. There is no `nameF32`, no `nameRatio` and no integer form, for these reasons:

- The other functions take a graph or a whole number, and give a whole number, a polynomial, a yes-or-no answer or a graph. They have no real number to round, so a single-precision form or a ratio form would change nothing.
- An exact result is already a `bigint`, so it needs no ratio.
- A result that is a whole number has no uncertainty, so there is no uncertain form.

One example of each form that exists. The output is in the comments.

```js
const g = m.graphs.complete(3);
console.log(Array.from(m.adjacencySpectrum(g), (v) => v.toFixed(6)).join(' ')); // -1.000000 -1.000000 2.000000
console.log(Array.from(m.f32.adjacencySpectrum(g), (v) => v.toFixed(6)).join(' ')); // -1.000000 -1.000000 2.000000
console.log(m.spanningTreeCount(g)); // 3n
```

A test reads the list and fails when a row gets a form that this package does not have.

## Accuracy

Exact results have no error. They are whole numbers, and a result that is too big for 128 bits is an error.
Spectra are decimal numbers. The checks compare each spectrum with an independent reference calculation.
The allowed error is k × epsilon × max(1, the largest absolute reference eigenvalue), where epsilon is the rounding step of the type. The largest k is 64.
These are measurements on test graphs, not a promise for every graph.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-graph-invariants/blob/main/CHANGELOG.md).

### JavaScript 0.1.1 (2026-12-11)

Package `@ricemath/graph-invariants` on npm.

- All the invariant functions of the Rust crate, for Node and for the browser (WebAssembly).
- Exact results are `BigInt` values.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-graph-invariants/issues).

## Technical notes

- `m.f64` holds snake-case names for all module functions, for example `f64.is_bipartite`. It also holds functions that are not in the sections above.
- `m.call(name, words, single)` is the low-level call by module function name. It returns a `BigUint64Array`.
- `m.version`, `m.functionNames` and `m.exports` give the module version, the function names and the raw WebAssembly exports.
- `GraphError` is built from the detail record that the module writes: `field` is at offset 48 and `reason` at offset 80.
- Read the full interface in [docs/wasm.md](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
