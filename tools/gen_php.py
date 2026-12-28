"""Generate the PHP declarations, the wrapper class and the function table from the C header."""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_graphinv.h"
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
DECLARATIONS = ROOT / "php/src/declarations.h"
WRAPPER = ROOT / "php/src/GraphInvariants.php"
PAGE = ROOT / "php/README.md"
BEGIN = "<!-- BEGIN GENERATED FUNCTION TABLE -->"
END = "<!-- END GENERATED FUNCTION TABLE -->"
PREFIX = "rm_graphinv_"
SPECIAL = ("error_kind", "error_kind_name", "version")
FUNC = re.compile(r"^((?:const char \*|int32_t )\s*)(rm_graphinv_\w+)\(([^)]*)\);", re.MULTILINE)
STRUCT = re.compile(r"typedef struct (\w+) \{(.*?)\} \w+;", re.DOTALL)
HEAD = re.compile(r"^###[ \t]+(.+?)[ \t]*$", re.MULTILINE)
PLAIN = re.compile(r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n[ \t]*\n|\Z)", re.DOTALL)
WORD_HINTS = {
    "n": "`n`: number of vertices (count)",
    "d": "`d`: dimension (count)",
    "a": "`a`: size of the first part (count of vertices)",
    "b": "`b`: size of the second part (count of vertices)",
    "r": "`r`: rows (count)",
    "c": "`c`: columns (count)",
    "v": "`v`: vertex index (from 0)",
    "edges": "`edges`: list of vertex index pairs (vertex indices)",
    "g": "`g`: a `Graph` (0 to 32 vertices)",
    "out_len": "`outLen`: length of the output (count of values)",
    "capacity": "`capacity`: number of pairs (count)",
}
DISTANCE_WORDS = ("diameter", "radius", "girth", "eccentricity", "wiener", "distance", "gutman")
RESULT_TYPES = {
    "rm_graphinv_graph": ("Graph", "a `Graph` (vertices, no unit)"),
    "rm_graphinv_poly": ("Polynomial", "a `Polynomial`, coefficients as `Int128` (no unit)"),
    "rm_graphinv_tutte": ("Tutte", "a `Tutte` polynomial, coefficients without unit"),
    "rm_graphinv_u128": ("UInt128", "a `UInt128` (count)"),
    "size_t": ("int", "an `int` (count)"),
    "uint64_t": ("int", "an `int` (count)"),
    "uint32_t": ("int", "an `int`, a set of vertices as bits (no unit)"),
    "int32_t": ("bool", "a `bool`"),
}


class Param(NamedTuple):
    """One C parameter."""

    ctype: str
    name: str


class Func(NamedTuple):
    """One C function of the header."""

    cname: str
    ret: str
    params: list[Param]

    @property
    def short(self) -> str:
        """Give the name without the prefix."""
        return self.cname.removeprefix(PREFIX)

    @property
    def method(self) -> str:
        """Give the PHP method name."""
        return camel(self.short)


def camel(name: str) -> str:
    """Give the lower camel case of a snake case name."""
    head, *tail = name.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in tail)


def norm(name: str) -> str:
    """Compare names without case, `_`, backticks and `()`."""
    return re.sub(r"[_`()\s]|^.*::", "", name).lower()


def strip_comments(text: str) -> str:
    """Remove the C comments."""
    return re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)


def parse_params(text: str) -> list[Param]:
    """Parse the parameter list of a C function."""
    if text.strip() in ("", "void"):
        return []
    found = []
    for item in text.split(","):
        match = re.match(r"^(.*?)(\w+)$", item.strip())
        if match is None:
            message = f"cannot parse the parameter {item!r}"
            raise ValueError(message)
        found.append(Param(match.group(1).strip(), match.group(2)))
    return found


def parse_functions(header: str) -> list[Func]:
    """Parse the functions of the header."""
    text = strip_comments(header)
    return [
        Func(m.group(2), m.group(1).strip(), parse_params(m.group(3))) for m in FUNC.finditer(text)
    ]


def declarations(header: str) -> str:
    """Make the text of declarations.h: types one time, then the functions."""
    text = strip_comments(header)
    lines = ["// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_graphinv.h"]
    seen = set()
    for match in STRUCT.finditer(text):
        name = match.group(1)
        if name in seen:
            continue
        seen.add(name)
        fields = " ".join(match.group(2).split())
        lines.append(f"typedef struct {name} {{ {fields} }} {name};")
    for func in parse_functions(header):
        args = ", ".join(f"{p.ctype} {p.name}".replace("* ", "*") for p in func.params)
        ret = func.ret.replace("const char *", "const char*")
        lines.append(f"{ret} {func.cname}({args or 'void'});")
    return "\n".join(lines) + "\n"


def out_param(func: Func) -> Param | None:
    """Give the output parameter of a function, or None."""
    for param in func.params:
        if param.name == "out":
            return param
    return None


