"""Gate check: a workflow's before-script-linux must not change the directory outside a subshell.

Usage: python3 -I tools/check_before_script_cd.py [--self-test] [WORKFLOW ...]
With no workflow arguments, every .github/workflows/*.yml is checked.
Standard library only; the value is read from the YAML text (key line plus its block scalar).
"""

import pathlib
import re
import sys
import tempfile

KEY = re.compile(r"^(\s*)(?:-\s+)?before-script-linux:\s*(.*)$")
BLOCK_INDICATOR = re.compile(r"^[>|][-+0-9]*\s*$")
SEPARATORS = ("&&", "||", ";", "|", "&", "\n")


def unsafe_cd(script: str) -> bool:
    """Return True when a top-level simple command starts with cd; a ( ... ) group is skipped."""
    segments: list[str] = []
    current: list[str] = []
    depth = 0
    i = 0
    while i < len(script):
        ch = script[i]
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth = max(0, depth - 1)
        sep = next((s for s in SEPARATORS if depth == 0 and script.startswith(s, i)), "")
        if sep:
            segments.append("".join(current))
            current = []
            i += len(sep)
            continue
        current.append(ch)
        i += 1
    segments.append("".join(current))
    return any(segment.split()[:1] == ["cd"] for segment in segments)


def check_file(path: pathlib.Path) -> list[str]:
    """Return one error per before-script-linux value that changes the directory unsafely."""
    lines = path.read_text(encoding="utf-8").splitlines()
    errors: list[str] = []
    for index, line in enumerate(lines):
        match = KEY.match(line)
        if not match:
            continue
        indent = len(match.group(1))
        inline = match.group(2).strip()
        if inline and not BLOCK_INDICATOR.match(inline):
            value = inline
        else:
            # A block scalar runs while lines are blank or indented past the key.
            block: list[str] = []
            for text in lines[index + 1 :]:
                if text.strip() and len(text) - len(text.lstrip()) <= indent:
                    break
                block.append(text)
            value = " ".join(text.strip() for text in block if text.strip())
        if unsafe_cd(value):
            errors.append(
                f"{path}:{index + 1}: before-script-linux changes the directory "
                "with cd outside a subshell"
            )
    return errors


def main(argv: list[str]) -> int:
    """Run the self-test, or check the given workflow files (default: all of .github/workflows/)."""
    if argv[:1] == ["--self-test"]:
        assert not unsafe_cd("( cd .. && cargo build && cp a b )"), "subshell cd must pass"
        assert unsafe_cd("cd .. && cargo build"), "top-level cd must fail"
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
        return 0
    paths = [pathlib.Path(p) for p in argv] or sorted(
        pathlib.Path(".github/workflows").glob("*.yml")
    )
    errors: list[str] = []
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
