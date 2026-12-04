# Excel Office.js add-in

`excel/` exposes graph invariants as custom functions in the `GRAPHINV` namespace,
using the [WebAssembly wrapper](wasm.md). It has no runtime npm dependency.

## Status

Nothing is published: no AppSource listing or npm package. The Office.js chain
provides functions, generated metadata, a manifest, a shared runtime and a local
build. The separate native XLL chain follows this Office.js chain.

The Node checks exercise the custom functions without Excel. Sideloading and an
actual workbook check remain owner steps. In particular, graph arguments currently
require the wrapper's JavaScript `Graph` object (`{ n, adjacency }`, with 32 u32
adjacency bitsets). The registration passes inputs straight through: it does not
convert a worksheet range to this object. Although metadata describes `g` as a
numeric matrix, an ordinary adjacency-matrix range is not yet a working graph input.
The graph formulas in the example label Node calls; they are not a workbook setup
recipe. Scalar family-count formulas can take ordinary numeric Excel arguments.

## Functions

All Excel names below use namespace `GRAPHINV`. Double precision only: spectra
use the wrapper's `f64` methods; there are no single precision Excel functions.
Graphs are simple, undirected and unweighted, with vertex indices `0..n-1` and
`0 <= n <= 32`. No loops or repeated edges are allowed. Graphs, eigenvalues,
polynomial variables and coefficients are dimensionless. Counts have no physical
units; distances and walk lengths count edges. All numeric size/index arguments
must be integers. The table lists any tighter ranges or graph requirements.

Exact integer results with magnitude at most `9007199254740991` are Excel numbers;
larger results are decimal digit text, preserving the exact integer. Keep those
cells as text to avoid rounding. Spectra and univariate polynomial coefficients
spill as columns, with coefficients in ascending powers from the constant term.
`MAXIMUM_MATCHING` spills rows of vertex pairs. `LINE_GRAPH` returns one row:
vertex count followed by 32 adjacency bitsets. `TUTTE_POLYNOMIAL` returns one row:
x degree, y degree, then coefficients ordered by x power and within that by y
power. `CENTER` and `PERIPHERY` return u32 vertex bitmasks; `IS_BIPARTITE` returns
a Boolean. Other scalar results give counts, sizes or distances as described.

The Rust function column names the core function called through the C and wasm
layers; see the module docs in [`src/`](../src/) for methods and input rules.
Exponential algorithms (including colouring, Tutte and vertex-set recursions)
can take substantial time before reaching the input limits. Limits do not promise
interactive performance. Checked integer overflow, including intermediate overflow,
can prevent an exact result.

