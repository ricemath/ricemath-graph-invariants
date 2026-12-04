import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { dirname, join } from "node:path";
import type { Graph } from "../../wasm/js/graph-invariants.js";
import { GraphError, KIND, load } from "../../wasm/js/graph-invariants.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /initialized/);
});
const path = process.env.RICEMATH_GRAPH_INVARIANTS_WASM;
assert.ok(path, "RICEMATH_GRAPH_INVARIANTS_WASM must be set");
const module = await load(await readFile(path));
setEngine(module);
await test("four custom functions equal f64 wrapper coefficients exactly", (): void => {
  for (const g of [module.graphs.empty(0), module.graphs.path(4), module.graphs.complete(5)]) {
    for (const name of [
      "characteristic_polynomial",
      "laplacian_characteristic_polynomial",
      "signless_laplacian_characteristic_polynomial",
      "distance_characteristic_polynomial",
    ] as const) {
      const expected = module.f64[name](g).map((v: bigint): [number | string] => [
        v > BigInt(Number.MAX_SAFE_INTEGER) || v < BigInt(Number.MIN_SAFE_INTEGER)
          ? v.toString()
          : Number(v),
      ]);
      assert.deepEqual(functions[name](g), expected);
    }
  }
});
await test("errors map to Excel codes and retain input names", (): void => {
  assert.throws(
    (): unknown => functions.characteristic_polynomial({ n: 33, adjacency: new Uint32Array(32) }),
    /#NUM!.*g/,
  );
  assert.throws(
    (): unknown => functions.distance_characteristic_polynomial(module.graphs.empty(2)),
    /#NUM!/,
  );
  for (const kind of [KIND.INVALID_INPUT, KIND.NO_VALUE, KIND.PANIC]) {
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new GraphError(kind, "test", "g", "reason");
        }),
      kind === KIND.PANIC ? /#VALUE!.*g/ : /#NUM!.*g/,
    );
  }
  const original = new Error("original");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw original;
      }),
    (e: unknown): boolean => e === original,
  );
  setErrorFactory((code, message): Error => new Error(`${code}: custom: ${message}`));
  assert.throws(
    (): unknown =>
      call((): never => {
        throw new GraphError(1, "invalid", "g");
      }),
    /#NUM!: custom:.*g/,
  );
});

await test("all 34 added f64 functions reproduce native Rust words", async (): Promise<void> => {
  const results = process.env.RICEMATH_GRAPH_INVARIANTS_RESULTS;
  assert.ok(results, "RICEMATH_GRAPH_INVARIANTS_RESULTS must be set");
  const rows = (await readFile(join(dirname(results), "excel_results.tsv"), "utf8"))
    .trim()
    .split("\n");
  assert.equal(rows.pop(), "END 34");
  for (const row of rows) {
    const cells = row.split("\t");
    const name = cells[2];
    assert.ok(name);
    const args = (cells[4] ?? "").split(",").map(Number);
    const words = module.call(name, args);
    assert.equal(
      [...words].map((v: bigint): string => v.toString(16).padStart(16, "0")).join(","),
      cells[6],
    );
    const fn = module.f64[name as keyof typeof module.f64].bind(module.f64);
    const g = { n: args[0] ?? 0, adjacency: Uint32Array.from(args.slice(1, 33)) };
    const actual: unknown = (fn as (g: Graph | number, k?: number) => unknown)(
      args.length === 1 ? (args[0] ?? 0) : g,
      args[33],
    );
    assert.deepEqual(actual, decoded(name, words), name);
  }
});

function decoded(name: string, words: BigUint64Array): unknown {
  const integer = (lo: bigint, hi: bigint): bigint => lo + (hi << 64n);
  if (name.endsWith("_polynomial"))
    return Array.from({ length: Number(words[0]) + 1 }, (_, i): bigint =>
      BigInt.asIntN(128, integer(words[1 + 2 * i] ?? 0n, words[2 + 2 * i] ?? 0n)),
    );
  if (name === "line_graph")
    return { n: Number(words[0]), adjacency: Uint32Array.from(words.slice(1), Number) };
  if (name === "maximum_matching")
    return Array.from({ length: Number(words[0]) }, (_, i): number[] => [
      Number(words[1 + 2 * i]),
      Number(words[2 + 2 * i]),
    ]);
  if (name === "is_bipartite") return words[0] !== 0n;
  if (name.endsWith("_count") || (name.endsWith("_index") && name !== "chromatic_index"))
    return words.length === 2 ? integer(words[0] ?? 0n, words[1] ?? 0n) : words[0];
  return Number(words[0]);
}
