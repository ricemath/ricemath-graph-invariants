import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as wrapper from '../js/graph-invariants.js';

try {
  const js = await readFile(new URL('../js/graph-invariants.js', import.meta.url), 'utf8');
  const ts = await readFile(new URL('../js/graph-invariants.d.ts', import.meta.url), 'utf8');
  const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
  const m = await wrapper.load(await readFile(process.argv[2]));
  const same = (a, b, label) => assert.deepEqual(a.sort(), b.sort(), label);
  assert(!/^export\s+(?:\{|default\b)/m.test(js), 'unsupported JavaScript export form');
  const exports = [...js.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)].map(v => v[1]);
  same(exports, Object.keys(wrapper), 'JavaScript export names');
  const declarations = [...ts.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
  same(exports, declarations.filter(v => !['interface', 'type'].includes(v[1])).map(v => v[2]), 'value declarations');
  let count = 0;
  for (const [name, object] of [['GraphInvariants', m], ['Graphs', m.graphs], ['Spectra', m.f32]]) {
    const body = ts.match(new RegExp(`^export interface ${name} \\{([^]*?)^\\}`, 'm'));
    assert(body, `missing interface ${name}`);
    const members = [...body[1].matchAll(/^\s+(?:readonly\s+)?([A-Za-z_$][\w$]*)\s*[:(]/gm)].map(v => v[1]);
    same(members, Object.keys(object), `${name} members`);
    count += members.length;
  }
  assert(!Object.hasOwn(pkg, 'private'), 'package is publishable (no "private" key)');
  assert.deepEqual(pkg.publishConfig, { access: 'public' }, 'package publishConfig');
  assert.equal(pkg.name, '@ricemath/graph-invariants', 'package name');
  assert.equal(pkg.type, 'module', 'package type');
  assert(!Object.hasOwn(pkg, 'dependencies'), 'package must have no dependencies');
  console.log(`types check: ${exports.length} exports, ${declarations.length} declarations, ${count} members match`);
} catch (error) {
  console.error(`types check failed: ${error.message}`);
  process.exitCode = 1;
}
