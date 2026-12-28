"""Write the Swift wrapper, the replay table and the function table of swift/README.md.

The input is the C header. Run `python3 -I tools/gen_swift.py` to write the files. Run it with
`--check` to fail when a file differs from the generated text. Standard library only.
"""

import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
HEADER_FILE = ROOT / "capi/include/ricemath_graphinv.h"
JAVA_PAGE = ROOT / "java/README.md"
PAGE = ROOT / "swift/README.md"
SOURCES = ROOT / "swift/Sources/RiceMathGraphInvariants"
TESTS = ROOT / "swift/tests/RiceMathGraphInvariantsTests"
BEGIN = "<!-- swift-functions: begin -->"
END = "<!-- swift-functions: end -->"
MARK = "// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_graphinv.h.\n"
HAND_WRITTEN = {"error_kind", "error_kind_name", "version"}
SPECTRA = ("adjacency", "laplacian", "signless_laplacian", "normalized_laplacian")
PROTOTYPE = re.compile(
    r"/\* ([^\n]*?) \*/\n(?:const char \*|int32_t )rm_graphinv_(\w+)\(([^)]*)\);",
)
# C output type: (Swift type, declaration of the output, expression of the result)
OUTPUTS = {
    "rm_graphinv_graph*": ("Graph", "var out = rm_graphinv_graph()", "Graph(out)"),
    "rm_graphinv_poly*": ("Polynomial", "var out = rm_graphinv_poly()", "Polynomial(out)"),
    "rm_graphinv_tutte*": ("Tutte", "var out = rm_graphinv_tutte()", "Tutte(out)"),
    "rm_graphinv_u128*": ("UInt128", "var out = rm_graphinv_u128()", "UInt128(out)"),
    "size_t*": ("Int", "var out = 0", "out"),
    "uint64_t*": ("UInt64", "var out: UInt64 = 0", "out"),
    "uint32_t*": ("UInt32", "var out: UInt32 = 0", "out"),
    "int32_t*": ("Bool", "var out: Int32 = 0", "out != 0"),
}
UNITS = {
    "[Float]": "decimal numbers, ascending (no unit)",
    "Graph": "graph (at most 32 vertices)",
    "Polynomial": "coefficients from the constant term (no unit)",
    "Tutte": "625 coefficients (no unit)",
    "UInt128": "exact count (unsigned 128-bit, no unit)",
    "Int": "whole number (count, vertex index or edge count)",
    "UInt64": "whole number (count)",
    "UInt32": "whole number (set of vertices, one bit for each vertex)",
    "Bool": "true or false",
    "[Double]": "decimal numbers, ascending (no unit)",
    "[Int]": "vertex pairs (vertex indices)",
}
INPUT_UNITS = {
    "Graph": "graph (0 to 32 vertices)",
    "Int": "whole number (count or vertex index, no unit)",
    "UInt32": "whole number (no unit)",
    "[Int]": "list of whole numbers (vertex indices, two for each edge)",
}


class Fn(NamedTuple):
    """One C function and its Swift form."""

    cname: str
    doc: str
    params: list[tuple[str, str]]


class Swift(NamedTuple):
    """The Swift text of one function."""

    name: str
    decl: str
    ret: str
    body: list[str]


def camel(name: str) -> str:
    """Give the lower camel case of a snake case name."""
    head, *rest = name.split("_")
    return head + "".join(x.capitalize() for x in rest)


def parse_header(text: str) -> list[Fn]:
    """Read the documented functions of the C header."""
    out = []
    for found in PROTOTYPE.finditer(text):
        params = []
        for item in found.group(3).split(","):
            match = re.match(r"^(.*?)(\w+)$", item.strip())
            if match and item.strip() != "void":
                params.append((match.group(1).replace(" ", ""), match.group(2)))
        out.append(Fn(found.group(2), found.group(1), params))
    return out


def head_of(fn: Fn) -> tuple[str, str]:
    """Give the Swift name and the argument label rule of a function."""
    if fn.cname.endswith("_f32"):
        base = fn.cname[:-4]
        if base.removesuffix("_spectrum") in SPECTRA:
            return camel(base), "float"
        return camel(base) + "F32", ""
    return camel(fn.cname), ""


def inputs(fn: Fn) -> tuple[list[str], list[str], list[str]]:
    """Give the Swift parameters, the set-up lines and the C arguments of the inputs."""
    decl: list[str] = []
    pre: list[str] = []
    args: list[str] = []
    for ctype, name in fn.params[:-1]:
        if name in ("out", "out_len", "count", "edge_count"):
            continue
        if ctype == "constrm_graphinv_graph*":
            decl.append(f"_ {name}: Graph")
            pre.append(f"var c{name} = {name}.cValue")
            args.append(f"&c{name}")
        elif ctype == "constsize_t*":
            decl.append(f"_ {name}: [Int]")
            pre.append(f"if {name}.count % 2 != 0 {{ throw oddEdges() }}")
            args.extend((f"{name}", f"{name}.count / 2"))
        elif ctype == "size_t":
            decl.append(f"_ {name}: Int")
            args.append(name)
        else:
            decl.append(f"_ {name}: UInt32")
            args.append(name)
    return decl, pre, args


