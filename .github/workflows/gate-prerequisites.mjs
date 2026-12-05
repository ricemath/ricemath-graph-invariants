import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";

const gate = readFileSync(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const tools =
  "c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc".split(
    " ",
  );
const targets = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];

function sandbox(run) {
  const dir = mkdtempSync(join(tmpdir(), "gate-prerequisites-"));
  try {
    mkdirSync(join(dir, "tools"));
    mkdirSync(join(dir, "bin"));
    mkdirSync(join(dir, ".github/workflows"), { recursive: true });
    return run(dir);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function invoke(dir, source, systemTools = false) {
  writeFileSync(join(dir, "tools/gate.sh"), source);
  return spawnSync("/bin/bash", ["tools/gate.sh"], {
    cwd: dir,
    env: {
      HOME: dir,
      PATH: systemTools ? process.env.PATH : join(dir, "bin"),
      RICEMATH_JS_TOOLS: join(dir, "js"),
    },
    encoding: "utf8",
    timeout: 1000,
  });
}

function prerequisites({
  missingTool,
  missingTarget,
  rustupFails,
  module,
  component,
  package: missingPackage,
  ready = false,
} = {}) {
  return sandbox((dir) => {
    for (const pkg of ["@types/node", "typescript-eslint"]) {
      if (pkg !== missingPackage) mkdirSync(join(dir, "js/node_modules", pkg), { recursive: true });
    }
    for (const tool of [...tools, "eslint", "prettier", "dirname"]) {
      if (tool === missingTool) continue;
      let body = "exit 0";
      if (tool === "dirname") body = "printf 'tools\\n'";
      if (tool === "cargo") body = "echo 'unexpected cargo invocation' >&2; exit 73";
      if (
        tool === "cargo" &&
        (ready || component || missingPackage || ["eslint", "prettier"].includes(missingTool))
      ) {
        body = `if [[ "$2" == --version ]]; then
  [[ "$1" != '${component === "rustfmt" ? "fmt" : component}' ]]; exit
fi
echo 'unexpected cargo invocation' >&2; exit 73`;
      }
      if (tool === "rustup")
        body = rustupFails
          ? "exit 9"
          : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(" ")}`;
      if (
        (tool === "perl" && module === "Test2::V0") ||
        (tool === "python3" && module === "pytest")
      )
        body = "exit 1";
      writeFileSync(join(dir, "bin", tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    return invoke(dir, gate);
  });
}

function rejected(result, message) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(
    result.stdout + result.stderr,
    /SKIPPED|GATE GREEN|unexpected cargo invocation/,
  );
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, () => {
    rejected(prerequisites({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`missing target ${target} fails before cargo`, () => {
    rejected(
      prerequisites({ missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`,
    );
  });
}
test("rustup failure is reported", () => {
  rejected(prerequisites({ rustupFails: true }), "cannot list installed Rust targets");
});
for (const module of ["Test2::V0", "pytest"]) {
  test(`missing module ${module} is reported`, () => {
    rejected(
      prerequisites({ module }),
      `required ${module === "pytest" ? "Python" : "Perl"} module ${module} is missing`,
    );
  });
}
for (const component of ["rustfmt", "clippy"]) {
  test(`missing Rust component ${component} is reported`, () => {
    rejected(prerequisites({ component }), `required Rust component ${component} is not installed`);
  });
}
for (const tool of ["eslint", "prettier"]) {
  test(`missing Office.js tool ${tool} is reported`, () => {
    rejected(prerequisites({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
for (const pkg of ["@types/node", "typescript-eslint"]) {
  test(`missing Office.js package ${pkg} is reported`, () => {
    rejected(
      prerequisites({ package: pkg }),
      `required JavaScript package ${pkg} is not installed`,
    );
  });
}
test("all prerequisites present reaches the first cargo build check", () => {
  const result = prerequisites({ ready: true });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(result.stdout + result.stderr, /gate: ERROR:|SKIPPED|GATE GREEN/);
});

for (const [name, content, status] of [
  ["no workflows", null, 0],
  ["unpinned action", "    uses: actions/checkout@v4", 1],
  ["pinned action", `    uses: actions/checkout@${"a".repeat(40)} # v4`, 0],
  ["missing tag", `    uses: actions/checkout@${"a".repeat(40)}`, 1],
  ["short hash", `    uses: actions/checkout@${"a".repeat(39)} # v4`, 1],
  ["step action", `  - uses: actions/checkout@${"B".repeat(40)} # v4`, 0],
  ["action subpath", `    uses: owner/repo/path/action@${"a".repeat(40)} # v1`, 0],
  ["nonhex hash", `    uses: owner/repo@${"z".repeat(40)} # v1`, 1],
]) {
  test(`workflow pins: ${name}`, () =>
    sandbox((dir) => {
      if (content !== null) writeFileSync(join(dir, ".github/workflows/ci.yml"), `${content}\n`);
      const start = gate.indexOf('step "workflow actions are pinned by full commit hash"');
      assert.ok(start >= 0, "workflow pin gate step exists");
      const end = gate.indexOf("\nstep ", start + 1);
      const result = invoke(
        dir,
        'set -euo pipefail\nstep() { :; }\nfail() { echo "$*" >&2; exit 1; }\n' +
          gate.slice(start, end < 0 ? undefined : end),
      );
      assert.equal(result.error, undefined);
      assert.equal(result.status, status, result.stdout + result.stderr);
    }));
}

test("only repository-file skips remain", () => {
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|xll_ready|CGO_ENABLED=0 go test/);
  for (const line of gate.split("\n").filter((line) => line.includes("SKIPPED:"))) {
    assert.match(
      line,
      /SKIPPED: (?:no C files|excel\/(?:manifest\.xml|tools\/addin\.mjs) is not present)/,
    );
  }
});

const citation = readFileSync(new URL("../../CITATION.cff", import.meta.url), "utf8");

for (const changed of [
  null,
  "CITATION.cff",
  ".zenodo.json",
  "publication_date",
  "creator orcid",
  "citation orcid",
  "date-released",
  "title",
  "license",
  "cff-version",
  "empty owner fields",
]) {
  const passes = changed === null || changed === "empty owner fields";
  test(`release files: ${changed ?? "real files"} ${passes ? "pass" : "fails"}`, () =>
    sandbox((dir) => {
      const zenodo = readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8");
      writeFileSync(
        join(dir, "CITATION.cff"),
        citation.replace(
          "cff-version: 1.2.0",
          `cff-version: ${changed === "cff-version" ? "1.1.0" : "1.2.0"}`,
        ) +
          (changed === "CITATION.cff" ? '\ndoi: "10.1234/example"\n' : "") +
          (changed === "citation orcid" ? '\n    orcid: "filled"\n' : "") +
          (changed === "date-released" ? '\ndate-released: "filled"\n' : "") +
          (changed === "empty owner fields" ? '\norcid: ""\ndoi: ""\ndate-released: ""\n' : ""),
      );
      const metadata = JSON.parse(zenodo);
      if (changed === ".zenodo.json") metadata.doi = "10.1234/example";
      if (changed === "publication_date") metadata.publication_date = "filled";
      if (changed === "creator orcid") metadata.creators.push({ name: "Example", orcid: "filled" });
      if (changed === "title") metadata.title = "different";
      if (changed === "license") metadata.license = "different";
      writeFileSync(join(dir, ".zenodo.json"), JSON.stringify(metadata));
      const start = gate.indexOf('step "release files: CITATION.cff and .zenodo.json"');
      assert.ok(start >= 0, "release file gate step exists");
      const end = gate.indexOf("\nstep ", start + 1);
      const result = invoke(
        dir,
        "set -euo pipefail\nstep() { :; }\n" + gate.slice(start, end < 0 ? undefined : end),
        true,
      );
      assert.equal(result.error, undefined);
      assert.equal(result.status, passes ? 0 : 1, result.stdout + result.stderr);
      if (!passes) assert.match(result.stderr, /release files:/);
    }));
}

test("CI runs setup, prerequisite tests and offline gate on pushes and pull requests", () => {
  const workflow = readFileSync(new URL("ci.yml", import.meta.url), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^jobs:\n  gate:\n    runs-on: ubuntu-24\.04$/m);
  assert.match(
    workflow,
    /run: bash \.github\/workflows\/gate-setup\.sh\n\s+- run: node --test \.github\/workflows\/gate-prerequisites\.mjs\n\s+- run: nice -n 10 tools\/gate\.sh/,
  );
  const actions = workflow.split("\n").filter((line) => line.includes("uses:"));
  assert.equal(actions.length, 3);
  for (const action of actions) assert.match(action, /@[a-f0-9]{40} # v\d+\.\d+\.\d+$/);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
});
