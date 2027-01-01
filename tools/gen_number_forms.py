"""Check and join the documented generated number forms.

Use with python3 -I tools/gen_number_forms.py --check, --check --complete,
--write MODULE, or --join. The list files live under docs/number-forms.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = (
    "function",
    "f64",
    "f32",
    "uncertain",
    "ratio",
    "integer",
    "formula",
    "example",
    "reason",
)
HEAD = "\t".join(COLUMNS) + "\n"
FUNCTION = re.compile(r"^pub (?:const )?fn (\w+)\(", re.MULTILINE)
FORM = re.compile(r"_(?:u|propagate|budget|f32|ratio)$")


def source_modules() -> list[str]:
    """List source modules which contain public functions."""
    found = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        module = path.relative_to(ROOT / "src").with_suffix("").as_posix()
        if module in {"lib", "number"} or "generated/" in module:
            continue
        if FUNCTION.search(path.read_text(encoding="utf-8").split("#[cfg(test)]")[0]):
            found.append(module)
    return found


def read_list(module: str) -> list[str]:
    """Read a module list, if one exists."""
    path = LISTS / f"{module}.tsv"
    return path.read_text(encoding="utf-8").splitlines() if path.is_file() else []


def expected(module: str) -> str:
    """Return the required header and data rows for a module."""
    rows = []
    path = ROOT / f"src/{module}.rs"
    text = path.read_text(encoding="utf-8").split("#[cfg(test)]")[0]
    for name in FUNCTION.findall(text):
        if FORM.search(name):
            continue
        rows.append(f"{name}\t?\t?\t?\t?\t?\t\t?\t?")
    return HEAD + "".join(f"{row}\n" for row in rows)


def joined(modules: list[str]) -> str:
    """Join module lists into the index."""
    out = "module\t" + HEAD
    for module in modules:
        out += "".join(
            f"{module}\t{line}\n"
            for line in read_list(module)[1:]
            if line and not line.startswith("#")
        )
    return out


def check(*, complete: bool) -> None:
    """Check existing lists and the joined index without requiring a list per module."""
    listed = (
        sorted(path.relative_to(LISTS).with_suffix("").as_posix() for path in LISTS.rglob("*.tsv"))
        if LISTS.exists()
        else []
    )
    missing = [module for module in source_modules() if module not in listed]
    problems = (
        [f"{module}: no docs/number-forms/{module}.tsv" for module in missing] if complete else []
    )
    for module in listed:
        actual = read_list(module)
        if not actual or actual[0] != HEAD.rstrip("\n"):
            problems.append(f"docs/number-forms/{module}.tsv: wrong header")
    if JOINED.is_file() and JOINED.read_text(encoding="utf-8") != joined(
        [m for m in listed if m in source_modules()]
    ):
        problems.append("docs/number-forms.tsv: is old; run --join")
    if problems:
        raise SystemExit("\n".join(problems))
    print(f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}")


def write(modules: list[str]) -> None:
    """Create list skeletons for named modules."""
    for module in modules:
        path = LISTS / f"{module}.tsv"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(expected(module), encoding="utf-8")


def main() -> None:
    """Dispatch the command line operation."""
    args = sys.argv[1:]
    if args[:1] == ["--write"] and len(args) > 1:
        write(args[1:])
    elif args == ["--join"]:
        modules = [m for m in source_modules() if (LISTS / f"{m}.tsv").is_file()]
        JOINED.write_text(joined(modules), encoding="utf-8")
    elif args in (["--check"], ["--check", "--complete"], ["--complete", "--check"]):
        check(complete="--complete" in args)
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
