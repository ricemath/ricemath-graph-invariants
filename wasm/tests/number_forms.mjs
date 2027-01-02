// Coverage test of the number forms: reads docs/number-forms.tsv and compares it with the module.
// A form of the list that the package lacks, or a form that the list does not give, fails the test.
// Usage: node wasm/tests/number_forms.mjs target/wasm/ricemath_graph_invariants_wasm.wasm
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { load } from '../js/graph-invariants.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const rows = (await readFile(`${root}docs/number-forms.tsv`, 'utf8')).trim().split('\n').map(l => l.split('\t'));
const head = /** @type {string[]} */ (rows.shift());
const cell = (/** @type {string[]} */ row, /** @type {string} */ name) => row[head.indexOf(name)];
const camel = (/** @type {string} */ name) => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const m = /** @type {Record<string, any>} */ (/** @type {unknown} */ (await load(await WebAssembly.compile(await readFile(process.argv[2])))));

for (const row of rows) {
  const name = camel(/** @type {string} */ (cell(row, 'function')));
  assert(m.functionNames.includes(cell(row, 'function')), `${name}: the plain function exists`);
  const has = (/** @type {string} */ form) => cell(row, form) !== '-';
  assert.equal(typeof m.f32[name] === 'function', has('f32'), `${name}: form f32 differs from the list`);
  for (const [form, suffix] of [['ratio', 'Ratio'], ['integer', 'Integer'], ['uncertain', 'Uncertain'], ['f64', 'F64']]) {
    assert.equal(typeof m[name + suffix] === 'function', has(/** @type {string} */ (form)),
      `${name}: form ${form} differs from the list; name a missing form on the page with a reason`);
  }
}
// The f32 object holds only forms of the list.
const listed = rows.filter(r => cell(r, 'f32') !== '-').map(r => camel(/** @type {string} */ (cell(r, 'function'))));
assert.deepEqual(Object.keys(m.f32).sort(), listed.sort());
// An f32 result holds values of single precision.
for (const v of m.f32.adjacencySpectrum(m.graphs.complete(5))) assert.equal(v, Math.fround(v));
console.log(`number forms: ${rows.length} rows ok`);
