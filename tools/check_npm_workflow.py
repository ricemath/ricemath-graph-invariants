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
from itertools import pairwise
from pathlib import Path

JOB_RE = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
USES_RE = re.compile(r"^\s*(-\s+)?uses:")
SHA_RE = re.compile(r"@[0-9a-f]{40}(\s|$)")
TAG_GATE = "github.ref_type == 'tag'"
TAG_PREFIX_GATE = "startsWith(github.ref_name, 'npm-v')"
MSG_ENV = "publish without --dry-run has no environment: npm"
MSG_DISPATCH = "publish without --dry-run can run on workflow_dispatch"
MSG_TAG = "tag pattern must be npm-v*"
MSG_VERSION = "tag/version check is missing (npm-v + wasm/js/package.json version)"
MSG_SHA = "action must be pinned by a 40-character commit sha"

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


def check_text(text: str) -> list[tuple[int, str]]:
    """Return a list of (line number, message) for each failed rule."""
    lines = text.splitlines()
    errors = [(n, MSG_SHA) for n, line in enumerate(lines, 1)
              if USES_RE.match(line) and not SHA_RE.search(line)]
    starts = [i for i, line in enumerate(lines) if JOB_RE.match(line)]
    starts.append(len(lines))
    for first, last in pairwise(starts):
        block = lines[first:last]
        cond = next((x.split(":", 1)[1].strip() for x in block
                     if x.startswith("    if:")), "")
        env = next((x.split(":", 1)[1].strip() for x in block
                    if x.startswith("    environment:")), "")
        for offset, line in enumerate(block):
            if "npm publish" not in line or "--dry-run" in line:
                continue
            if env != "npm":
                errors.append((first + offset + 1, MSG_ENV))
            if TAG_GATE not in cond or TAG_PREFIX_GATE not in cond:
                errors.append((first + offset + 1, MSG_DISPATCH))
    tag_lines = [n for n, line in enumerate(lines, 1) if "tags:" in line]
    if not any("npm-v*" in lines[n - 1] for n in tag_lines):
        errors.append(((tag_lines or [1])[0], MSG_TAG))
    if "npm-v$version" not in text or "package.json" not in text:
        errors.append((1, MSG_VERSION))
    return errors


def self_test() -> int:
    """Run each case and return 0 when every case gives its expected result."""
    cases = [
        ("good file", "", "", None),
        ("publish without dry run on dispatch",
         "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n",
         "", MSG_DISPATCH),
        ("publish without environment npm", "    environment: npm\n", "", MSG_ENV),
        ("tag pattern not npm-v*", "tags: ['npm-v*']", "tags: ['v*']", MSG_TAG),
        ("tag/version check missing",
         "node -p \"require('./wasm/js/package.json').version\"", "echo skip",
         MSG_VERSION),
        ("action not pinned by sha",
         "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
         "actions/checkout@v4 # v4.2.2", MSG_SHA),
    ]
    failures: list[str] = []
    for label, old, new, expect in cases:
        errors = check_text(GOOD.replace(old, new, 1))
        if expect is None and errors:
            failures.append(f"{label}: unexpected errors {errors}")
        if expect and not any(expect in message for _, message in errors):
            failures.append(f"{label}: expected {expect!r}, got {errors}")
    for failure in failures:
        print(f"npm workflow self-test: FAIL {failure}", file=sys.stderr)
    if failures:
        return 1
    print(f"npm workflow self-test: {len(cases)} cases OK")
    return 0


def main(argv: list[str]) -> int:
    """Check the workflow file named in argv, or run the self-test."""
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
