import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/graph-invariants.js";
import type { Graph, Tutte } from "../../wasm/js/graph-invariants.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { integer } from "./lib/fixtures.ts";
const path = process.env.RICEMATH_GRAPH_INVARIANTS_WASM;
assert.ok(path);
const module = await load(readFileSync(path));
setEngine(module);
const names = [
  "matching_polynomial",
  "perfect_matching_count",
  "matching_number",
  "maximum_matching",
  "hosoya_index",
  "edge_cover_number",
  "component_count",
  "diameter",
  "radius",
  "wiener_index",
  "girth",
  "triangle_count",
  "eccentricity",
  "center",
  "periphery",
  "is_bipartite",
  "odd_girth",
  "hyper_wiener_index",
  "degree_distance",
  "gutman_index",
  "adjacency_spectrum",
  "laplacian_spectrum",
  "signless_laplacian_spectrum",
  "normalized_laplacian_spectrum",
  "spanning_tree_count",
  "tutte_polynomial",
  "flow_polynomial",
  "reliability_polynomial",
] as const;
type Custom = (g: Graph, v?: number) => unknown;
const bindings = functions as Record<string, Custom>;
function excel(value: unknown): unknown {
  if (typeof value === "bigint") return integer(value);
  if (value instanceof Float64Array) return Array.from(value, (v) => [v]);
  if (Array.isArray(value))
    return value.map((v: bigint | number[]) => (typeof v === "bigint" ? [integer(v)] : v));
  if (value && typeof value === "object" && "xDegree" in value) {
    const t = value as Tutte;
    return [[t.xDegree, t.yDegree, ...t.coefficients.flat().map(integer)]];
  }
  return value;
}
for (const name of names)
  await test(`${name} equals f64 wrapper bits on two valid graphs`, (): void => {
    const fn = bindings[name];
    assert.ok(fn, `missing custom function ${name}`);
    for (const g of [module.graphs.cycle(3), module.graphs.cycle(5)]) {
      const want = excel((module.f64[name] as Custom)(g, 0));
      assert.deepEqual(fn(g, 0), want, name);
    }
  });
await test("each part 3 module maps an invalid graph to its Excel error", (): void => {
  const bad = { n: 33, adjacency: new Uint32Array(32) };
  for (const name of [
    "matching_polynomial",
    "diameter",
    "adjacency_spectrum",
    "spanning_tree_count",
    "tutte_polynomial",
  ]) {
    const fn = bindings[name];
    assert.ok(fn, `missing custom function ${name}`);
    assert.throws(() => fn(bad), /#NUM!.*g/);
  }
});
await test("empty outputs, exact large integers and domain errors", (): void => {
  for (const name of names.filter((s) => /_spectrum$|^maximum_matching$/.test(s))) {
    const fn = bindings[name];
    assert.ok(fn);
    assert.deepEqual(fn(module.graphs.empty(0)), []);
  }
  const tree = bindings.spanning_tree_count;
  assert.ok(tree);
  assert.equal(
    tree(module.graphs.complete(18)),
    String(module.f64.spanning_tree_count(module.graphs.complete(18))),
  );
  for (const [name, g] of [
    ["edge_cover_number", module.graphs.empty(1)],
    ["diameter", module.graphs.empty(2)],
    ["odd_girth", module.graphs.path(3)],
    ["tutte_polynomial", module.graphs.complete(8)],
    ["spanning_tree_count", module.graphs.complete(32)],
  ] as const) {
    const fn = bindings[name];
    assert.ok(fn);
    assert.throws(() => fn(g), /#NUM!/);
  }
  const eccentricity = bindings.eccentricity;
  assert.ok(eccentricity);
  for (const v of [NaN, Infinity, -1, 0.5, 3, 4294967296])
    assert.throws(() => eccentricity(module.graphs.path(3), v), /#NUM!.*v/);
});
