// Given the generated extension rows, when each generic f64 entry of the wasm module runs,
// then the value equals the oracle column `o` and each error matches the error column.
import assert from 'node:assert/strict';
import { readFile, readdir } from 'node:fs/promises';
import { GraphError, load } from '../js/graph-invariants.js';

const data = new URL('../../tests/data/', import.meta.url);

/** Parses `n:a-b,c-d` into a graph through the module builder. */
function graphOf(m, text) {
  const [n, list] = text.split(':');
  const edges = list.split(',').filter(s => s !== '' && s !== '-').map(s => s.split('-').map(Number));
  return m.graphs.fromEdges(Number(n), edges);
}

/** Writes a result in the text form of the oracle column. */
function textOf(value) {
  if (typeof value === 'bigint' || typeof value === 'number') return String(value);
  if (typeof value === 'boolean') return value ? '1' : '0';
  if (Array.isArray(value)) return value.map(v => (Array.isArray(v) ? v.join('-') : String(v))).join(',');
  if (value && typeof value === 'object' && 'adjacency' in value) {
    const edges = [];
    for (let a = 0; a < value.n; a++) for (let b = a + 1; b < value.n; b++) if ((value.adjacency[a] >>> b) & 1) edges.push(`${a}-${b}`);
    return `${value.n}:${edges.join(',')}`;
  }
  return JSON.stringify(value);
}

try {
  const m = await load(await WebAssembly.compile(await readFile(process.argv[2])));
  const differences = [], seen = new Set();
  let rows = 0, errors = 0;
  const files = (await readdir(data)).filter(f => f.endsWith('.tsv') && f !== 'plain_api.tsv').sort();
  for (const file of files) {
    for (const line of (await readFile(new URL(file, data), 'utf8')).split('\n')) {
      if (line === '' || line.startsWith('#')) continue;
      const [name, id, graph, ints, error, o] = line.split('\t');
      const entry = m.f64[name];
      if (typeof entry !== 'function') { differences.push(`${file} ${name}: no generic entry`); continue; }
      const int = ints === '-' ? [] : ints.split(';').map(Number);
      const familyRow = /^(?:unlabeled|labeled)_/.test(name);
      try {
        const args = familyRow ? [int[0]] : [graphOf(m, graph), ...int];
        if (error === '-') {
          const actual = textOf(entry(...args));
          if (name === 'maximum_matching') {
            // The oracle column holds the matching size; the module returns the pairs.
            assert.equal(String(entry(...args).length), o.includes('-') ? String(o.split(',').length) : o, 'matching size');
          } else {
            assert.equal(actual, o, 'value');
          }
        } else {
          errors++;
          assert.throws(() => entry(...args), e => {
            assert(e instanceof GraphError, `not a GraphError: ${e}`);
            if (error === 'NoValue') assert.equal(e.code, 2, 'NoValue code');
            else if (error.startsWith('InvalidInput:')) {
              assert.equal(e.code & 0xff, 1, 'InvalidInput kind');
              assert.equal(e.field, error.slice(13), 'field');
            } else assert.equal(e.code & 0xff, 5, 'other kind');
            return true;
          });
        }
      } catch (e) { differences.push(`${file} ${name} ${id}: ${e.message}`); }
      rows++; seen.add(name);
    }
  }
  if (seen.size !== 34) differences.push(`function count ${seen.size}, expected 34`);
  if (errors === 0) differences.push('no error rows');
  if (differences.length) {
    for (const d of differences.slice(0, 30)) console.error(d);
    throw new Error(`${differences.length} oracle differences`);
  }
  console.log(`wasm oracle replay: ${rows} extension rows, ${errors} error rows, ${seen.size} functions`);
} catch (error) {
  console.error(`wasm oracle replay failed: ${error.message}`);
  process.exitCode = 1;
}