def array_body(fn: Fn, kind: str, args: list[str]) -> Swift:
    """Give the function that fills an output array: a spectrum or the matching."""
    spectrum = is_spectrum(fn)
    length = "room" if is_spectrum(fn) else "g.n"
    elem = ("Float" if kind == "float" else "Double") if spectrum else "Int"
    size = "max(room, 1)" if spectrum else "2 * max(g.n, 1)"
    room = "let room = max(capacity ?? g.n, 0)"
    call = ", ".join([*args, "out.baseAddress", length])
    lines = [
        *([room] if spectrum else []),
        f"var buffer = [{elem}](repeating: 0, count: {size})",
        "var count = 0",
        "let code = buffer.withUnsafeMutableBufferPointer { out in",
        f"    rm_graphinv_{fn.cname}({call}, &count, &detail)",
        "}",
        "try check(code, detail)",
        f"return Array(buffer.prefix(count{'' if spectrum else ' * 2'}))",
    ]
    return Swift("", "", f"[{elem}]", lines)


def build(fn: Fn) -> Swift:
    """Give the Swift function for one C function."""
    name, kind = head_of(fn)
    decl, pre, args = inputs(fn)
    body = ["var detail = rm_graphinv_error_detail()", *pre]
    if is_array(fn):
        array = array_body(fn, kind, args)
        if is_spectrum(fn):
            decl.append("capacity: Int? = nil")
        if kind == "float":
            decl.append("as type: Float.Type")
        return Swift(name, ", ".join(decl), array.ret, body + array.body)
    out_type = {n: t for t, n in fn.params}["out"]
    ret, make, result = OUTPUTS[out_type]
    call = ", ".join([*args, "&out", "&detail"])
    body += [
        make,
        f"let code = rm_graphinv_{fn.cname}({call})",
        "try check(code, detail)",
        f"return {result}",
    ]
    return Swift(name, ", ".join(decl), ret, body)


def is_array(fn: Fn) -> bool:
    """Tell whether the function fills an output array."""
    return any(n == "count" for _, n in fn.params)


def render(fn: Fn) -> str:
    """Give the Swift source of one function."""
    item = build(fn)
    lines = [f"/// {fn.doc}", f"public func {item.name}({item.decl}) throws -> {item.ret} {{"]
    lines += [f"    {x}" for x in item.body]
    return "\n".join([*lines, "}", ""])


def shape(fn: Fn) -> str:
    """Name how the replay calls a function: n, graph, graph+number or none."""
    given = [(t, n) for t, n in fn.params[:-1] if n != "out"]
    names = [n for _, n in given]
    if is_array(fn):
        return "graph"
    if names == ["n"]:
        return "n"
    if names == ["g"]:
        return "graph"
    if len(names) == 2 and names[0] == "g" and given[1][0] in ("size_t", "uint32_t"):
        return "graph+number"
    return "none"


def exact_entry(fn: Fn) -> str:
    """Give the table line of one exact function, or an empty text."""
    name = head_of(fn)[0]
    kind = shape(fn)
    if kind == "none":
        return ""
    number = "UInt32($0.number)" if fn.params[1][0] == "uint32_t" else "$0.number"
    call = {
        "n": "$0.n",
        "graph": "$0.graph",
        "graph+number": f"$0.graph, {number}",
    }[kind]
    return f'    "{fn.cname}": {{ describe(try {name}({call})) }},'


def spectrum_entry(fn: Fn) -> str:
    """Give the table line of one spectrum function."""
    name = head_of(fn)[0]
    extra = ", as: Float.self" if fn.cname.endswith("_f32") else ""
    return f'    "{fn.cname.removesuffix("_f32")}": {{ try {name}($0, capacity: $1{extra}) }},'


def is_spectrum(fn: Fn) -> bool:
    """Tell whether the function writes decimal numbers."""
    return is_array(fn) and fn.params[1][0] in ("double*", "float*")


def dispatch_file(fns: list[Fn]) -> str:
    """Give the replay table of the tests."""
    wanted = [f for f in fns if f.cname not in HAND_WRITTEN]
    exact = [exact_entry(f) for f in wanted if not is_spectrum(f)]
    double = [spectrum_entry(f) for f in wanted if is_spectrum(f) and "_f32" not in f.cname]
    single = [spectrum_entry(f) for f in wanted if is_spectrum(f) and "_f32" in f.cname]
    lines = [MARK, "import RiceMathGraphInvariants", ""]
    lines += ["let exactCalls: [String: @Sendable (ReplayInput) throws -> String] = ["]
    lines += [*(x for x in exact if x), "]", ""]
    lines += ["let doubleSpectra: [String: @Sendable (Graph, Int) throws -> [Double]] = [", *double]
    lines += ["]", "", "let floatSpectra: [String: @Sendable (Graph, Int) throws -> [Float]] = ["]
    lines += single
    return "\n".join([*lines, "]", ""])


