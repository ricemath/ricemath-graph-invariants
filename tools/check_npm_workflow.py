#!/usr/bin/env python3
"""Check .github/workflows/npm.yml (standard library only).

Rules:
  1. A step that runs `npm publish` without `--dry-run` must sit in a job that
     runs only on a tag `npm-v*` and has `environment: npm`.
  2. The push trigger must use the tag pattern `npm-v*`.
  3. A tag/version check must compare the tag with wasm/js/package.json.
  4. Every `uses:` line must pin the action by a 40-character commit sha.

Usage: check_npm_workflow.py FILE | --self-test
"""

import re
import sys
from pathlib import Path

JOB_RE = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
TAG_RE = re.compile(r"^\s*tags:")
USES_RE = re.compile(r"^\s*(-\s+)?uses:")
SHA_RE = re.compile(r"@[0-9a-f]{40}(\s|$)")
TAG_GATE = "github.ref_type == 'tag'"
TAG_PREFIX_GATE = "startsWith(github.ref_name, 'npm-v')"


def check_text(text):
    """Return a list of (line number, message) for each failed rule."""
    lines = text.splitlines()
    errors = []
    jobs = {}
    current = None
    for number, line in enumerate(lines, 1):
        match = JOB_RE.match(line)
        if match:
            current = match.group(1)
            jobs[current] = {"start": number, "if": "", "environment": "", "publish": []}
            continue
        if current is None:
            continue
        job = jobs[current]
        if line.startswith("    if:"):
            job["if"] = line.split(":", 1)[1].strip()
        elif line.startswith("    environment:"):
            job["environment"] = line.split(":", 1)[1].strip()
        if "npm publish" in line and "--dry-run" not in line:
            job["publish"].append(number)
        if USES_RE.match(line) and not SHA_RE.search(line):
            errors.append((number, "action must be pinned by a 40-character commit sha"))

    for name, job in jobs.items():
        for number in job["publish"]:
            if job["environment"] != "npm":
                errors.append((number, f"job {name}: publish without --dry-run has no environment: npm"))
            if TAG_GATE not in job["if"] or TAG_PREFIX_GATE not in job["if"]:
                errors.append((number, f"job {name}: publish without --dry-run can run on workflow_dispatch "
                                       "(its if: must require a tag npm-v*)"))

    tag_lines = [n for n, line in enumerate(lines, 1) if TAG_RE.match(line)]
    if not any("'npm-v*'" in lines[n - 1] or '"npm-v*"' in lines[n - 1] for n in tag_lines):
        errors.append((tag_lines[0] if tag_lines else 1, "tag pattern must be npm-v*"))

    has_version_check = any("package.json" in line for line in lines) and any(
        "npm-v$version" in line for line in lines
    )
    if not has_version_check:
        errors.append((1, "tag/version check is missing (tag must be npm-v + the version in wasm/js/package.json)"))
    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag against the package version
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          test "$TAG" = "npm-v$version"
      - name: Dry run of the publish (manual run only)
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    environment: npm
    runs-on: ubuntu-24.04
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def mutate(old, new):
    if old not in GOOD:
        raise SystemExit(f"self-test: mutation anchor missing: {old!r}")
    return GOOD.replace(old, new, 1)


CASES = [
    ("good file", GOOD, None),
    ("publish without dry run on dispatch",
     mutate("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""),
     "can run on workflow_dispatch"),
    ("publish without environment npm",
     mutate("    environment: npm\n", ""),
     "has no environment: npm"),
    ("tag pattern not npm-v*",
     mutate("tags: ['npm-v*']", "tags: ['v*']"),
     "tag pattern must be npm-v*"),
    ("tag/version check missing",
     mutate("node -p \"require('./wasm/js/package.json').version\"", "echo skip"),
     "tag/version check is missing"),
    ("action not pinned by sha",
     mutate("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
            "actions/checkout@v4 # v4.2.2"),
     "40-character commit sha"),
]


def self_test():
    failures = []
    for label, text, expect in CASES:
        errors = check_text(text)
        if expect is None:
            if errors:
                failures.append(f"{label}: unexpected errors {errors}")
            continue
        if not any(expect in message for _, message in errors):
            failures.append(f"{label}: expected a failure containing {expect!r}, got {errors}")
    if failures:
        for failure in failures:
            print(f"npm workflow self-test: FAIL {failure}", file=sys.stderr)
        return 1
    print(f"npm workflow self-test: {len(CASES)} cases OK")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = Path(argv[0])
    errors = check_text(path.read_text(encoding="utf-8"))
    for number, message in errors:
        print(f"{path}:{number}: {message}", file=sys.stderr)
    if errors:
        return 1
    print(f"npm workflow: {path} OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
