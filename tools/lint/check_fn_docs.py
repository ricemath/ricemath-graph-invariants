"""Require public-function rustdoc sections using only the standard library.

Run with no arguments to check src/**/*.rs, or --stdin to check a source snippet.
Only unrestricted `pub` functions are checked, including methods and qualified
functions. Comments and literals are masked before matching Rust declarations.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
PUBLIC_FN = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)")
LITERAL = re.compile(
    r'//[^\n]*|/\*|(?:br|cr|r)(?P<hashes>\#*)".*?"(?P=hashes)'
    r'|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'',
    re.DOTALL,
)


def mask_non_code(text: str) -> str:
    """Replace comments and literals with spaces while preserving source offsets."""
    chars = list(text)
    offset = 0
    while match := LITERAL.search(text, offset):
        end = match.end()
        if match.group() == "/*":
            depth = 1
            while depth and end < len(text):
                pair = text[end : end + 2]
                if pair in {"/*", "*/"}:
                    depth += 1 if pair == "/*" else -1
                    end += 2
                else:
                    end += 1
        for index in range(match.start(), end):
            if chars[index] != "\n":
                chars[index] = " "
        offset = end
    return "".join(chars)


def doc_sections(text: str, start: int) -> set[str]:
    """Return headings in the preceding line-doc block, excluding fenced examples."""
    prefix = text[:start]
    # Outer attributes may sit between a line-doc block and its function.
    prefix = re.sub(r"(?:#\s*\[[^\]]*\]\s*)+$", "", prefix.rstrip())
    docs = []
    for line in reversed(prefix.splitlines()):
        stripped = line.strip()
        if stripped.startswith("///") and not stripped.startswith("////"):
            docs.append(stripped[3:].strip())
        elif stripped:
            break
    sections = set()
    fence = ""
    for line in reversed(docs):
        if line.startswith(("```", "~~~")):
            if not fence:
                fence = line[:3]
            elif line.startswith(fence):
                fence = ""
        elif not fence and line.startswith("# "):
            sections.add(line[2:].strip())
    return sections


def returns_result(code: str, start: int) -> bool:
    """Detect a direct Result return after the balanced function parameter list."""
    opening = code.index("(", start)
    depth = 1
    end = opening + 1
    while depth and end < len(code):
        depth += {"(": 1, ")": -1}.get(code[end], 0)
        end += 1
    signature = re.split(r"[;{]", code[end:], maxsplit=1)[0]
    return re.match(r"\s*->\s*(?:(?:\w+)\s*::\s*)*Result\s*<", signature) is not None


def check_source(text: str, name: str) -> list[str]:
    """Return file:line diagnostics naming every missing section for each function."""
    code = mask_non_code(text)
    faults = []
    for match in PUBLIC_FN.finditer(code):
        required = ["Usage", "Examples", "See also"]
        if returns_result(code, match.end()):
            required.append("Errors")
        sections = doc_sections(text, match.start())
        missing = [f"# {section}" for section in required if section not in sections]
        if missing:
            line = text.count("\n", 0, match.start()) + 1
            faults.append(f"{name}:{line}: {match[1]}: missing {', '.join(missing)}")
    return faults


def main() -> int:
    """Check crate sources or stdin; print diagnostics and return a nonzero fault status."""
    if sys.argv[1:] == ["--stdin"]:
        faults = check_source(sys.stdin.read(), "<stdin>")
    elif not sys.argv[1:]:
        faults = []
        for path in sorted((ROOT / "src").rglob("*.rs")):
            name = str(path.relative_to(ROOT))
            faults.extend(check_source(path.read_text(encoding="utf-8"), name))
    else:
        print("usage: check_fn_docs.py [--stdin]", file=sys.stderr)
        return 2
    for fault in faults:
        print(fault)
    if faults:
        return 1
    print("public function rustdoc sections: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