def php_args(func: Func) -> list[str]:
    """Give the PHP parameters of a function."""
    args = []
    for p in func.params:
        if p.name in ("out", "detail", "count", "edge_count"):
            continue
        if p.name == "out_len":
            pairs = "size_t *" in out_type(func)
            args.append("?int $capacity = null" if pairs else "?int $outLen = null")
        elif p.name == "g":
            args.append("Graph $g")
        elif p.name == "edges":
            args.append("array $edges")
        else:
            args.append(f"int ${camel(p.name)}")
    return args


def out_type(func: Func) -> str:
    """Give the C type of the output parameter."""
    out = out_param(func)
    return out.ctype if out else ""


def return_type(func: Func) -> str:
    """Give the PHP return type of a function."""
    if func.short in SPECIAL:
        return {"error_kind": "ErrorKind", "error_kind_name": "string", "version": "string"}[
            func.short
        ]
    if any(p.name == "out_len" for p in func.params):
        return "array"
    base = out_type(func).replace("const ", "").replace("*", "").strip()
    return RESULT_TYPES[base][0]


def signature(func: Func) -> str:
    """Give the PHP signature text without the keywords."""
    return f"{func.method}({', '.join(php_args(func))}): {return_type(func)}"


def special_body(func: Func) -> list[str]:
    """Give the PHP body of the three functions that have no out parameter."""
    call = f"Native::ffi()->{func.cname}"
    if func.short == "error_kind":
        return [f"return ErrorKind::fromKind({call}($code));"]
    if func.short == "error_kind_name":
        return [f"return Native::text({call}($code));"]
    return [f"return Native::text({call}());"]


def prepare_lines(func: Func) -> tuple[list[str], list[str]]:
    """Give the PHP lines that make the inputs, and the call arguments."""
    lines = ["$ffi = Native::ffi();"]
    call = []
    for p in func.params:
        if p.name == "g":
            lines.append("$graph = Native::graph($g);")
            call.append("\\FFI::addr($graph)")
        elif p.name == "edges":
            lines += [
                "if (count($edges) % 2 !== 0) {",
                "    throw new \\InvalidArgumentException('edges needs pairs of vertices');",
                "}",
                "$flat = Native::buffer('size_t', count($edges));",
                "foreach (array_values($edges) as $i => $vertex) {",
                "    $flat[$i] = Native::size($vertex, 'edges');",
                "}",
            ]
            call.append("$flat")
        elif p.name == "edge_count":
            call.append("intdiv(count($edges), 2)")
        elif p.name == "k":
            call.append("Native::u32($k, 'k')")
        elif p.name not in ("out", "detail", "out_len", "count"):
            call.append(f"Native::size(${camel(p.name)}, '{camel(p.name)}')")
    return lines, call


def output_lines(func: Func) -> tuple[list[str], list[str], str]:
    """Give the PHP lines that make the output, the call arguments and the return line."""
    ctype = out_type(func).replace("const ", "").replace("*", "").strip()
    if any(p.name == "out_len" for p in func.params):
        pairs = ctype == "size_t"
        elem = ctype
        length = "$capacity" if pairs else "$outLen"
        default = "$capacity ??= $g->n;" if pairs else "$outLen ??= $g->n;"
        size = f"{length} * 2" if pairs else length
        lines = [
            default,
            f"$out = Native::buffer('{elem}', {size});",
            "$count = $ffi->new('size_t');",
        ]
        call = ["$out", length, "\\FFI::addr($count)"]
        ret = (
            "return Native::list($out, (int) $count->cdata * 2);"
            if pairs
            else "return Native::list($out, (int) $count->cdata);"
        )
        return lines, call, ret
    reads = {
        "rm_graphinv_graph": "Native::readGraph($out)",
        "rm_graphinv_poly": "Native::readPoly($out)",
        "rm_graphinv_tutte": "Native::readTutte($out)",
        "rm_graphinv_u128": "Native::readU128($out)",
        "size_t": "(int) $out->cdata",
        "uint64_t": "(int) $out->cdata",
        "uint32_t": "(int) $out->cdata",
        "int32_t": "$out->cdata !== 0",
    }
    lines = [f"$out = $ffi->new('{ctype}');"]
    return lines, ["\\FFI::addr($out)"], f"return {reads[ctype]};"


def method_lines(func: Func) -> list[str]:
    """Make the PHP source lines of one method."""
    head = [f"    /** Call `{func.cname}`. */"]
    head.append(f"    public static function {signature(func)}")
    head.append("    {")
    if func.short in SPECIAL:
        body = special_body(func)
    else:
        body, call = prepare_lines(func)
        more, last, ret = output_lines(func)
        body += [*more, "$detail = Native::detail();"]
        args = [*call, *last, "\\FFI::addr($detail)"]
        # The pointer of the output comes after the inputs; the buffer shape is in `last`.
        body.append(f"$status = $ffi->{func.cname}(")
        body += [f"    {a}," for a in args]
        body += [");", "Native::check($status, $detail);", ret]
    return [*head, *(f"        {line}" if line else "" for line in body), "    }", ""]


def wrapper(header: str) -> str:
    """Make the text of GraphInvariants.php."""
    lines = [
        "<?php",
        "// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_graphinv.h",
        "// Change the generator or the header instead.",
        "",
        "declare(strict_types=1);",
        "",
        "namespace RiceMath\\GraphInvariants;",
        "",
        "/** Every call of the C library, as a static method. */",
        "final class GraphInvariants",
        "{",
    ]
    for func in parse_functions(header):
        lines += method_lines(func)
    while lines[-1] == "":
        lines.pop()
    return "\n".join([*lines, "}", ""])


