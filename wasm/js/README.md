# @ricemath/graph-invariants

This package calculates exact and floating-point invariants of small graphs: counts, polynomials, spectra, distances and colour numbers. Every number comes from the packaged .wasm file. The JavaScript wrapper computes nothing itself.

## Install

```sh
npm install @ricemath/graph-invariants
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load } from '@ricemath/graph-invariants';

const m = await load();
const g = m.graphs.petersen();
console.log(m.spanningTreeCount(g)); // 2000n
console.log(m.chromaticNumber(g)); // 3
console.log(m.labeledTreeCount(10)); // 100000000n
```

## Example (browser)

Call `load()` with no argument. It fetches `ricemath_graph_invariants_wasm.wasm` from the folder of graph-invariants.js.
A bundler can move the .wasm file. Then fetch the file yourself and pass the bytes, or pass a `WebAssembly.Module`.

```js
import { load } from '@ricemath/graph-invariants';

const bytes = await (await fetch('/assets/ricemath_graph_invariants_wasm.wasm')).arrayBuffer();
const m = await load(bytes);
```

## Functions

`load()` returns an object with these members. Graphs have at most 32 vertices.

| Member | Description |
|---|---|
| `graphs` | Graph constructors: `empty`, `path`, `cycle`, `complete`, `star`, `wheel`, `hypercube`, `completeBipartite`, `grid`, `petersen`, `fromEdges`. |
| `adjacencySpectrum`, `laplacianSpectrum`, `signlessLaplacianSpectrum`, `normalizedLaplacianSpectrum` | Spectra as a `Float64Array`, in ascending order. |
| `f32` | The same four spectra, with f32 precision. |
| `characteristicPolynomial`, `laplacianCharacteristicPolynomial`, `chromaticPolynomial`, `matchingPolynomial`, `independencePolynomial`, `cliquePolynomial` | Polynomial coefficients as `bigint[]`. |
| `tuttePolynomial` | The Tutte polynomial: `xDegree`, `yDegree` and `coefficients` as `bigint[][]`. At most 24 edges. |
| `chromaticNumber`, `independenceNumber`, `cliqueNumber`, `componentCount`, `diameter`, `radius`, `girth` | Whole numbers as `number`. |
| `triangleCount`, `wienerIndex`, `perfectMatchingCount`, `spanningTreeCount` | Exact counts as `bigint`. |
| `labeledGraphCount`, `connectedLabeledGraphCount`, `labeledTreeCount`, `unlabeledGraphCount`, `unlabeledTreeCount` | Counts for `n` vertices as `bigint`. |
| `f64` | Snake-case names for all module functions, for example `f64.is_bipartite`. |
| `call(name, words, single)` | Low-level call by module function name. |
| `version`, `functionNames`, `exports` | Module version, function names and raw WebAssembly exports. |

## Errors

A failed call throws `GraphError`. It has `code`, `kind`, `kindName`, `position`, `field` and `reason`.
The kinds are in `KIND`: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.
An unknown function name or a word that is not a u32 gives `BAD_CALL`. A Rust panic is a `WebAssembly.RuntimeError`.

## Numbers and accuracy

Exact integers are `bigint`, never `number`. Keep coefficients and counts as `bigint` when you calculate with them.
Spectra are `Float64Array`. The `f32` object gives f32 values in a `Float64Array` without loss.
Spectrum rows of the validation report use a bound of k × epsilon × max(1, largest absolute oracle eigenvalue). The largest k is 64.
These are fixture measurements, not error guarantees for every graph.
Chromatic, Tutte, matching, independence and clique calculations have exponential cost.

## Documentation

Read the full interface at https://github.com/ricemath/ricemath-graph-invariants/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
