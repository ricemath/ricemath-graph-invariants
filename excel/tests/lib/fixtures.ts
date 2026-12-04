import { readFileSync } from "node:fs";

export function table(path: string | URL): string[][] {
  return readFileSync(path, "utf8")
    .split(/\r?\n/)
    .filter((s) => s && !s.startsWith("#"))
    .map((s) => s.split("\t"));
}

export function words(text: string): bigint[] {
  return text === "-" ? [] : text.split(",").map((s) => BigInt(`0x${s}`));
}

export function float(word: bigint): number {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, word);
  return view.getFloat64(0);
}

export function integer(value: bigint): number | string {
  return value > BigInt(Number.MAX_SAFE_INTEGER) || value < BigInt(Number.MIN_SAFE_INTEGER)
    ? String(value)
    : Number(value);
}

export function expected(name: string, values: bigint[]): unknown {
  if (name.endsWith("_spectrum")) return values.map((v) => [float(v)]);
  if (name.endsWith("_polynomial"))
    return Array.from({ length: Number(values[0]) + 1 }, (_, i) => [
      integer(BigInt.asIntN(128, (values[1 + i * 2] ?? 0n) + ((values[2 + i * 2] ?? 0n) << 64n))),
    ]);
  if (name === "line_graph") return [values.map(Number)];
  return values.length === 2
    ? integer((values[0] ?? 0n) + ((values[1] ?? 0n) << 64n))
    : Number(values[0]);
}
