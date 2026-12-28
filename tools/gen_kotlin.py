"""Write the Kotlin wrapper and the function table of kotlin/README.md (standard library only).

Run `python3 -I tools/gen_kotlin.py` to write the files. Run it with `--check` to fail when a
file differs from the generated text.
"""

import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/graphinvariants/GraphInvariants.java"
JAVA_PAGE = ROOT / "java/README.md"
PAGE = ROOT / "kotlin/README.md"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/graphinvariants/kotlin"
BEGIN = "<!-- kotlin-functions: begin -->"
END = "<!-- kotlin-functions: end -->"
PACKAGE = "com.ricemath.graphinvariants.kotlin"
HEADER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
TYPES = {
    "Graph": "Graph",
    "long": "Long",
    "int": "Int",
    "boolean": "Boolean",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "long[]": "LongArray",
    "UInt128": "UInt128",
    "Int128": "Int128",
    "Polynomial": "Polynomial",
    "Tutte": "Tutte",
    "String": "String",
    "ErrorKind": "ErrorKind",
}
ALIASES = (
    ("Graph", "GraphInvariants.Graph"),
    ("UInt128", "GraphInvariants.UInt128"),
    ("Int128", "GraphInvariants.Int128"),
    ("Polynomial", "GraphInvariants.Polynomial"),
    ("Tutte", "GraphInvariants.Tutte"),
    ("ErrorKind", "GraphInvariants.ErrorKind"),
    ("InvariantsException", "GraphInvariants.GraphInvariantsException"),
)
RESULT_TEXT = {
    "Int": "number of values written (count)",
    "Long": "whole number (count, or number of edges for a distance)",
    "Boolean": "true or false",
    "UInt128": "exact count (unsigned 128-bit, no unit)",
    "Int128": "exact whole number (signed 128-bit, no unit)",
    "Polynomial": "coefficients from the constant term (no unit)",
    "Tutte": "625 coefficients (no unit)",
    "Graph": "graph (at most 32 vertices)",
    "LongArray": "vertex pairs (vertex indices)",
    "String": "text",
    "ErrorKind": "error kind",
}
INPUT_TEXT = {
    "Graph": "graph (0 to 32 vertices)",
    "Long": "whole number (count or vertex index, no unit)",
    "Int": "whole number (no unit)",
    "DoubleArray": "array of decimal numbers (no unit)",
    "FloatArray": "array of decimal numbers (no unit)",
    "LongArray": "array of whole numbers (vertex indices)",
}
SIGNATURE = re.compile(
    r"/\*\*((?:(?!\*/).)*)\*/\s*(?://[^\n]*\n\s*|@\w+\([^)]*\)\s*)*"
    r"public static (\S+) (\w+)\(([^)]*)\)",
    re.DOTALL,
)