def groups(funcs: list[Func]) -> list[list[Func]]:
    """Group each function with its `_f32` twin."""
    by_name = {f.short: f for f in funcs}
    out = []
    for func in funcs:
        if func.short.endswith("_f32") and func.short.removesuffix("_f32") in by_name:
            continue
        twin = by_name.get(func.short + "_f32")
        out.append([func, twin] if twin else [func])
    return out


def input_text(func: Func) -> str:
    """Give the inputs of a function with their units."""
    parts = []
    for p in func.params:
        if p.name in ("out", "detail", "count", "edge_count"):
            continue
        if p.name == "k":
            unit = "walk length (number of edges)" if "walk" in func.short else "colours (count)"
            parts.append(f"`k`: {unit}")
        elif p.name == "code":
            parts.append("`code`: status of a C call (no unit)")
        elif p.name == "out_len" and "size_t *" in out_type(func):
            parts.append(WORD_HINTS["capacity"] + ", default the order")
        elif p.name == "out_len":
            parts.append(WORD_HINTS["out_len"] + ", default the order")
        else:
            parts.append(WORD_HINTS[p.name])
    return "; ".join(parts) or "none"


def result_text(func: Func) -> str:
    """Give the result of a function with its unit."""
    if func.short == "error_kind":
        return "an `ErrorKind`"
    if func.short in SPECIAL:
        return "a `string`"
    if any(p.name == "out_len" for p in func.params):
        if "size_t *" in out_type(func):
            return "a list of `int`: the vertex pairs, 2 numbers for each pair"
        return "a list of `float`: eigenvalues, no unit, from low to high"
    base = out_type(func).replace("*", "").strip()
    text = RESULT_TYPES[base][1]
    if any(w in func.short for w in DISTANCE_WORDS) and base in ("size_t", "uint64_t"):
        return "an `int`: number of edges along paths"
    return text


def table(header: str) -> str:
    """Make the function table with one line for each function."""
    rows = [
        "| PHP method | C function | Inputs (unit) | Result (unit) |",
        "| --- | --- | --- | --- |",
    ]
    for group in groups(parse_functions(header)):
        first = group[0]
        methods = ", ".join(f"`{f.method}`" for f in group)
        cnames = ", ".join(f"`{f.cname}`" for f in group)
        rows.append(f"| {methods} | {cnames} | {input_text(first)} | {result_text(first)} |")
    return "\n".join(rows)


def reference_sections() -> dict[str, str]:
    """Map the key of each header of functions.md to its In plain words paragraph."""
    text = FUNCTIONS_MD.read_text()
    parts = HEAD.split(text)
    out = {}
    for title, raw in zip(parts[1::2], parts[2::2], strict=False):
        match = PLAIN.search(re.split(r"^##[ \t]", raw, flags=re.MULTILINE)[0])
        if match:
            out[title] = " ".join(match.group(1).split())
    return out


def sections(header: str) -> str:
    """Make a section for each function that functions.md describes."""
    refs = reference_sections()
    by_key = {norm(t): (t, p) for t, p in refs.items()}
    parts: list[str] = []
    documented = set()
    for group in groups(parse_functions(header)):
        func = group[0]
        hit = by_key.get(norm(func.short))
        if hit is None:
            continue
        documented.add(norm(func.short))
        parts += [f"### {func.method}", "", f"**In plain words:** {hit[1]}", ""]
        parts += [f"**PHP:** `{signature(func)}`.", ""]
    names = sorted(t for t in refs if norm(t) not in documented)
    parts.append(f"Not in this language: {', '.join(names)}")
    return "\n".join(parts)


def page_block(header: str) -> str:
    """Make the text between the two marker comments."""
    return f"{BEGIN}\n{table(header)}\n\n{sections(header)}\n{END}"


def new_page(page: str, header: str) -> str:
    """Replace the generated block of the page."""
    start = page.find(BEGIN)
    stop = page.find(END)
    if start < 0 or stop < start:
        message = "the page has no pair of marker comments"
        raise ValueError(message)
    return page[:start] + page_block(header) + page[stop + len(END) :]


def targets() -> dict[Path, str]:
    """Give the text of each generated file."""
    header = HEADER.read_text()
    out = {DECLARATIONS: declarations(header), WRAPPER: wrapper(header)}
    if PAGE.exists() and BEGIN in PAGE.read_text():
        out[PAGE] = new_page(PAGE.read_text(), header)
    return out


def main() -> int:
    """Write the generated files, or with --check compare them."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when a file is not current")
    args = parser.parse_args()
    status = 0
    for path, text in targets().items():
        if args.check:
            if not path.exists() or path.read_text() != text:
                sys.stderr.write(f"gen_php: {path.relative_to(ROOT)} is not current\n")
                status = 1
        else:
            path.write_text(text)
    return status


if __name__ == "__main__":
    sys.exit(main())
