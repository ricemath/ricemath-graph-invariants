import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";

const gate = readFileSync(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const tools =
  "c++ cargo cc clang-tidy cobc cppcheck fpm g++ gcc gfortran go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 pyright R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc".split(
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

const gateDigest = "sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9";

test("CI gate job runs in the shared image by digest with a full checkout", () => {
  const workflow = readFileSync(new URL("ci.yml", import.meta.url), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(
    workflow,
    /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n/m,
  );
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(
    workflow,
    /^jobs:\n  gate:\n    runs-on: ubuntu-24\.04\n    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}\n    steps:\n/m,
  );
  assert.ok(workflow.includes(`image: ghcr.io/ricemath/ricemath-gate@${gateDigest}\n`));
  assert.doesNotMatch(workflow, /ricemath-gate:/);
  assert.match(
    workflow,
    /steps:\n      - uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0\n      - run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\n      - run: bash \.github\/workflows\/gate-setup\.sh\n      - run: node --test \.github\/workflows\/gate-prerequisites\.mjs\n      - run: nice -n 10 tools\/gate\.sh\n$/,
  );
  assert.doesNotMatch(workflow, /setup-node|setup-go|rustup|apt-get|dtolnay|sudo|pip|npm install/);
});

test("CI gate job without the digest or the full checkout is rejected", () => {
  const workflow = readFileSync(new URL("ci.yml", import.meta.url), "utf8");
  const tagged = workflow.replace(/@sha256:[a-f0-9]{64}/, ":latest");
  assert.notEqual(tagged, workflow);
  assert.equal(/image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}/.test(tagged), false);
  const shallow = workflow.replace("fetch-depth: 0", "fetch-depth: 1");
  assert.notEqual(shallow, workflow);
  assert.equal(/fetch-depth: 0\n/.test(shallow), false);
});

const packageStart = gate.indexOf('step "crates.io package: file list and size"');
const packageStep = gate.slice(packageStart, gate.indexOf("\nstep ", packageStart + 1));
const repoRoot = new URL("../../", import.meta.url).pathname;
const cargoPath = [process.env.HOME && join(process.env.HOME, ".cargo/bin"), process.env.PATH]
  .filter(Boolean)
  .join(":");

function packageGate(list, exitCode = 0) {
  return sandbox((dir) => {
    writeFileSync(join(dir, "list.txt"), list.join("\n") + "\n");
    writeFileSync(
      join(dir, "bin/cargo"),
      `#!/bin/sh\ncat "${join(dir, "list.txt")}"\nexit ${exitCode}\n`,
      { mode: 0o755 },
    );
    writeFileSync(join(dir, "tools/gate.sh"), "set -euo pipefail\nstep() { :; }\n" + packageStep);
    return spawnSync("/bin/bash", ["tools/gate.sh"], {
      cwd: dir,
      env: { HOME: dir, PATH: `${join(dir, "bin")}:${process.env.PATH}` },
      encoding: "utf8",
      timeout: 5000,
    });
  });
}

const realList = spawnSync("cargo", ["package", "--list", "--allow-dirty", "--offline"], {
  cwd: repoRoot,
  env: { ...process.env, PATH: cargoPath },
  encoding: "utf8",
}).stdout.split("\n").filter(Boolean);

test("crates.io package: the list of this repository passes", () => {
  assert.ok(packageStart >= 0, "crates.io package gate step exists");
  assert.ok(realList.includes("src/lib.rs"), "cargo package --list ran");
  const result = packageGate(realList);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test("crates.io package: an extra path fails and is named", () => {
  const result = packageGate([...realList, "tools/gate.sh"]);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: path not allowed in the package: tools\/gate\.sh/);
});

test("crates.io package: a list without LICENSE-MIT fails", () => {
  const result = packageGate(realList.filter((path) => path !== "LICENSE-MIT"));
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: required file missing from the package: LICENSE-MIT/);
});

test("crates.io package: a failing cargo fails", () => {
  const result = packageGate(realList, 1);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(
    workflow,
    /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m,
  );
  assert.doesNotMatch(workflow, /pull_request|schedule|branches:/);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.doesNotMatch(workflow, /secrets\./);
  const check = workflow.match(/^  check:\n(?:(?!^  \S)[\s\S])*/m)?.[0];
  const publish = workflow.match(/^  publish-crate:\n(?:(?!^  \S)[\s\S])*/m)?.[0];
  assert.ok(check, "check job is required");
  assert.ok(publish, "publish-crate job is required");
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.doesNotMatch(check, /id-token/);
  assert.equal((workflow.match(/id-token: write/g) ?? []).length, 1);
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^      id-token: write$/m);
  const steps = publish.split(/(?=^      - )/m).slice(1);
  const publishSteps = steps.filter((step) =>
    /^      - run: cargo publish --locked$/m.test(step),
  );
  assert.equal(publishSteps.length, 1);
  assert.match(
    publishSteps[0],
    /^      - run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/,
  );
  assert.equal((workflow.match(/CARGO_REGISTRY_TOKEN/g) ?? []).length, 1);
  assert.match(publish, /^        id: exists$/m);
  assert.match(publish, /^        id: auth$/m);
  assert.match(publish, /echo "found=true" >> "\$GITHUB_OUTPUT"/);
  assert.match(publish, /echo "found=false" >> "\$GITHUB_OUTPUT"/);
  assert.match(workflow, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  const actions = workflow.split("\n").filter((line) => line.includes("uses:"));
  assert.ok(actions.length >= 4);
  for (const action of actions)
    assert.match(action, /@[a-f0-9]{40} # \S+$/);
}

const releaseWorkflow = readFileSync(
  new URL("release.yml", import.meta.url),
  "utf8",
);

test("Given the release workflow, when checked, then only the publish step uses the short-lived token", () => {
  checkReleaseWorkflow(releaseWorkflow);
});

test("Given a stored secret token, when checked, then the release workflow fails", () => {
  const mutated = releaseWorkflow.replace(
    "CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}",
    "CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}",
  );
  assert.notEqual(mutated, releaseWorkflow);
  assert.throws(() => checkReleaseWorkflow(mutated), { name: "AssertionError" });
});

test("Given id-token moved to the check job, when checked, then the release workflow fails", () => {
  const mutated = releaseWorkflow.replace(
    "  check:\n    runs-on: ubuntu-24.04\n",
    "  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n",
  );
  assert.notEqual(mutated, releaseWorkflow);
  assert.throws(() => checkReleaseWorkflow(mutated), { name: "AssertionError" });
});

test("Given no crates-io environment, when checked, then the release workflow fails", () => {
  const mutated = releaseWorkflow.replace("    environment: crates-io\n", "");
  assert.notEqual(mutated, releaseWorkflow);
  assert.throws(() => checkReleaseWorkflow(mutated), { name: "AssertionError" });
});

const setup = readFileSync(new URL("gate-setup.sh", import.meta.url), "utf8");
const lockfiles = spawnSync("git", ["ls-files", "-z", "--", "*Cargo.lock"], {
  cwd: repoRoot,
  encoding: "utf8",
});
assert.equal(lockfiles.status, 0, lockfiles.stderr);
const locks = lockfiles.stdout.split("\0").filter(Boolean);

// Run the real setup with recording stubs. No package or network is needed.
function setupCommands(source, files = locks) {
  return sandbox((dir) => {
    writeFileSync(join(dir, ".github/workflows/gate-setup.sh"), source);
    for (const tool of ["sudo", "npm", "python3", "go", "cargo", "rustup", "git"]) {
      const body =
        tool === "git"
          ? `printf '%s\\n' ${files.map((file) => `'${file}'`).join(" ")}`
          : `printf '%s\\n' "${tool} $*"`;
      writeFileSync(join(dir, "bin", tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    const result = spawnSync("bash", [".github/workflows/gate-setup.sh"], {
      cwd: dir,
      env: { ...process.env, PATH: `${join(dir, "bin")}:${process.env.PATH}` },
      encoding: "utf8",
      timeout: 1000,
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stderr);
    return result.stdout;
  });
}

test("gate-setup.sh installs no tool and only fetches the locked crates", () => {
  assert.doesNotMatch(setup, /apt-get|\binstall\b|rustup|\bpip\b|\bnpm\b|\bsudo\b/);
  const commands = setupCommands(setup);
  const lines = commands.trim().split("\n");
  assert.equal(lines.length, locks.length);
  for (const line of lines)
    assert.match(line, /^cargo fetch --locked --manifest-path \S+Cargo\.toml$/, line);
});

test("Given each tracked Cargo.lock, when setup runs, then it fetches its manifest locked", () => {
  assert.ok(locks.includes("python/pyo3/Cargo.lock"));
  const files = [...locks, "future/package/Cargo.lock"];
  const commands = setupCommands(setup, files).split("\n");
  for (const lock of files) {
    const folder = lock.includes("/") ? lock.slice(0, lock.lastIndexOf("/")) : ".";
    assert.ok(
      commands.includes(`cargo fetch --locked --manifest-path ${folder}/Cargo.toml`),
      `missing locked fetch for ${lock}`,
    );
  }
});

test("setup rejects a tool installation added to it", () => {
  for (const added of [
    "sudo apt-get install -y clang-tidy",
    "npm install --global typescript@5.9.3",
    "python3 -m pip install ruff==0.17.6",
    "go install honnef.co/go/tools/cmd/staticcheck@v0.8.2",
    "rustup target add wasm32-unknown-unknown",
  ]) {
    const mutated = setup.replace("set -euo pipefail\n", `set -euo pipefail\n${added}\n`);
    assert.notEqual(mutated, setup);
    assert.throws(() => assert.doesNotMatch(mutated, /apt-get|\binstall\b|rustup|\bpip\b|\bnpm\b|\bsudo\b/));
  }
});

test("Maven publishes only v tags after the bundled jar replay", () => {
  const source = readFileSync(new URL("maven.yml", import.meta.url), "utf8");
  assert.match(source, /tags: \['v\*'\]/);
  assert.match(source, /workflow_dispatch:/);
  const publish = source.slice(source.indexOf("\n  publish:"));
  assert.match(publish, /needs: \[jar, replay\]/);
  assert.match(
    publish,
    /if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith\(github.ref, 'refs\/tags\/v'\)/,
  );
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /Version already on Maven Central; nothing to publish/);
  assert.match(publish, /if error.code != 404:/);
  assert.match(publish, /maven-central secret for \$key is not set/);
  assert.match(publish, /if: steps.central.outputs.needed == 'true'/);
  for (const secret of [
    "MAVEN_CENTRAL_USERNAME",
    "MAVEN_CENTRAL_PASSWORD",
    "MAVEN_GPG_PRIVATE_KEY",
    "MAVEN_GPG_PASSPHRASE",
  ]) {
    assert.ok(publish.includes(`secrets.${secret}`));
  }
  for (const line of source.split("\n").filter((line) => /^\s*(?:-\s*)?uses:/.test(line))) {
    assert.match(line, /^\s*(?:-\s*)?uses: [\w-]+\/[\w-]+@[a-f0-9]{40} # .+$/);
    assert.doesNotMatch(line, /uses: ricemath\//);
  }
  assert.match(source, /unset RICEMATH_GRAPH_INVARIANTS_LIB JAVA_TOOL_OPTIONS/);
  assert.match(source, /-Djava.library.path= -cp/);
  assert.match(source, /com\.ricemath\.graphinvariants\.BindingTest/);
  const cRelease = readFileSync(new URL("c-release.yml", import.meta.url), "utf8");
  // The C archives add Windows on ARM64 and fixed-level builds; this package keeps the 5 baseline libraries.
  const targets = (text) =>
    [...text.matchAll(/- target: (\S+)\s+os: (\S+)(?:(?:\s+(?:shared|static): \S+)*\s+level: (\S+))?/g)]
      .filter((m) => (m[3] ?? "baseline") === "baseline" && m[1] !== "aarch64-pc-windows-msvc")
      .map((m) => [m[1], m[2]]);
  assert.deepEqual(targets(source), targets(cRelease));
  const replay = source.slice(source.indexOf("\n  replay:"), source.indexOf("\n  publish:"));
  const runners = /os: \[([^\]]+)\]/.exec(replay)[1].split(", ");
  assert.deepEqual(runners, targets(cRelease).map((row) => row[1]));
});

test("NuGet publishes only v tags after the replay of the one package", () => {
  const source = readFileSync(new URL("nuget.yml", import.meta.url), "utf8");
  assert.match(source, /tags: \['v\*'\]/);
  assert.match(source, /workflow_dispatch:/);
  const publish = source.slice(source.indexOf("\n  publish:"));
  assert.match(publish, /needs: \[pack, replay\]/);
  assert.match(
    publish,
    /if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith\(github.ref, 'refs\/tags\/v'\)/,
  );
  assert.match(publish, /environment: nuget/);
  assert.match(publish, /Version already on NuGet; nothing to publish/);
  assert.match(publish, /nuget secret NUGET_API_KEY is not set/);
  assert.match(publish, /if: steps.nuget.outputs.needed == 'true'/);
  assert.equal(source.split("dotnet nuget push").length - 1, 1);
  assert.equal(source.slice(0, source.indexOf("\n  publish:")).includes("nuget push"), false);
  for (const line of source.split("\n").filter((line) => /^\s*(?:-\s*)?uses:/.test(line))) {
    assert.match(line, /^\s*(?:-\s*)?uses: [\w-]+\/[\w-]+@[a-f0-9]{40} # .+$/);
    assert.doesNotMatch(line, /uses: ricemath\//);
  }
  assert.match(source, /unset RICEMATH_GRAPH_INVARIANTS_LIB/);
  const cRelease = readFileSync(new URL("c-release.yml", import.meta.url), "utf8");
  // The C archives add Windows on ARM64 and fixed-level builds; this package keeps the 5 baseline libraries.
  const targets = (text) =>
    [...text.matchAll(/- target: (\S+)\s+os: (\S+)(?:(?:\s+(?:shared|static): \S+)*\s+level: (\S+))?/g)]
      .filter((m) => (m[3] ?? "baseline") === "baseline" && m[1] !== "aarch64-pc-windows-msvc")
      .map((m) => [m[1], m[2]]);
  assert.deepEqual(targets(source), targets(cRelease));
  const replay = source.slice(source.indexOf("\n  replay:"), source.indexOf("\n  publish:"));
  const runners = /os: \[([^\]]+)\]/.exec(replay)[1].split(", ");
  assert.deepEqual(runners, targets(cRelease).map((row) => row[1]));
});