| Excel name | Arguments (units and ranges) | Rust function |
|---|---|---|
| `GRAPHINV.ACYCLIC_ORIENTATION_COUNT(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `acyclic_orientation_count` |
| `GRAPHINV.ADJACENCY_SPECTRUM(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `adjacency_spectrum` |
| `GRAPHINV.CENTER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `center` |
| `GRAPHINV.CHARACTERISTIC_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `characteristic_polynomial` |
| `GRAPHINV.CHROMATIC_INDEX(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, at most 32 edges. | `chromatic_index` |
| `GRAPHINV.CHROMATIC_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `chromatic_number` |
| `GRAPHINV.CHROMATIC_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `chromatic_polynomial` |
| `GRAPHINV.CLIQUE_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `clique_number` |
| `GRAPHINV.CLIQUE_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `clique_polynomial` |
| `GRAPHINV.CLOSED_WALK_COUNT(g, k)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices.; `k`: Walk length in edges, integer 0 to 128. | `closed_walk_count` |
| `GRAPHINV.COMPONENT_COUNT(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `component_count` |
| `GRAPHINV.CONNECTED_LABELED_GRAPH_COUNT(n)` | `n`: Vertex count, integer 0 to 16. | `connected_labeled_graph_count` |
| `GRAPHINV.DEGREE_DISTANCE(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `degree_distance` |
| `GRAPHINV.DIAMETER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `diameter` |
| `GRAPHINV.DISTANCE_CHARACTERISTIC_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, connected. | `distance_characteristic_polynomial` |
| `GRAPHINV.DOMINATION_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 24 vertices. | `domination_number` |
| `GRAPHINV.DOMINATION_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 24 vertices. | `domination_polynomial` |
| `GRAPHINV.ECCENTRICITY(g, v)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, connected.; `v`: Vertex index, integer 0 to g.n - 1. | `eccentricity` |
| `GRAPHINV.EDGE_COVER_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, with no isolated vertices. | `edge_cover_number` |
| `GRAPHINV.FLOW_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, at most 24 edges. | `flow_polynomial` |
| `GRAPHINV.GIRTH(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, containing a cycle. | `girth` |
| `GRAPHINV.GUTMAN_INDEX(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `gutman_index` |
| `GRAPHINV.HOSOYA_INDEX(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `hosoya_index` |
| `GRAPHINV.HYPER_WIENER_INDEX(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `hyper_wiener_index` |
| `GRAPHINV.INDEPENDENCE_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `independence_number` |
| `GRAPHINV.INDEPENDENCE_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `independence_polynomial` |
| `GRAPHINV.INDEPENDENT_DOMINATION_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `independent_domination_number` |
| `GRAPHINV.IS_BIPARTITE(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `is_bipartite` |
| `GRAPHINV.LABELED_BICOLOURED_GRAPH_COUNT(n)` | `n`: Vertex count, integer 0 to 20. | `labeled_bicoloured_graph_count` |
| `GRAPHINV.LABELED_EVEN_GRAPH_COUNT(n)` | `n`: Vertex count, integer 0 to 17. | `labeled_even_graph_count` |
| `GRAPHINV.LABELED_FOREST_COUNT(n)` | `n`: Vertex count, integer 0 to 28. | `labeled_forest_count` |
| `GRAPHINV.LABELED_GRAPH_COUNT(n)` | `n`: Vertex count, integer 0 to 16. | `labeled_graph_count` |
| `GRAPHINV.LABELED_ROOTED_TREE_COUNT(n)` | `n`: Vertex count, integer 0 to 27. | `labeled_rooted_tree_count` |
| `GRAPHINV.LABELED_TREE_COUNT(n)` | `n`: Vertex count, integer 0 to 28. | `labeled_tree_count` |
| `GRAPHINV.LAPLACIAN_CHARACTERISTIC_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `laplacian_characteristic_polynomial` |
| `GRAPHINV.LAPLACIAN_SPECTRUM(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `laplacian_spectrum` |
| `GRAPHINV.LINE_GRAPH(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, at most 32 edges. | `line_graph` |
| `GRAPHINV.MATCHING_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `matching_number` |
| `GRAPHINV.MATCHING_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `matching_polynomial` |
| `GRAPHINV.MAXIMUM_MATCHING(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `maximum_matching` |
| `GRAPHINV.NORMALIZED_LAPLACIAN_SPECTRUM(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `normalized_laplacian_spectrum` |
| `GRAPHINV.ODD_GIRTH(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, containing an odd cycle. | `odd_girth` |
| `GRAPHINV.PERFECT_MATCHING_COUNT(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `perfect_matching_count` |
| `GRAPHINV.PERIPHERY(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `periphery` |
| `GRAPHINV.PROPER_COLOURING_COUNT(g, k)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices.; `k`: Number of labelled colours, integer 0 to 4294967295. | `proper_colouring_count` |
| `GRAPHINV.RADIUS(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `radius` |
| `GRAPHINV.RELIABILITY_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, at most 24 edges. | `reliability_polynomial` |
| `GRAPHINV.SEIDEL_CHARACTERISTIC_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `seidel_characteristic_polynomial` |
| `GRAPHINV.SIGNLESS_LAPLACIAN_CHARACTERISTIC_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `signless_laplacian_characteristic_polynomial` |
| `GRAPHINV.SIGNLESS_LAPLACIAN_SPECTRUM(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `signless_laplacian_spectrum` |
| `GRAPHINV.SPANNING_TREE_COUNT(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `spanning_tree_count` |
| `GRAPHINV.TRIANGLE_COUNT(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `triangle_count` |
| `GRAPHINV.TUTTE_POLYNOMIAL(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, at most 24 edges. | `tutte_polynomial` |
| `GRAPHINV.UNLABELED_CONNECTED_GRAPH_COUNT(n)` | `n`: Vertex count, integer 0 to 16. | `unlabeled_connected_graph_count` |
| `GRAPHINV.UNLABELED_FOREST_COUNT(n)` | `n`: Vertex count, integer 0 to 84. | `unlabeled_forest_count` |
| `GRAPHINV.UNLABELED_GRAPH_COUNT(n)` | `n`: Vertex count, integer 0 to 16. | `unlabeled_graph_count` |
| `GRAPHINV.UNLABELED_ROOTED_TREE_COUNT(n)` | `n`: Vertex count, integer 0 to 84. | `unlabeled_rooted_tree_count` |
| `GRAPHINV.UNLABELED_TREE_COUNT(n)` | `n`: Vertex count, integer 0 to 84. | `unlabeled_tree_count` |
| `GRAPHINV.VERTEX_COVER_NUMBER(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices. | `vertex_cover_number` |
| `GRAPHINV.WALK_COUNT(g, k)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices.; `k`: Walk length in edges, integer 0 to 128. | `walk_count` |
| `GRAPHINV.WIENER_INDEX(g)` | `g`: Dimensionless simple undirected graph, 0 to 32 vertices, nonempty and connected. | `wiener_index` |

## Errors

| Condition | Excel cell |
|---|---|
| `GraphError` kind `INVALID_INPUT`: unsupported range, malformed graph or other invalid core input | `#NUM!` |
| `GraphError` kind `NO_VALUE`: result absent, overflow or failed convergence | `#NUM!` |
| Other `GraphError` kinds, including `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` and wrapper `BAD_CALL` | `#VALUE!` |

The hover message joins the nonempty input field and reason with `: `; if there
is no reason, it uses the kind name. The runtime makes a `CustomFunctions.Error`
with that code and message. Node's default error factory prints the code followed
by the same message. `#N/A` is available in the runtime's code table but no current
`GraphError` maps to it. Non-`GraphError` exceptions pass through unchanged; a wasm
trap is not a returned status and is not mapped by this layer.

For example, diameter of a graph with no vertices has no value. A graph object
whose vertex count cannot be serialized as u32 is a wrapper `BAD_CALL`, giving
`#VALUE!`. These are the two error cells printed below. In ordinary use, invalid
scalar family counts are checked as named inputs and give `#NUM!`.

## How it works

The manifest points to the shared runtime page `excel/src/functions.html`.
That page loads Office.js and `register.js`. On `Office.onReady`, registration
fetches the adjacent `ricemath_graph_invariants_wasm.wasm`, calls `load`, installs
the engine with `setEngine`, installs the Office error factory and associates
every ID with its implementation through `CustomFunctions.associate`.

`excel/tools/addin.mjs` generates `excel/generated/functions.json` from the
custom-function JSDoc in `excel/src/functions.ts`. The manifest's namespace is
`GRAPHINV`; the IDs and argument descriptions in that JSON determine Excel names
and help text. The build copies the runtime HTML, metadata, manifest, compiled
JavaScript, wrapper and the wasm module if it has already been built. The Rust
core computes the invariants through the C ABI and plain wasm dispatcher. The
core allocates nothing; the JavaScript wrapper copies results and converts exact
integer words to BigInt before the Excel layer converts them to numbers or text.
Spectrum square roots use `libm` through the Rust float trait.

## Build and sideload

These are **owner steps**, not actions run by the gate in Excel. Run commands
from the repository root. Install the Rust wasm target if needed, then build and
stage the module before the add-in build:

```sh
rustup target add wasm32-unknown-unknown
cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-graph-invariants-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_graph_invariants_wasm.wasm target/wasm/
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
node excel/tools/addin.mjs build target/excel/dist
```

Serve `target/excel/dist` over HTTPS on `localhost:3000` with a local certificate
trusted by the browser and Excel host. The manifest URLs beginning
`https://localhost:3000/` are sideload placeholders, not a deployed service.
Serve the directory as the URL root, preserving paths such as
`/excel/src/functions.html`, `/excel/generated/functions.json` and
`/excel/src/ricemath_graph_invariants_wasm.wasm`.

In an Excel host that supports custom functions and shared runtime, use
**Insert > Add-ins > Upload My Add-in** and select
`target/excel/dist/manifest.xml`. The upload entry can depend on host and tenant
policy. Check a scalar formula such as `=GRAPHINV.LABELED_TREE_COUNT(10)`; graph
range conversion has the limitation described under Status. The gate does not
open Excel, start an HTTPS server, trust a certificate or upload a manifest.

Online `office-addin-manifest validate target/excel/dist/manifest.xml` is a
separate owner check using an owner-installed tool and network access. The gate
uses only the repository's local manifest check; it does not run this online
validation or publish to AppSource or npm.

## Lint and tests

Host tools live outside the repository. Owner installation command:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

`RICEMATH_JS_TOOLS` can override that prefix. Use a Node version that supports
`--experimental-strip-types` and a TypeScript version that supports erasable
syntax and relative import extension rewriting. No npm install runs in the gate.

Run `tools/gate.sh` from the root. After the native and wasm checks, the Excel
steps check that `functions.json` matches JSDoc, run `tsc --strict --noEmit`,
check source and test types, run the strict type-aware ESLint configuration and
`prettier --check excel`, validate the manifest locally, replay custom functions
under Node against wasm/native results, and build `target/excel/dist`.
The gate reports missing optional tools or wasm target as `SKIPPED:` and ends
with `GATE GREEN` on success. Its ESLint paths are `excel/src` and `excel/tests`;
the docs test imports the example formatter so the example is also type checked.
Lint exceptions must use `// eslint-disable-next-line <rule> -- <reason>` on the
smallest necessary line. This example and its tests need no exceptions.

With the wasm module staged, run the focused documentation checks without Excel:

```sh
RICEMATH_GRAPH_INVARIANTS_WASM="$PWD/target/wasm/ricemath_graph_invariants_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

`excel/tests/docs.test.ts` runs the example, compares every output line with the
text block below and checks the source block against the example file. It also
changes each expected output line in memory and verifies that the comparison
fails with that line number, checks every generated ID appears in the document,
and checks required sections and formatting. New tests run in under one minute;
there are no whole-board reads or Petri net changes in this documentation row.

## Example

[`excel/examples/example.ts`](../excel/examples/example.ts) loads the module
from its first argument and prints five formulas from different Rust modules,
then two error cells and their hover messages. Numeric results use 12 significant
digits with trailing zeros removed; exact digit text remains unchanged. Semicolons
separate rows of column spills. In the Node example, `g` is the three-vertex path,
`empty` has no vertices and `bad` has an invalid u32 vertex count. These graph
names describe JavaScript objects, not defined workbook names.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_graph_invariants_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result (column spills separated by ;) / hover message
=GRAPHINV.CHARACTERISTIC_POLYNOMIAL(g) | 0; -2; 0; 1
=GRAPHINV.ADJACENCY_SPECTRUM(g) | -1.41421356237; 8.60651550138e-17; 1.41421356237
=GRAPHINV.SPANNING_TREE_COUNT(g) | 1
=GRAPHINV.CHROMATIC_NUMBER(g) | 2
=GRAPHINV.LABELED_TREE_COUNT(10) | 100000000
=GRAPHINV.DIAMETER(empty) | #NUM!: the graph has no vertices
=GRAPHINV.CHARACTERISTIC_POLYNOMIAL(bad) | #VALUE!: arguments must be u32 words
```

```ts
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/graph-invariants.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

export function display(value: unknown): string {
  if (typeof value === "number") return Number(value.toPrecision(12)).toString();
  if (Array.isArray(value)) return value.map(display).join("; ");
  return String(value);
}

function cell(formula: string, calculate: () => unknown): void {
  try {
    console.log(`${formula} | ${display(calculate())}`);
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

async function main(): Promise<void> {
  const path = process.argv[2];
  if (!path) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
  const module = await load(readFileSync(path));
  setEngine(module);
  const g = module.graphs.path(3);
  const empty = module.graphs.empty(0);
  const bad = { n: -1, adjacency: new Uint32Array(32) };
  console.log("Formula | Result (column spills separated by ;) / hover message");
  cell("=GRAPHINV.CHARACTERISTIC_POLYNOMIAL(g)", (): unknown =>
    functions.characteristic_polynomial(g),
  );
  cell("=GRAPHINV.ADJACENCY_SPECTRUM(g)", (): unknown => functions.adjacency_spectrum(g));
  cell("=GRAPHINV.SPANNING_TREE_COUNT(g)", (): unknown => functions.spanning_tree_count(g));
  cell("=GRAPHINV.CHROMATIC_NUMBER(g)", (): unknown => functions.chromatic_number(g));
  cell("=GRAPHINV.LABELED_TREE_COUNT(10)", (): unknown => functions.labeled_tree_count(10));
  cell("=GRAPHINV.DIAMETER(empty)", (): unknown => functions.diameter(empty));
  cell("=GRAPHINV.CHARACTERISTIC_POLYNOMIAL(bad)", (): unknown =>
    functions.characteristic_polynomial(bad),
  );
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main();
```
