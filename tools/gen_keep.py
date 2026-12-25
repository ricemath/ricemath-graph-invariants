"""Write python/pyo3/src/keep.rs from the C header, or check that it is current (--check).

keep.rs holds one pointer to every exported C function of capi/, so the linker keeps the
exports in the pyo3 module file. A new C function is in the header, so --check then fails
until this script runs again. Standard library only.
"""

import pathlib
import re
import sys

HEADER = pathlib.Path("capi/include/ricemath_graphinv.h")
OUTPUT = pathlib.Path("python/pyo3/src/keep.rs")
PROTOTYPE = re.compile(r"^(?:const\s+)?\w+\s*\*?\s*(rm_graphinv_\w+)\(", re.MULTILINE)


def names(header: str) -> list[str]:
    """Return the exported function names, in header order, each once."""
    return list(dict.fromkeys(PROTOTYPE.findall(header)))


def render(functions: list[str]) -> str:
    """Return the text of keep.rs for these functions."""
    lines = [
        "//! Pointers to the exported C functions of `capi/`;",
        "//! the linker keeps them in the module file.",
        "//!",
        "//! Made by `tools/gen_keep.py` from the C header; do not edit by hand.",
        "//! The gate runs the script with `--check`.",
        "",
        "use core::sync::atomic::AtomicPtr;",
        "",
        "use ricemath_graph_invariants_capi as capi;",
        "",
        "/// One pointer per exported C function.",
        "#[used]",
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(functions)}] = [",
    ]
    lines += [f"    AtomicPtr::new(capi::{name} as *mut ())," for name in functions]
    lines += ["];", ""]
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    """Write the file, or with --check compare it."""
    functions = names(HEADER.read_text(encoding="utf-8"))
    if not functions:
        print("gen_keep: no function in the header", file=sys.stderr)
        return 1
    text = render(functions)
    if argv[1:] == ["--check"]:
        current = OUTPUT.read_text(encoding="utf-8") if OUTPUT.is_file() else ""
        if current != text:
            print(f"gen_keep: {OUTPUT} is not current; run tools/gen_keep.py", file=sys.stderr)
            return 1
        return 0
    OUTPUT.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
