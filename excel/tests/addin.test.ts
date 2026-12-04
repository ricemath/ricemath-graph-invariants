import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
const root = dirname(dirname(fileURLToPath(import.meta.url)));
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "graphinv-addin-"));
  cpSync(root, join(dir, "excel"), { recursive: true });
  return join(dir, "excel");
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(dir, "tools/addin.mjs"), ...args], {
    encoding: "utf8",
  });
}
function edit(dir: string, file: string, from: string, to: string): void {
  const path = join(dir, file);
  const before = readFileSync(path, "utf8");
  assert.ok(before.includes(from));
  writeFileSync(path, before.replace(from, to));
}
await test("Given JSDoc, metadata has 61 functions; changed parameter text names its function", (): void => {
  const dir = sandbox();
  assert.equal(run(dir, "functions-json", "--check").status, 0);
  const metadata: unknown = JSON.parse(readFileSync(join(dir, "generated/functions.json"), "utf8"));
  assert.ok(typeof metadata === "object" && metadata !== null && "functions" in metadata);
  assert.ok(Array.isArray(metadata.functions));
  assert.equal(metadata.functions.length, 61);
  edit(dir, "src/functions.ts", "@param g Dimensionless", "@param g Changed dimensionless");
  const result = run(dir, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /CHARACTERISTIC_POLYNOMIAL.*line/i);
});
await test("Given missing descriptions, generation rejects the named function", (): void => {
  for (const [from, to] of [
    ["Exact characteristic polynomial of the adjacency matrix.", ""],
    ["@param g Dimensionless simple undirected graph, 0 to 32 vertices.", "@param g"],
  ]) {
    assert.ok(from !== undefined && to !== undefined);
    const dir = sandbox();
    edit(dir, "src/functions.ts", from, to);
    const result = run(dir, "functions-json");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /CHARACTERISTIC_POLYNOMIAL/);
  }
});
await test("Given a manifest, validation rejects wrong namespace, missing resource and malformed XML", (): void => {
  assert.equal(run(root, "check-manifest").status, 0);
  for (const [from, to] of [
    ['DefaultValue="GRAPHINV"', 'DefaultValue="WRONG"'],
    ["/excel/src/functions.html", "/missing.html"],
    ["</OfficeApp>", "</Broken>"],
  ]) {
    assert.ok(from !== undefined && to !== undefined);
    const dir = sandbox();
    edit(dir, "manifest.xml", from, to);
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
await test("Given metadata, registration contains every id and no extras", (): void => {
  const source = readFileSync(join(root, "src/register.ts"), "utf8");
  const ids = [...source.matchAll(/^  ([A-Z_0-9]+):\s*functions\.([a-z_0-9]+),$/gm)].map(
    (m): string => {
      assert.equal(m[1]?.toLowerCase(), m[2]);
      return m[1] ?? "";
    },
  );
  const metadata = JSON.parse(readFileSync(join(root, "generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  assert.equal(new Set(ids).size, 61);
  assert.deepEqual(ids.sort(), metadata.functions.map((f): string => f.id).sort());
});
await test("Given tsc, build preserves imports and writes each manifest resource", (): void => {
  const out = mkdtempSync(join(tmpdir(), "graphinv-dist-"));
  const result = run(root, "build", out);
  assert.equal(result.status, 0, String(result.stderr));
  for (const file of [
    "excel/src/register.js",
    "excel/src/functions.js",
    "excel/src/engine.js",
    "wasm/js/graph-invariants.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "manifest.xml",
  ])
    assert.ok(readFileSync(join(out, file)).length > 0, file);
  assert.match(
    readFileSync(join(out, "excel/src/register.js"), "utf8"),
    /\.\.\/\.\.\/wasm\/js\/graph-invariants.js/,
  );
});
