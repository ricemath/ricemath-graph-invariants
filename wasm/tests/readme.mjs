// README test: run wasm/build-npm.sh first. Runs the first "Example (Node)" block of wasm/js/README.md on the
// built package and compares its output with the comments; checks section order, links and the old name.
// Usage: node --test wasm/tests/readme.mjs
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { test } from 'node:test';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm', 'js');
const readme = await readFile(join(js, 'README.md'), 'utf8');
const oldName = 'ricemath-graph-invariants-rust';

const sections = ['# @ricemath/graph-invariants, for JavaScript and TypeScript', '## Install', '## Quick start',
  '## Functions', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];

/** The lines of a text that name the old repository, as "line N: text". */
function oldNameLines(text) {
  return text.split('\n').flatMap((l, i) => (l.includes(oldName) ? [`line ${i + 1}: ${l}`] : []));
}

/** The first js code block after the "## Example (Node)" heading. */
function nodeExample(text) {
  const at = text.indexOf('\n## Example (Node)\n');
  assert(at >= 0, 'README has "## Example (Node)"');
  const m = /```js\n([\s\S]*?)```/.exec(text.slice(at));
  assert(m, 'the Node example has a js block');
  return m[1];
}

test('first Node example runs on the built package and prints the commented output', async () => {
  assert(existsSync(join(js, 'ricemath_graph_invariants_wasm.wasm')), 'run wasm/build-npm.sh first');
  const code = nodeExample(readme);
  const want = [...code.matchAll(/console\.log\(.*\);\s*\/\/ (.*)$/gm)].map(x => x[1].trim());
  assert(want.length >= 2, 'the example has at least two expected outputs');
  const entry = pathToFileURL(join(js, 'graph-invariants.js')).href;
  const tmp = await mkdtemp(join(tmpdir(), 'graphinv-readme-'));
  try {
    const file = join(tmp, 'example.mjs');
    await writeFile(file, code.replace("'@ricemath/graph-invariants'", JSON.stringify(entry)));
    const out = execFileSync(process.execPath, [file], { encoding: 'utf8' }).trim().split('\n');
    assert.deepEqual(out, want);
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});

test('sections are in the order of the row', () => {
  const lines = readme.split('\n');
  let last = -1;
  for (const s of sections) {
    const at = lines.indexOf(s);
    assert(at > last, `section "${s}" is missing or out of order`);
    last = at;
  }
});

test('every link starts with https://', () => {
  const links = [...readme.matchAll(/\]\(([^)\s]+)\)/g)].map(x => x[1]);
  links.push(...[...readme.matchAll(/(?:href|src)="([^"]+)"/g)].map(x => x[1]));
  for (const l of links) assert(l.startsWith('https://'), `link "${l}" does not start with https://`);
  assert(readme.includes('https://github.com/ricemath/ricemath-graph-invariants/blob/HEAD/docs/wasm.md'));
});

test('no line names the old repository', () => {
  const hits = oldNameLines(readme);
  assert.deepEqual(hits, [], `README names ${oldName}: ${hits.join('; ')}`);
});

test('the check finds and names a line with the old repository', () => {
  const hits = oldNameLines(`a\nsee https://x/${oldName}\n`);
  assert.equal(hits.length, 1);
  assert(hits[0].startsWith('line 2:'));
});
