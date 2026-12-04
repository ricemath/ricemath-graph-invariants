import { GraphError, KIND } from "../../wasm/js/graph-invariants.js";
import type { GraphInvariants } from "../../wasm/js/graph-invariants.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;
let current: GraphInvariants | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: GraphInvariants): void {
  current = value;
}
export function engine(): GraphInvariants {
  if (!current) throw new Error("Graph engine is not initialized");
  return current;
}
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof GraphError)) throw error;
    const code =
      error.kind === KIND.INVALID_INPUT || error.kind === KIND.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(
      code,
      [error.field, error.reason || error.kindName].filter(Boolean).join(": "),
    );
  }
}
export function coefficients(values: bigint[]): (number | string)[][] {
  return values.map((value): [number | string] => [
    value > BigInt(Number.MAX_SAFE_INTEGER) || value < BigInt(Number.MIN_SAFE_INTEGER)
      ? value.toString()
      : Number(value),
  ]);
}
