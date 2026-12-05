import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/graph-invariants.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

export function display(value: unknown): string {
  if (typeof value === "number") return Number(value.toPrecision(12)).toString();
  if (Array.isArray(value)) return value.map(display).join("; ");
  return String(value);
}

function cell(formula: string, calculate: () => unknown): void {
  try {
    console.log(`${formula} | ${display(calculate())}`);
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

async function main(): Promise<void> {
  const path = process.argv[2];
  if (!path) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
  const module = await load(readFileSync(path));
  setEngine(module);
  const g = module.graphs.path(3);
  const empty = module.graphs.empty(0);
  const bad = { n: -1, adjacency: new Uint32Array(32) };
  console.log("Formula | Result (column spills separated by ;) / hover message");
  cell("=GRAPHINV.CHARACTERISTIC_POLYNOMIAL(g)", (): unknown =>
    functions.characteristic_polynomial(g),
  );
  cell("=GRAPHINV.ADJACENCY_SPECTRUM(g)", (): unknown => functions.adjacency_spectrum(g));
  cell("=GRAPHINV.SPANNING_TREE_COUNT(g)", (): unknown => functions.spanning_tree_count(g));
  cell("=GRAPHINV.CHROMATIC_NUMBER(g)", (): unknown => functions.chromatic_number(g));
  cell("=GRAPHINV.LABELED_TREE_COUNT(10)", (): unknown => functions.labeled_tree_count(10));
  cell("=GRAPHINV.DIAMETER(empty)", (): unknown => functions.diameter(empty));
  cell("=GRAPHINV.CHARACTERISTIC_POLYNOMIAL(bad)", (): unknown =>
    functions.characteristic_polynomial(bad),
  );
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main();
