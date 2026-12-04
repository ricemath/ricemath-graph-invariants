import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { test } from "node:test";
import { GraphError, load } from "../../wasm/js/graph-invariants.js";
import type { Graph } from "../../wasm/js/graph-invariants.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { expected, integer, table, words } from "./lib/fixtures.ts";

const results = process.env.RICEMATH_GRAPH_INVARIANTS_RESULTS;
assert.ok(results, "RICEMATH_GRAPH_INVARIANTS_RESULTS must be set");
const wasm = process.env.RICEMATH_GRAPH_INVARIANTS_WASM;
assert.ok(wasm, "RICEMATH_GRAPH_INVARIANTS_WASM must be set");
const module = await load(readFileSync(wasm));
setEngine(module);
type Custom = (g: Graph | number, k?: number) => unknown;
function bound(name: string): Custom | undefined {
  return (functions as Record<string, Custom>)[name];
}
function check(name: string, args: (Graph | number)[], want: unknown, error: boolean): void {
  const fn = bound(name);
  assert.ok(fn, `missing custom function ${name}`);
  const invoke = (): unknown => fn(args[0] ?? 0, args[1] as number | undefined);
  if (error) assert.throws(invoke, /#NUM!/);
  else assert.deepEqual(invoke(), want, name);
}
await test("native R rows replay through every bound custom function", (): void => {
  let replayed = 0,
    unbound = 0,
    single = 0;
  const rows = table(results);
  assert.equal(rows.at(-1)?.[0], `END ${rows.length - 1}`);
  for (const [tag, type, name, , text, code, value] of rows.slice(0, -1)) {
    assert.equal(tag, "R");
    assert.ok(name && text && code && value);
    if (type === "f32") {
      single++;
      continue;
    }
    if (!bound(name)) {
      unbound++;
      continue;
    }
    const args = text === "-" ? [] : text.split(",").map(Number);
    const g = { n: args[0] ?? 0, adjacency: Uint32Array.from(args.slice(1, 33)) };
    check(
      name,
      args.length === 1 ? args : [g, args[33] ?? 0],
      expected(name, words(value)),
      code !== "0",
    );
    replayed++;
  }
  assert.ok(replayed > 0);
  console.log(`Excel replay: ${replayed} R rows; ${unbound} unbound; ${single} f32 excluded`);
});
await test("all exact and supplemental fixtures call their bound Excel functions", (): void => {
  let replayed = 0,
    unbound = 0;
  const root = new URL("../../tests/", import.meta.url);
  const files = [
    new URL("fixtures/exact.tsv", root),
    ...readdirSync(new URL("data/", root))
      .filter((s) => s.endsWith(".tsv"))
      .map((s) => new URL(`data/${s}`, root)),
  ];
  for (const file of files)
    for (const [name, , graph, ints, error, value] of table(file)) {
      if (name === "function") continue;
      assert.ok(name && graph && ints && error && value);
      if (!bound(name)) {
        unbound++;
        continue;
      }
      const [n, edges] = graph.split(":");
      const g =
        graph === "-"
          ? 0
          : module.graphs.fromEdges(
              Number(n),
              !edges || edges === "-"
                ? []
                : edges.split(",").map((s): [number, number] => {
                    const [a, b] = s.split("-").map(Number);
                    return [a ?? 0, b ?? 0];
                  }),
            );
      const args =
        ints === "-" ? [g] : graph === "-" ? ints.split(/[;,]/).map(Number) : [g, Number(ints)];
      const want =
        error !== "-"
          ? undefined
          : name === "line_graph"
            ? graphRow(value)
            : name.endsWith("_polynomial")
              ? value.split(/[;,]/).map((s) => [integer(BigInt(s))])
              : error === "-"
                ? integer(BigInt(value))
                : undefined;
      check(name, args, want, error !== "-");
      replayed++;
    }
  assert.equal(Object.keys(functions).length, 33);
  console.log(`Excel replay: ${replayed} exact/supplemental rows; ${unbound} unbound`);
});
function graphRow(value: string): number[][] {
  const [n, edges] = value.split(":");
  const g = module.graphs.fromEdges(
    Number(n),
    !edges || edges === "-"
      ? []
      : edges.split(",").map((s): [number, number] => {
          const [a, b] = s.split("-").map(Number);
          return [a ?? 0, b ?? 0];
        }),
  );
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
  assert.throws(() => module.f64.walk_count(module.graphs.path(2), 129), GraphError);
});