def table_rows(fns: list[Fn]) -> list[str]:
    """Give one table line for each function; the float forms share the line."""
    groups: dict[str, list[Fn]] = {}
    for fn in fns:
        if fn.cname not in HAND_WRITTEN:
            groups.setdefault(fn.cname.removesuffix("_f32"), []).append(fn)
    rows = []
    for items in groups.values():
        first = items[0]
        item = build(first)
        also = ""
        if is_spectrum(first):
            also = (
                " (also with `as: Float.self`, result `[Float]`;"
                " `capacity` is the size of the output buffer, default `g.n`)"
            )
        elif len(items) > 1:
            also = f" (also `{head_of(items[1])[0]}`)"
        parts = [x for x in item.decl.split(", ") if x and not x.startswith(("as ", "capacity"))]
        ins = "; ".join(
            f"`{x.split(': ')[0].removeprefix('_ ')}`: {INPUT_UNITS[x.split(': ')[1]]}"
            for x in parts
        )
        rows.append(f"| `{head_of(first)[0]}`{also} | {ins or 'none'} | {UNITS[item.ret]} |")
    return rows


def java_sections() -> list[tuple[str, str]]:
    """Read the function sections of the Java page."""
    text = JAVA_PAGE.read_text()
    body = text.split("\n## Functions", 1)[1].split("\n## C function map", 1)[0]
    parts = re.split(r"^### (\w+)\n", body, flags=re.MULTILINE)
    return [(t, r.strip()) for t, r in zip(parts[1::2], parts[2::2], strict=False)]


def signature(fns: list[Fn], title: str) -> str:
    """Give the Swift signature line of the function with a given page title."""
    for fn in fns:
        name = head_of(fn)[0]
        if name == title and fn.cname not in HAND_WRITTEN and head_of(fn)[1] != "float":
            item = build(fn)
            return f"**Swift:** `func {name}({item.decl}) throws -> {item.ret}`."
    return f"**Swift:** `func {title}()`."


REWORDS = (
    ("signed `BigInteger` coefficients", "signed `Int128` coefficients"),
    (
        (
            "`out`: a list of decimal numbers (`f32` or `f64`), at least as long as the number"
            " of vertices."
        ),
        (
            "`capacity`: optional size of the output buffer (default: the number of vertices);"
            " `as: Float.self` gives `Float` values."
        ),
    ),
    (
        "`out`: a caller-owned array of endpoint pairs; vertex indices start at zero.",
        "no other input; vertex indices start at zero.",
    ),
    ("`out` is too short", "`capacity` is too small"),
    ("a `long` integer count", "a whole number (`Int`, `UInt64` or `UInt32`)"),
    ("a `long[]` of consecutive", "an `[Int]` of consecutive"),
    (
        (
            "The number of values written, which is the number of vertices."
            " The values are in `out`, from low to high."
        ),
        "A list with one value for each vertex, from low to high.",
    ),
    (
        "The number of values written. The values are in `out`, from low to high.",
        "A list of the values, from low to high.",
    ),
)


def reword(text: str) -> str:
    """Change the words of the Java page that do not fit Swift."""
    for old, new in REWORDS:
        text = text.replace(old, new)
    return text


def block(fns: list[Fn]) -> str:
    """Give the generated block of the page."""
    head = "| Function | Inputs (with units) | Result (with unit) |\n| --- | --- | --- |"
    texts = []
    for title, raw in java_sections():
        lines = [
            signature(fns, title) if x.startswith("**Java:**") else x for x in raw.splitlines()
        ]
        texts.append(f"### {title}\n\n" + reword("\n".join(lines)))
    rows = "\n".join(table_rows(fns))
    return f"{BEGIN}\n{head}\n{rows}\n\n" + "\n\n".join(texts) + f"\n{END}"


def expected_files() -> dict[Path, str]:
    """Map each generated file to its text."""
    fns = parse_header(HEADER_FILE.read_text())
    wanted = [f for f in fns if f.cname not in HAND_WRITTEN]
    source = MARK + "\nimport CRiceMathGraphInvariants\n\n" + "\n".join(render(f) for f in wanted)
    page = PAGE.read_text()
    start = page.index(BEGIN)
    stop = page.index(END) + len(END)
    return {
        SOURCES / "Invariants.swift": source,
        TESTS / "Dispatch.swift": dispatch_file(fns),
        PAGE: page[:start] + block(fns) + page[stop:],
    }


def main(argv: list[str]) -> int:
    """Write the files, or with `--check` compare them."""
    check = "--check" in argv
    status = 0
    for path, text in expected_files().items():
        if check:
            if not path.is_file() or path.read_text() != text:
                print(f"gen_swift: {path.relative_to(ROOT)} differs; run tools/gen_swift.py")
                status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
