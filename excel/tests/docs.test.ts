import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { display } from "../examples/example.ts";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const exampleUrl = new URL("../examples/example.ts", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string): string {
  const section = document.split(marker)[1];
  assert.ok(section, "missing example output marker");
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)```").exec(section);
  assert.ok(match, `missing ${language} block after marker`);
  return match[1] ?? "";
}

function compareOutput(document: string, actual: string): void {
  const expected = block(document, "text").split("\n");
  const lines = actual.split("\n");
  for (let i = 0; i < Math.max(expected.length, lines.length); i++) {
    assert.equal(lines[i], expected[i], `example output line ${String(i + 1)}`);
  }
}

await test("Given the document, when the example runs, then every output line and source match", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const wasm = process.env.RICEMATH_GRAPH_INVARIANTS_WASM;
  assert.ok(wasm, "RICEMATH_GRAPH_INVARIANTS_WASM must be set");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", fileURLToPath(exampleUrl), wasm],
    {
      encoding: "utf8",
      timeout: 10_000,
    },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
  assert.equal(block(document, "ts"), readFileSync(exampleUrl, "utf8"));
});

await test("Given a changed output line, when compared, then the failure names that line", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const output = block(document, "text");
  const lines = output.trimEnd().split("\n");
  for (const [index, line] of lines.entries()) {
    const changed = lines.map((value: string, i: number): string =>
      i === index ? `${value} changed` : value,
    );
    const altered = document.replace(output, changed.join("\n") + "\n");
    assert.throws(
      (): void => {
        compareOutput(altered, output);
      },
      new RegExp(`example output line ${String(index + 1)}\\b`),
      line,
    );
  }
});

await test("Given metadata, when the document is read, then all IDs and required sections exist", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) assert.ok(document.includes(`GRAPHINV.${id}(`), id);
  for (const section of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Technical notes",
    "Example",
  ])
    assert.ok(document.includes(`## ${section}\n`), section);
  assert.ok(document.includes("### Lint and tests\n"));
  assert.ok(!document.includes("TO" + "DO"));
});

await test("Given numeric and exact text cells, when formatted, then precision and text are preserved", (): void => {
  assert.equal(display(1.23456789012345), "1.23456789012");
  assert.equal(display([[1], [2]]), "1; 2");
  assert.equal(display("12345678901234567890"), "12345678901234567890");
});
