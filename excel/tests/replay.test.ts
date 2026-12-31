import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { test } from "node:test";
import { dirname, join } from "node:path";
import { load } from "../../wasm/js/graph-invariants.js";
import type { Graph } from "../../wasm/js/graph-invariants.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { expected as basicExpected, integer, table, words } from "./lib/fixtures.ts";
const results = process.env.RICEMATH_GRAPH_INVARIANTS_RESULTS;
assert.ok(results, "RICEMATH_GRAPH_INVARIANTS_RESULTS must be set");
const wasm = process.env.RICEMATH_GRAPH_INVARIANTS_WASM;
assert.ok(wasm, "RICEMATH_GRAPH_INVARIANTS_WASM must be set");
const module = await load(readFileSync(wasm));
setEngine(module);
type Custom = (g: Graph | number, k?: number) => unknown;
const bindings = functions as Record<string, Custom>;
function coverage(available: Record<string, Custom>): void {
  const doc = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const name of Object.keys(module.f64)) {
    assert.equal(typeof available[name], "function", `missing custom function ${name}`);
    assert.equal(doc.split(`@customfunction ${name.toUpperCase()}\n`).length - 1, 1, name);
  }
}
await test("every f64 member has exactly one custom function", (): void => {
  coverage(bindings);
});
await test("coverage rejects a missing member and names it", (): void => {
  for (const name of Object.keys(module.f64)) {
    const available = Object.fromEntries(Object.entries(bindings).filter(([key]) => key !== name));
    assert.throws(
      () => {
        coverage(available);
      },
      new RegExp(`missing custom function ${name}`),
    );
  }
});
function expected(name: string, values: bigint[]): unknown {
  if (name === "tutte_polynomial") return [values.map(integer)];
  if (name === "maximum_matching")
    return Array.from({ length: Number(values[0]) }, (_, i) =>
      values.slice(1 + 2 * i, 3 + 2 * i).map(Number),
    );
  if (name === "is_bipartite") return values[0] !== 0n;
  return basicExpected(name, values);
}
function check(name: string, args: (Graph | number)[], want: unknown, error: boolean): void {
  const fn = bindings[name];
  assert.ok(fn, `missing custom function ${name}`);
  const invoke = (): unknown => fn(args[0] ?? 0, args[1] as number | undefined);
  if (error) assert.throws(invoke, /#NUM!/);
  else assert.deepEqual(invoke(), want, name);
}
await test("native R rows replay through every bound custom function", (): void => {
  let replayed = 0,
    single = 0;
  const rows = [results, join(dirname(results), "excel_results.tsv")].flatMap((file) => {
    const entries = table(file);
    assert.equal(entries.pop()?.[0], `END ${String(entries.length)}`);
    return entries;
  });
  for (const [tag, type, name, , text, code, value, field] of rows) {
    assert.equal(tag, "R");
    assert.ok(name && text && code && value);
    if (type === "f32") {
      single++;
      continue;
    }
    assert.ok(bindings[name], `missing custom function ${name}`);
    const args = text === "-" ? [] : text.split(",").map(Number);
    const g = { n: args[0] ?? 0, adjacency: Uint32Array.from(args.slice(1, 33)) };
    // Excel owns the output buffer; replay short-buffer errors at the ABI boundary.
    if (field === "out") {
      assert.throws(() => module.call(name, args), { code: Number(code) });
      args[33] = 32;
      check(name, [g], expected(name, [...module.call(name, args)]), false);
    } else
      check(
        name,
        args.length === 1 ? args : [g, args[33] ?? 0],
        expected(name, words(value)),
        code !== "0",
      );
    replayed++;
  }
  assert.equal(replayed + single, rows.length);
  console.log(`Excel replay: ${String(replayed)} R rows; ${String(single)} f32 excluded`);
});
function oracleFiles(names: string[]): string[] {
  // Rust call pins use a separate format and are checked by tests/plain_api.rs.
  return names.filter(
    (name) => name.endsWith(".tsv") && !name.startsWith("values") && name !== "plain_api.tsv",
  );
}
await test("oracle discovery excludes Rust call pins and retains other TSVs for validation", (): void => {
  assert.deepEqual(
    oracleFiles([
      "exact.tsv",
      "plain_api.tsv",
      "extensions.tsv",
      "malformed.tsv",
      "values.tsv",
      "values_f32.tsv",
      "MANIFEST",
    ]),
    ["exact.tsv", "extensions.tsv", "malformed.tsv"],
  );
});
await test("all exact and supplemental fixtures call their bound Excel functions", (): void => {
  let replayed = 0;
  const root = new URL("../../tests/", import.meta.url);
  const files = ["fixtures", "data"].flatMap((dir) =>
    oracleFiles(readdirSync(new URL(`${dir}/`, root))).map((s) => new URL(`${dir}/${s}`, root)),
  );
  for (const file of files)
    for (const [name, , graph, ints, error, value] of table(file)) {
      if (name === "function") continue;
      assert.ok(name && graph && ints && error && value);
      assert.ok(bindings[name], `missing custom function ${name}`);
      const g = graph === "-" ? 0 : parseGraph(graph);
      const args =
        ints === "-" ? [g] : graph === "-" ? ints.split(/[;,]/).map(Number) : [g, Number(ints)];
      const want =
        error !== "-"
          ? undefined
          : name === "line_graph"
            ? graphRow(value)
            : name === "maximum_matching"
              ? module.f64.maximum_matching(g as Graph)
              : name === "is_bipartite"
                ? value === "1"
                : name === "tutte_polynomial"
                  ? [value.split(";").map((s) => integer(BigInt(s)))]
                  : name.endsWith("_polynomial")
                    ? value.split(/[;,]/).map((s) => [integer(BigInt(s))])
                    : integer(BigInt(value));
      if (name === "maximum_matching" && error === "-")
        assert.equal((want as number[][]).length, Number(value));
      check(name, args, want, error !== "-");
      replayed++;
    }
  assert.equal(Object.keys(functions).length, Object.keys(module.f64).length);
  console.log(`Excel replay: ${String(replayed)} exact/supplemental rows`);
});
function parseGraph(value: string): Graph {
  const [n, edges] = value.split(":");
  return module.graphs.fromEdges(
    Number(n),
    !edges || edges === "-"
      ? []
      : edges.split(",").map((s): [number, number] => {
          const [a, b] = s.split("-").map(Number);
          return [a ?? 0, b ?? 0];
        }),
  );
}
function graphRow(value: string): number[][] {
  const g = parseGraph(value);
  return [[g.n, ...g.adjacency]];
}
await test("integer arguments reject nonfinite, fractional, negative and out-of-range input", (): void => {
  for (const name of Object.keys(functions).filter((s) =>
    /^(unlabeled|labeled|connected_labeled)_/.test(s),
  )) {
    for (const n of [NaN, Infinity, -1, 0.5, 4294967296]) check(name, [n], undefined, true);
  }
  for (const name of ["walk_count", "closed_walk_count", "proper_colouring_count"]) {
    for (const k of [NaN, Infinity, -1, 0.5, 4294967296])
      check(name, [module.graphs.empty(0), k], undefined, true);
  }
});
