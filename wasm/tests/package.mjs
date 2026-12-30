// npm package test: run wasm/build-npm.sh first. Packs wasm/js, installs the tarball offline into a
// temporary folder, and checks load() with no argument and load(bytes) against recorded fixture results.
// Usage: node --test wasm/tests/package.mjs [fixture_results.tsv]
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { test } from 'node:test';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm', 'js');
const pkg = JSON.parse(await readFile(join(js, 'package.json'), 'utf8'));
const wasmFile = 'ricemath_graph_invariants_wasm.wasm';

/** The first successful int row of the recorded fixture results (made by the fixture_results example). */
async function recordedRow() {
  const path = process.argv[2] && process.argv[2].endsWith('.tsv') ? process.argv[2]
    : join(root, 'target', 'wasm', 'fixture_results.tsv');
  const text = existsSync(path) ? await readFile(path, 'utf8')
    : execFileSync('cargo', ['run', '--offline', '--quiet', '-p', 'ricemath-graph-invariants-wasm', '--example', 'fixture_results'],
      { cwd: root, encoding: 'utf8', maxBuffer: 64 << 20 });
  for (const line of text.split('\n')) {
    const [tag, type, name, , argumentsText, codeText, resultText] = line.split('\t');
    if (tag === 'R' && type === 'int' && codeText === '0' && resultText !== '-') {
      return { name, args: argumentsText === '-' ? [] : argumentsText.split(',').map(Number),
        want: resultText.split(',').map(v => BigInt(`0x${v}`)) };
    }
  }
  throw new Error('no successful int row in the fixture results');
}

test('package.json is publishable', async () => {
  assert.equal(Object.hasOwn(pkg, 'private'), false, 'no "private" key');
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(pkg.version, /^version = "([^"]+)"/m.exec(cargo)?.[1], 'version of the root Cargo.toml');
  assert.equal(pkg.name, '@ricemath/graph-invariants');
  for (const f of ['graph-invariants.js', 'graph-invariants.d.ts', wasmFile, 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert(pkg.files.includes(f), `"files" names ${f}`);
  }
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
});

test('package.json names the repository of the root Cargo.toml', async () => {
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const repo = /^repository = "([^"]+)"/m.exec(cargo)?.[1];
  assert(repo, 'Cargo.toml has a repository field');
  assert.equal(pkg.repository?.url, `git+${repo}.git`, 'field "repository.url" must be "git+" + Cargo.toml repository + ".git"');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'field "repository.directory" must be "wasm/js"');
  assert(String(pkg.homepage ?? '').startsWith(repo), 'field "homepage" must start with the Cargo.toml repository');
  assert(String(pkg.bugs?.url ?? '').startsWith(repo), 'field "bugs.url" must start with the Cargo.toml repository');
  assert.equal(pkg.version, /^version = "([^"]+)"/m.exec(cargo)?.[1], 'field "version" must equal the Cargo.toml version');
});

test('no packed file names the old repository', async () => {
  const tmp = await mkdtemp(join(tmpdir(), 'graphinv-npm-old-'));
  try {
    const packed = JSON.parse(execFileSync('npm', ['pack', '--json', '--dry-run', '--pack-destination', tmp], { cwd: js, encoding: 'utf8' }));
    for (const f of packed[0].files.map((/** @type {{path: string}} */ f) => f.path)) {
      const text = await readFile(join(js, f), 'latin1').catch(() => '');
      assert(!text.includes('ricemath-graph-invariants-rust'), `file "${f}" names ricemath-graph-invariants-rust`);
    }
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});

test('npm pack tarball installs offline; load() and load(bytes) give the recorded result', async () => {
  for (const f of [wasmFile, 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert(existsSync(join(js, f)), `wasm/js/${f} missing: run wasm/build-npm.sh first`);
  }
  const tmp = await mkdtemp(join(tmpdir(), 'graphinv-npm-'));
  try {
    const packed = JSON.parse(execFileSync('npm', ['pack', '--json', '--pack-destination', tmp], { cwd: js, encoding: 'utf8' }));
    const listed = packed[0].files.map((/** @type {{path: string}} */ f) => f.path).sort();
    assert(listed.includes(wasmFile), 'tarball lists the .wasm file');
    for (const f of listed) assert(f === 'package.json' || pkg.files.includes(f), `${f} is outside the "files" list`);
    const tarball = join(tmp, packed[0].filename);
    const app = join(tmp, 'app');
    execFileSync('mkdir', [app]);
    await writeFile(join(app, 'package.json'), '{"name":"package-test","private":true,"type":"module"}\n');
    execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', tarball], { cwd: app, stdio: 'pipe' });
    for (const f of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
      const packaged = await readFile(join(app, 'node_modules', '@ricemath', 'graph-invariants', f));
      const source = await readFile(join(root, f));
      assert.deepEqual(packaged, source, `npm package ${f} matches the root file`);
    }
    const entry = createRequire(join(app, 'index.js')).resolve('@ricemath/graph-invariants');
    assert(entry.startsWith(join(app, 'node_modules')), `resolved from the install: ${entry}`);
    const { load, WASM_FILE } = await import(pathToFileURL(entry).href);
    assert.equal(WASM_FILE, wasmFile, 'WASM_FILE names the packaged module');
    const row = await recordedRow();
    const m = await load();
    assert.deepEqual([...m.call(row.name, row.args)], row.want, `${row.name} through load()`);
    const bytes = await readFile(join(app, 'node_modules', '@ricemath', 'graph-invariants', WASM_FILE));
    const m2 = await load(bytes);
    assert.deepEqual([...m2.call(row.name, row.args)], row.want, `${row.name} through load(bytes)`);
    assert.equal(m.version, m2.version);
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});
