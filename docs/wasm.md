# WebAssembly module and JavaScript wrapper

`wasm/` provides a plain C ABI over the C library for all graph constructors and 27 functions. The module has no imports and needs no wasm-bindgen, wasm-pack or npm package.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports for the graph constructors and all 27 functions | done |
| 2 | JavaScript wrapper wasm/js/ with types | done |
| 3 | Gate step: build, types check, fixture replay under Node with equal words | done |
| 4 | Document, Node example, README | done |

## Install from npm

```sh
npm install @ricemath/graph-invariants
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/graph-invariants.
The package holds the .wasm file. The sections below tell how to build from source.

## Build

Run these commands from the repository root. Installing the target is an owner
step; the gate checks for it and never installs it.

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p ricemath-graph-invariants-wasm
```

The output is
`target/wasm32-unknown-unknown/release/ricemath_graph_invariants_wasm.wasm`.
No wasm-bindgen, wasm-pack or npm is needed.

## Module ABI

Exports below use the prefix `rm_graphinv_wasm_`; addresses and lengths are u32, and status codes are i32. One instance has one argument buffer, result buffer and last-call detail per thread; a panic is a trap.

| Export | Arguments | Returns |
|---|---|---|
| `args` | `count: u32` | Address of count zeroed u32 words |
| `call`, `call_f32` | `function: u32` | C status, using f64 or f32 spectra respectively |
| `result_ptr`, `result_len` | none | Result address, length in u64 words |
| `detail_ptr` | none | Address of the 208-byte last-call detail |
| `function_name` | `function: u32` | Static nul-terminated name; zero above 37 |
| `kind_name` | `code: i32` | Static nul-terminated error-kind name |
| `version`, `function_count` | none | Static nul-terminated core version, or 38 respectively |

Call `args(count)`, write the u32 argument words into exported `memory`, then call `call(number)` or `call_f32(number)`. On success read `result_len()` u64 words at `result_ptr()`; on error results are empty and `detail_ptr()` describes the fault. Resizing arguments can invalidate their address; another call can invalidate results. Recreate JavaScript memory views after memory growth. All words are little-endian; use BigInt for exact u64 words. Strings are static and must never be freed.

Arguments: 0–6 take one size (6 takes the hypercube dimension), 7–8 two sizes, 9 none, 10 takes `n, edge_count` then `2 * edge_count` endpoints (at most 496 pairs). A graph is 33 u32 words: `n, adjacency[0..32]`; it is passed unchanged to C for validation. Calls 11–14 take a graph followed by `out_len`; 15–32 take a graph; 33–37 take `n`. Results: graphs are the same 33 words widened to u64; spectra contain count f64 bit patterns (f32 results first convert exactly to f64). Polynomials contain `degree`, then `lo, hi` for coefficients 0 through degree; hi contains the signed i64 two's-complement bits. Tutte results contain `x_degree, y_degree`, then coefficients of x^i y^j with i outer and j inner, through both degrees; C's stride of 25 is removed. Sizes and u64 counts return one word; u128 counts return `lo, hi`. Exact integers never pass through f64.

