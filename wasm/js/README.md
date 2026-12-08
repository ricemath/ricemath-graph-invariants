# @ricemath/graph-invariants

JavaScript wrapper of the ricemath-graph-invariants WebAssembly module. The package holds the
`.wasm` module; the wrapper computes nothing itself.

```sh
npm install @ricemath/graph-invariants
```

Node 22 or later:

```js
import { load } from '@ricemath/graph-invariants';

// With no argument, load() reads the .wasm file packaged next to the wrapper.
const m = await load();
const g = m.graphs.petersen();
console.log(m.version);
console.log(m.spanningTreeCount(g));
// load(bytes) still accepts your own module bytes or a WebAssembly.Module.
```

The full interface, the status kinds and the error texts are in
[docs/wasm.md](https://github.com/ricemath/ricemath-graph-invariants-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
