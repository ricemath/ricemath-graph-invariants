// Injects the boundary kinds 4, 5 and 100 through a test-only wrapper of the module exports,
// Code 100 (bad_call) has no argument position (docs/wasm.md), so it is injected alone.
// and checks the documented code, kind, kind name, field and reason of the thrown GraphError.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { GraphError, KIND, load } from '../js/graph-invariants.js';

const module = await WebAssembly.compile(await readFile(process.argv[2]));
const real = await WebAssembly.instantiate(module, {});
let injected = 0;
const exports = Object.freeze({
  ...real.exports,
  /** @param {number} n */
  rm_graphinv_wasm_call(n) {
    if (!injected) return real.exports.rm_graphinv_wasm_call(n);
    const detail = new Uint8Array(real.exports.memory.buffer, real.exports.rm_graphinv_wasm_detail_ptr(), 208);
    detail.fill(0);
    new DataView(detail.buffer, detail.byteOffset).setInt32(0, injected, true);
    detail.set(new TextEncoder().encode(`injected ${injected}`), 80);
    return injected;
  },
});
const original = WebAssembly.instantiate;
WebAssembly.instantiate = async () => Object.create(WebAssembly.Instance.prototype, { exports: { value: exports } });
const m = await load(module);
WebAssembly.instantiate = original;
assert.deepEqual([KIND.PANIC, KIND.UNKNOWN_ERROR, KIND.BAD_CALL], [4, 5, 100]);
assert.equal(m.graphs.path(3).n, 3);
for (const [kind, kindName] of [[4, 'panic'], [5, 'unknown_error'], [100, 'bad_call']]) {
  for (const code of kind === 100 ? [kind] : [kind, kind + 256]) {
    injected = code;
    assert.throws(() => m.graphs.path(3), error => {
      assert(error instanceof GraphError);
      assert.deepEqual([error.code, error.kind, error.kindName, error.field, error.reason],
        [code, kind, kindName, '', `injected ${code}`]);
      return true;
    });
  }
}
injected = 0;
assert.equal(m.graphs.path(3).n, 3);
console.log('wasm kinds: 4, 5, 100 injected and checked');