C codes and details pass through unchanged: status is kind + 256 * (position + 1) for a named C argument, or kind alone. Kinds are 0 success, 1 invalid_input, 2 no_value, 3 null_pointer, 4 panic, 5 unknown_error. Malformed calls return 100 (`bad_call`): unknown number, wrong word count, f32 outside 11–14, or over 496 pairs; detail has code 100, empty field, and fault text in reason. The [C detail layout](c-api.md#status-and-caller-owned-error-detail) is 208 bytes: code i32 at 0, set u32 at 4, expected/found/index u64 at 8/16/24, expected_value/found_value f64 at 32/40, field char[32] at 48, reason char[128] at 80. Detail is completely zero after success; strings are nul-terminated UTF-8, and numeric fields are valid only under their set bits (1, 2, 4, 8, 16 respectively).

| Number | Function | Number | Function |
|---:|---|---:|---|
| 0 | `graph_empty` | 19 | `independence_polynomial` |
| 1 | `graph_path` | 20 | `clique_polynomial` |
| 2 | `graph_cycle` | 21 | `tutte_polynomial` |
| 3 | `graph_complete` | 22 | `chromatic_number` |
| 4 | `graph_star` | 23 | `independence_number` |
| 5 | `graph_wheel` | 24 | `clique_number` |
| 6 | `graph_hypercube` | 25 | `component_count` |
| 7 | `graph_complete_bipartite` | 26 | `diameter` |
| 8 | `graph_grid` | 27 | `radius` |
| 9 | `graph_petersen` | 28 | `girth` |
| 10 | `graph_from_edges` | 29 | `triangle_count` |
| 11 | `adjacency_spectrum` | 30 | `wiener_index` |
| 12 | `laplacian_spectrum` | 31 | `perfect_matching_count` |
| 13 | `signless_laplacian_spectrum` | 32 | `spanning_tree_count` |
| 14 | `normalized_laplacian_spectrum` | 33 | `labeled_graph_count` |
| 15 | `characteristic_polynomial` | 34 | `connected_labeled_graph_count` |
| 16 | `laplacian_characteristic_polynomial` | 35 | `labeled_tree_count` |
| 17 | `chromatic_polynomial` | 36 | `unlabeled_graph_count` |
| 18 | `matching_polynomial` | 37 | `unlabeled_tree_count` |

## JavaScript wrapper

`wasm/js/graph-invariants.js` is an ES module for Node 22 and browsers. Its exports
are `KIND`, `GraphError`, and `load`. No package install or network access is needed.
`await load(source)` accepts an ArrayBuffer, typed array, or WebAssembly.Module,
instantiates with no imports, and returns the 33-member API below. The caller supplies
the module bytes; the private package contains no `.wasm` file.

Graphs are frozen objects `{ n, adjacency }`, where `adjacency` is a Uint32Array
of 32 bitsets. The typed array remains mutable; subsequent calls validate graph data
in the module. Results are copies and remain valid after later calls or memory growth.
Exact u64, u128 and i128 values are always JavaScript `bigint`, including polynomial
coefficients (constant term first). Tutte coefficients use `coefficients[i][j]` for
x^i y^j. The `f32` object has the same four spectrum members: it calls the C `_f32`
functions and returns Float64Array values that exactly represent the computed f32 values.

| Member | Arguments | Result type |
|---|---|---|
| `version` | property | string |
| `exports` | property | raw WebAssembly exports, including memory |
| `functionNames` | property | frozen array of 38 module names |
| `call` | name, u32 words, single = false | BigUint64Array copy of raw result words |
| `graphs` | property | the 11 constructors below |
| `f32` | property | the four spectrum members below |
| `graphs.empty` | n | Graph |
| `graphs.path` | n | Graph |
| `graphs.cycle` | n | Graph |
| `graphs.complete` | n | Graph |
| `graphs.star` | n | Graph |
| `graphs.wheel` | n | Graph |
| `graphs.hypercube` | d | Graph |
| `graphs.completeBipartite` | a, b | Graph |
| `graphs.grid` | r, c | Graph |
| `graphs.petersen` | none | Graph |
| `graphs.fromEdges` | n, edges: [u, v][] | Graph |
| `adjacencySpectrum` | g | Float64Array |
| `laplacianSpectrum` | g | Float64Array |
| `signlessLaplacianSpectrum` | g | Float64Array |
| `normalizedLaplacianSpectrum` | g | Float64Array |
| `characteristicPolynomial` | g | bigint[] |
| `laplacianCharacteristicPolynomial` | g | bigint[] |
| `chromaticPolynomial` | g | bigint[] |
| `matchingPolynomial` | g | bigint[] |
| `independencePolynomial` | g | bigint[] |
| `cliquePolynomial` | g | bigint[] |
| `tuttePolynomial` | g | Tutte |
| `chromaticNumber` | g | number |
| `independenceNumber` | g | number |
| `cliqueNumber` | g | number |
| `componentCount` | g | number |
| `diameter` | g | number |
| `radius` | g | number |
| `girth` | g | number |
| `triangleCount` | g | bigint |
| `wienerIndex` | g | bigint |
| `perfectMatchingCount` | g | bigint |
| `spanningTreeCount` | g | bigint |
| `labeledGraphCount` | n | bigint |
| `connectedLabeledGraphCount` | n | bigint |
| `labeledTreeCount` | n | bigint |
| `unlabeledGraphCount` | n | bigint |
| `unlabeledTreeCount` | n | bigint |

`call` resolves module function names from `functionNames`; it contains no numeric
function table. Spectrum calls pass an output capacity of 32. `GraphError` exposes
`code`, `kind`, `kindName`, `position`, `field`, and `reason`. The kind name comes
from the module; field and reason stop at their first zero byte. Position is the
zero-based C argument position, or -1 when absent. Its message includes the kind,
full code, and any detail texts. Unknown names and non-u32 words throw code 100
(`KIND.BAD_CALL`) before invoking a numbered call.

## Use from Node

From the repository root, an ES module can read the build output and pass it to
`load`. Node's `readFileSync` returns a Buffer, which is a typed array accepted
by the wrapper:

```js
import { readFileSync } from 'node:fs';
import { load } from './wasm/js/graph-invariants.js';

const bytes = readFileSync(
  'target/wasm32-unknown-unknown/release/ricemath_graph_invariants_wasm.wasm',
);
const m = await load(bytes);
const g = m.graphs.petersen();
console.log(m.spanningTreeCount(g));
console.log(m.adjacencySpectrum(g));
```

## Rules

- Use one instance for one thread. The module has no imports.
- Graphs have at most 32 vertices; the Tutte polynomial accepts at most 24 edges,
  as in the [C library](c-api.md).
- Exact integers are `BigInt`, never `Number`; keep polynomial coefficients and
  enumeration counts as `BigInt` when computing with them.
- The `f32` object gives f32 spectra, returned in a Float64Array without losing
  their f32 values.
- A Rust panic is a `WebAssembly.RuntimeError`. Returned error statuses become
  `GraphError` with the module's code, kind, kind name, field and reason.
- The wrapper is the npm package `@ricemath/graph-invariants`
  (see "Install from npm"). You can also use the wrapper from this checkout.
- A browser example page is not made yet.

## Tests and proof of equal words

After the C library steps, `tools/gate.sh` builds the release module and runs
`wasm/tests/check-types.mjs`, `wasm/examples/fixture_results.rs`, and
`wasm/tests/replay.mjs`. Missing Node or `wasm32-unknown-unknown` prints a `SKIPPED:` line.
The types check compares JavaScript exports, value declarations, all API member names,
and package metadata. The native example compares every dispatcher call with the core,
including graph construction, spectrum bits, exact result words and error kinds/fields.
It reads fixture inputs only; oracle columns remain checked by the core tests.

The native stream has tab-separated `R`, type (`int`, `f64`, `f32`), function,
`file:line`, decimal argument words joined by commas, status code, 16-digit hexadecimal
result words joined by commas, and detail field. Empty lists/fields use `-`.
The last line is `END 1327`. Node checks imports are empty and replays the raw exports,
then checks named wrappers, errors and version. Success prints `types check: 3 exports,
8 declarations, 48 members match` and `wasm replay: 1327 fixture rows with equal words
(int 903, f64 212, f32 212), 23 wrapper checks`.

## Example

[`wasm/js/example.mjs`](../wasm/js/example.mjs) builds the Petersen graph from
its 15 edges, prints exact counts and polynomial coefficients, sums the Tutte
coefficients as `BigInt`, and prints both adjacency spectra and an error detail.
The f64 spectrum uses 15 significant digits and f32 uses 6, with trailing zeros
removed. The labeled graph count shows a `BigInt` value above 2^64.

The gate copies the release module to `target/wasm/` before running this command:

```sh
node wasm/js/example.mjs target/wasm/ricemath_graph_invariants_wasm.wasm
```

The gate compares every output line with this block and fails on a difference.

<!-- expected output of wasm/js/example.mjs -->
```text
spanning_tree_count: 2000
chromatic_number: 3
chromatic_polynomial: 0 -704 2606 -4305 4275 -2861 1353 -455 105 -15 1
tutte_polynomial(1,1): 2000
adjacency_spectrum: -2 -2 -2 -2 0.999999999999999 1 1 1 1 3
adjacency_spectrum_f32: -2 -2 -2 -2 0.999999 1 1 1 1 3
labeled_tree_count(10): 100000000
labeled_graph_count(16): 1329227995784915872903807060280344576
diameter(empty): 2 2 no_value the graph has no vertices
```

## Ownership and concurrency per member

The first row whose names or `prefix*` pattern match a public member states its rule.
`tests/sverif.rs` (`example_census`) checks that every public member matches a row.

| Members | Ownership | Concurrency |
|---|---|---|
| `rm_graphinv_wasm_*` | The instance owns its argument, result and detail buffers; an address stays valid only until the next call on that instance. Name and version strings are static. | One instance for one thread; calls on one instance must not interleave. |
| `KIND` | Frozen constant object. | Any thread. |
| `GraphError` | Each thrown error is a new object owned by the catcher. | Belongs to the thread that caught it. |
| `load` | Returns a new instance that owns its module memory. | Each worker loads its own instance; loads may run in parallel. |
| `version`, `exports`, `functionNames`, `call`, `graphs`, `f32`, `f64` | Properties of one loaded instance; `functionNames` is frozen; `call` returns a copy of the result words. | Use only on the thread of the instance. |
| `*` (graph builders, spectra, polynomials, numbers and counts of the wrapper) | Each call returns a new caller-owned Graph, Float64Array, BigInt array or value copied out of instance memory. | Use only on the thread of the instance; results may then move to any thread. |