class Method(NamedTuple):
    """One public static Java method."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    desc: str
    tags: dict[str, str]


def doc_parts(raw: str) -> tuple[str, dict[str, str]]:
    """Split a Javadoc body into its description and its tags."""
    lines = [re.sub(r"^\s*\*?\s?", "", x).rstrip() for x in raw.strip().splitlines()]
    desc: list[str] = []
    tags: dict[str, str] = {}
    key = ""
    for line in lines:
        found = re.match(r"@(param \w+|return|throws \w+)\s*(.*)", line)
        if found:
            key = found.group(1)
            tags[key] = found.group(2)
        elif key:
            tags[key] = (tags[key] + " " + line).strip()
        elif line:
            desc.append(line)
    return " ".join(desc), tags


def parse_params(text: str) -> list[tuple[str, str]]:
    """Give (Kotlin type, name) pairs for a Java parameter list."""
    out = []
    for item in (x.strip() for x in text.split(",") if x.strip()):
        java_type, name = item.rsplit(" ", 1)
        out.append((TYPES[java_type], name))
    return out


def parse_java(text: str) -> list[Method]:
    """Read the documented public static methods of the Java class."""
    methods = []
    for found in SIGNATURE.finditer(text):
        desc, tags = doc_parts(found.group(1))
        ret = TYPES[found.group(2)]
        methods.append(Method(found.group(3), ret, parse_params(found.group(4)), desc, tags))
    return methods


def default_for(method: Method, kind: str) -> str:
    """Give the default value text of an output array, or an empty text."""
    if kind == "LongArray":
        return " = LongArray(2 * g.n())"
    if kind == "DoubleArray":
        return " = DoubleArray(g.n())"
    if kind == "FloatArray" and method.name.endswith("F32"):
        return " = FloatArray(g.n())"
    return ""


def params_text(method: Method) -> str:
    """Give the Kotlin parameter list, with defaults for output arrays."""
    items = []
    for kind, name in method.params:
        default = default_for(method, kind) if name == "out" else ""
        items.append(f"{name}: {kind}{default}")
    return ", ".join(items)


def kdoc(method: Method) -> str:
    """Give the KDoc block of a method."""
    lines = ["/**", f" * {method.desc}"]
    for kind, name in method.params:
        note = method.tags.get(f"param {name}", name)
        if name == "out" and default_for(method, kind):
            note += " (default: a new array of the right size)"
        lines.append(f" * @param {name} {note}")
    if "return" in method.tags:
        lines.append(f" * @return {method.tags['return']}")
    lines.append(" * @throws InvariantsException when the C library rejects the input")
    lines.append(" */")
    return "\n".join(lines)


def wrapper(method: Method) -> str:
    """Give the Kotlin function that calls the Java method."""
    args = ", ".join(name for _, name in method.params)
    head = f"fun {method.name}({params_text(method)}): {method.ret} ="
    return f"{kdoc(method)}\n{head}\n    GraphInvariants.{method.name}({args})\n"


def types_file() -> str:
    """Give the text of Types.kt."""
    imp = "import com.ricemath.graphinvariants.GraphInvariants\n"
    lines = [HEADER + f"package {PACKAGE}\n", imp]
    docs = {
        "Graph": "A simple graph of at most 32 vertices.",
        "UInt128": "An exact unsigned 128-bit result.",
        "Int128": "An exact signed 128-bit result.",
        "Polynomial": "A polynomial with exact coefficients.",
        "Tutte": "A Tutte polynomial with exact coefficients.",
        "ErrorKind": "The kind of a C error.",
        "InvariantsException": "The error that a failed call throws, with all C details.",
    }
    for name, target in ALIASES:
        lines.append(f"/** {docs[name]} */\ntypealias {name} = {target}\n")
    return "\n".join(lines)


def functions_file(methods: list[Method]) -> str:
    """Give the text of Invariants.kt."""
    head = HEADER + f"package {PACKAGE}\n\nimport com.ricemath.graphinvariants.GraphInvariants\n"
    return "\n".join([head, *(wrapper(m) for m in methods)])


def short(text: str) -> str:
    """Give a text with no table bar and no line break."""
    return " ".join(text.replace("|", "/").split())


def table_rows(methods: list[Method]) -> list[str]:
    """Give one table line for each function; the float forms share the line."""
    groups: dict[str, list[Method]] = {}
    for method in methods:
        groups.setdefault(re.sub(r"F32$", "", method.name), []).append(method)
    rows = []
    for base, items in groups.items():
        names = sorted({m.name for m in items} - {base})
        also = f" (also `{'`, `'.join(names)}`)" if names else ""
        first = items[0]
        ins = "; ".join(f"`{n}`: {INPUT_TEXT[k]}" for k, n in first.params) or "none"
        result = RESULT_TEXT[first.ret]
        rows.append(f"| `{base}`{also} | {short(ins)} | {short(result)} |")
    return rows


def java_sections() -> dict[str, str]:
    """Read the function sections of the Java page."""
    text = JAVA_PAGE.read_text()
    body = text.split("\n## Functions", 1)[1].split("\n## C function map", 1)[0]
    parts = re.split(r"^### (\w+)\n", body, flags=re.MULTILINE)
    return {title: raw.strip() for title, raw in zip(parts[1::2], parts[2::2], strict=False)}


def section_text(title: str, raw: str, methods: list[Method]) -> str:
    """Give a function section with the Kotlin signature in place of the Java line."""
    method = next(m for m in methods if m.name == title)
    signature = f"**Kotlin:** `fun {method.name}({params_text(method)}): {method.ret}`."
    lines = [signature if x.startswith("**Java:**") else x for x in raw.splitlines()]
    return f"### {title}\n\n" + "\n".join(lines)


def block(methods: list[Method]) -> str:
    """Give the generated block of the page."""
    head = "| Function | Inputs (with units) | Result (with unit) |\n| --- | --- | --- |"
    rows = "\n".join(table_rows(methods))
    sections = java_sections()
    texts = [section_text(t, r, methods) for t, r in sections.items()]
    return f"{BEGIN}\n{head}\n{rows}\n\n" + "\n\n".join(texts) + f"\n{END}"


def page_text(methods: list[Method]) -> str:
    """Give the page with a new generated block."""
    text = PAGE.read_text()
    start = text.index(BEGIN)
    stop = text.index(END) + len(END)
    return text[:start] + block(methods) + text[stop:]


def expected_files() -> dict[Path, str]:
    """Map each generated file to its text."""
    methods = parse_java(JAVA.read_text())
    return {
        OUT / "Types.kt": types_file(),
        OUT / "Invariants.kt": functions_file(methods),
        PAGE: page_text(methods),
    }


def main(argv: list[str]) -> int:
    """Write the files, or with `--check` compare them."""
    check = "--check" in argv
    status = 0
    for path, text in expected_files().items():
        if check:
            if not path.is_file() or path.read_text() != text:
                message = f"gen_kotlin: {path.relative_to(ROOT)} differs; run tools/gen_kotlin.py"
                print(message)
                status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
