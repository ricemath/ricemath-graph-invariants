#!/usr/bin/env python3
"""Gate check: a workflow's before-script-linux must not change the directory outside a subshell.

Usage: check_before_script_cd.py [--self-test] [WORKFLOW ...]
With no workflow arguments, every .github/workflows/*.yml is checked.
Standard library only; the value is read from the YAML text (key line plus its block scalar).
"""
import pathlib
import re
import sys
import tempfile

KEY = re.compile(r"^(\s*)(?:-\s+)?before-script-linux:\s*(.*)$")
SEPARATORS = ("&&", "||", ";", "|", "&", "\n")


def scalar_value(lines, index):
    """Return the value of the key at lines[index], folding a block scalar."""
    match = KEY.match(lines[index])
    indent = len(match.group(1))
    inline = match.group(2).strip()
    if inline and not re.match(r"^[>|][-+0-9]*\s*$", inline):
        return inline
    parts = []
    for line in lines[index + 1:]:
        if line.strip() == "":
            continue
        if len(line) - len(line.lstrip()) <= indent:
            break
        parts.append(line.strip())
    return " ".join(parts)


def segments_at_top_level(text):
    """Split a shell script into simple commands, ignoring separators inside ( ... )."""
    out, current, depth, i = [], [], 0, 0
    while i < len(text):
        ch = text[i]
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth = max(0, depth - 1)
        if depth == 0:
            for sep in SEPARATORS:
                if text.startswith(sep, i):
                    out.append("".join(current))
                    current = []
                    i += len(sep)
                    break
            else:
                current.append(ch)
                i += 1
            continue
        current.append(ch)
        i += 1
    out.append("".join(current))
    return [s.strip() for s in out if s.strip()]


def unsafe_cd(script):
    """True when a simple command at the top level of the script starts with cd."""
    for segment in segments_at_top_level(script):
        if segment.startswith("("):
            continue  # a subshell group: any cd inside it stays inside it
        words = segment.split()
        if words and words[0] == "cd":
            return True
    return False


def check_file(path):
    lines = path.read_text(encoding="utf-8").splitlines()
    errors = []
    for index, line in enumerate(lines):
        if KEY.match(line) and unsafe_cd(scalar_value(lines, index)):
            errors.append(f"{path}:{index + 1}: before-script-linux changes the directory with cd outside a subshell")
    return errors


def self_test():
    good = "( cd .. && cargo build && cp a b )"
    bad = "cd .. && cargo build"
    assert not unsafe_cd(good), "subshell cd must pass"
    assert unsafe_cd(bad), "top-level cd must fail"
    assert unsafe_cd("make && cd .. && make"), "cd after && must fail"
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        bad_wf = root / "bad.yml"
        bad_wf.write_text(
            "jobs:\n  b:\n    steps:\n      - with:\n          before-script-linux: >-\n"
            "            cd .. && make\n",
            encoding="utf-8",
        )
        good_wf = root / "good.yml"
        good_wf.write_text(
            "jobs:\n  b:\n    steps:\n      - with:\n          before-script-linux: >-\n"
            "            ( cd .. && make )\n",
            encoding="utf-8",
        )
        assert check_file(bad_wf), "workflow with top-level cd must fail"
        assert not check_file(good_wf), "workflow with subshell cd must pass"
    print("check_before_script_cd: self-test passed")


def main(argv):
    if argv[:1] == ["--self-test"]:
        self_test()
        return 0
    paths = [pathlib.Path(p) for p in argv] or sorted(pathlib.Path(".github/workflows").glob("*.yml"))
    errors = []
    for path in paths:
        errors.extend(check_file(path))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("check_before_script_cd: all workflows pass")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
