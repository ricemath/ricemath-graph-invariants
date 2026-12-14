// README test: run wasm/build-npm.sh first. Runs the Node block of "Quick start", the error block and each
// function example of wasm/js/README.md on the built package and compares the output with the comments;
// checks section order, the parts of each function section, links and the old name.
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

/** The first js code block after the "## Quick start" heading. */
function nodeExample(text) {
  const at = text.indexOf('\n## Quick start\n');
  assert(at >= 0, 'README has "## Quick start"');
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
  for (const l of links) assert(l.startsWith('https://') || l.startsWith('#'), `link "${l}" is not absolute or a # link`);
  assert(readme.includes('https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/wasm.md'));
});

/** The example blocks that carry the marker, in page order, as { marker, code }. */
function marked() {
  return [...readme.matchAll(/<!-- (page-setup|page-example|page-error) -->\n```js\n([\s\S]*?)```/g)]
    .map(x => ({ marker: x[1], code: x[2] }));
}

/** Runs a script on the built package and returns its output lines. */
async function runScript(code) {
  const entry = pathToFileURL(join(js, 'graph-invariants.js')).href;
  const tmp = await mkdtemp(join(tmpdir(), 'graphinv-readme-'));
  try {
    const file = join(tmp, 'page.mjs');
    await writeFile(file, code.replace("'@ricemath/graph-invariants'", JSON.stringify(entry)));
    return execFileSync(process.execPath, [file], { encoding: 'utf8' }).trim().split('\n');
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
}

/** The expected output lines: the text after `// ` on each console.log line. */
const expected = code => [...code.matchAll(/console\.log\(.*\);\s*\/\/ (.*)$/gm)].map(x => x[1].trim());

test('every function section has an example, and each example prints the output shown', async () => {
  assert(existsSync(join(js, 'ricemath_graph_invariants_wasm.wasm')), 'run wasm/build-npm.sh first');
  const all = marked();
  const setup = all.find(b => b.marker === 'page-setup');
  const examples = all.filter(b => b.marker === 'page-example');
  assert(setup, 'the page has a setup block');
  const heads = [...readme.matchAll(/^### `(.+)`$/gm)].map(x => x[1]);
  const sectionsWithExample = readme.split(/^### /m).slice(1).filter(s => s.includes('- **Example:**'));
  assert.equal(sectionsWithExample.length, examples.length);
  assert(heads.length >= 28, 'a section for each function');
  for (const s of sectionsWithExample) {
    for (const label of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert(s.includes(`- **${label}:**`), `${s.split('\n')[0]} lacks ${label}`);
    }
  }
  const body = examples.map(b => `{\n${b.code}}\n`).join('');
  const script = `import { load } from '@ricemath/graph-invariants';\nconst m = await load();\n${setup.code}${body}`;
  const want = examples.flatMap(b => expected(b.code));
  assert.deepEqual(await runScript(script), want);
});

test('the error example prints the output shown', async () => {
  assert(existsSync(join(js, 'ricemath_graph_invariants_wasm.wasm')), 'run wasm/build-npm.sh first');
  const block = marked().find(b => b.marker === 'page-error');
  assert(block, 'the page has an error example');
  assert.deepEqual(await runScript(block.code), expected(block.code));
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
