import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import { GraphError, load } from '../js/graph-invariants.js';

try {
  const module = await WebAssembly.compile(await readFile(process.argv[2]));
  assert.deepEqual(WebAssembly.Module.imports(module), [], 'module imports');
  const m = await load(module), e = m.exports;
  const differences = [], seen = new Set(), counts = { int: 0, f64: 0, f32: 0 };
  let rows = 0, end;
  for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
    if (line.startsWith('END ')) { assert.equal(end, undefined, 'duplicate END'); end = Number(line.slice(4)); continue; }
    assert.equal(end, undefined, 'row after END');
    const [tag, type, name, id, argumentsText, codeText, resultText, field] = line.split('\t');
    assert.equal(tag, 'R', `invalid row ${line}`);
    assert(Object.hasOwn(counts, type), `invalid row type ${type}`);
    const args = argumentsText === '-' ? [] : argumentsText.split(',').map(Number);
    const number = m.functionNames.indexOf(name);
    assert(number >= 11 && number <= 37, `unknown fixture function ${name}`);
    const address = e.rm_graphinv_wasm_args(args.length);
    new Uint32Array(e.memory.buffer, address, args.length).set(args);
    const code = type === 'f32' ? e.rm_graphinv_wasm_call_f32(number) : e.rm_graphinv_wasm_call(number);
    try {
      assert.equal(code, Number(codeText), 'status');
      if (code === 0) {
        const want = resultText === '-' ? [] : resultText.split(',').map(v => BigInt(`0x${v}`));
        const words = new BigUint64Array(e.memory.buffer, e.rm_graphinv_wasm_result_ptr(), e.rm_graphinv_wasm_result_len());
        assert.deepEqual([...words], want, 'result count/words');
      } else {
        const bytes = new Uint8Array(e.memory.buffer, e.rm_graphinv_wasm_detail_ptr() + 48, 32);
        const zero = bytes.indexOf(0);
        const actual = new TextDecoder().decode(zero < 0 ? bytes : bytes.subarray(0, zero));
        assert.equal(actual, field === '-' ? '' : field, 'detail field');
      }
    } catch (error) { differences.push(`${type} ${name} ${id}: ${error.message}`); }
    counts[type]++; rows++; seen.add(name);
  }
  for (const name of m.functionNames.slice(11, 38)) if (!seen.has(name)) differences.push(`missing function ${name}`);
  if (rows !== end || rows !== 1327) differences.push(`row count ${rows}, END ${end}, expected 1327`);
  if (differences.length) {
    for (const difference of differences.slice(0, 20)) console.error(difference);
    throw new Error(`${differences.length} replay differences`);
  }
  let checks = 0;
  const equal = (actual, expected, label) => { assert.deepEqual(actual, expected, label); checks++; };
  const bigint = words => words.reduce((v, word, i) => v + (word << BigInt(64 * i)), 0n);
  for (const g of [m.graphs.petersen(), m.graphs.grid(3, 4), m.graphs.fromEdges(5, [[0,1],[1,2],[2,3],[3,4],[4,0]])]) {
    const args = [g.n, ...g.adjacency];
    equal(m.spanningTreeCount(g), bigint(m.call('spanning_tree_count', args)), 'spanningTreeCount');
    const poly = m.call('chromatic_polynomial', args);
    equal(m.chromaticPolynomial(g), Array.from({ length: Number(poly[0]) + 1 }, (_, i) =>
      BigInt.asIntN(128, poly[1 + 2*i] + (poly[2 + 2*i] << 64n))), 'chromaticPolynomial');
    const tutte = m.call('tutte_polynomial', args), xDegree = Number(tutte[0]), yDegree = Number(tutte[1]);
    equal(m.tuttePolynomial(g), { xDegree, yDegree, coefficients: Array.from({ length: xDegree + 1 }, (_, i) =>
      [...tutte.slice(2 + i*(yDegree+1), 2 + (i+1)*(yDegree+1))]) }, 'tuttePolynomial');
    equal(m.girth(g), Number(m.call('girth', args)[0]), 'girth');
    for (const [api, member, name, single] of [[m, 'adjacencySpectrum', 'adjacency_spectrum', false], [m.f32, 'laplacianSpectrum', 'laplacian_spectrum', true]]) {
      const actual = api[member](g), words = m.call(name, [...args, 32], single);
      equal([...new BigUint64Array(actual.buffer, actual.byteOffset, actual.length)], [...words], member);
    }
  }
  equal(m.spanningTreeCount(m.graphs.petersen()), 2000n, 'Petersen tree count');
  equal(m.labeledGraphCount(16), 2n ** 120n, 'high integer word');
  assert.throws(() => m.diameter(m.graphs.empty(0)), error => error instanceof GraphError && error.code === 2); checks++;
  assert.throws(() => m.labeledGraphCount(17), error => error instanceof GraphError && error.code === 257 && error.field === 'n'); checks++;
  const cargo = await readFile(new URL('../../Cargo.toml', import.meta.url), 'utf8');
  equal(m.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)[1], 'core version');
  console.log(`wasm replay: ${rows} fixture rows with equal words (int ${counts.int}, f64 ${counts.f64}, f32 ${counts.f32}), ${checks} wrapper checks`);
} catch (error) {
  console.error(`wasm replay failed: ${error.message}`);
  process.exitCode = 1;
}
