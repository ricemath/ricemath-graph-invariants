"""Writes cobol/test/replay.cob: the skeleton cobol/tools/replay.skel plus one
literal CALL for each function of the C header, sorted by output kind.

Run: python3 -I cobol/tools/gen.py (writes), with --check (compares only).
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PROTO = re.compile(r"^int32_t (rm_graphinv_\w+)\((.*)\);$", re.MULTILINE)
D = "RM-GRAPHINV-DETAIL"
G = "BY REFERENCE RM-GRAPHINV-GRAPH"
# Output kind -> (extra arguments, paragraph that formats the result).
KINDS = {
    "size": ("WS-SZ", "SZ"),
    "u64": ("WS-U64", "U64"),
    "u32": ("WS-U32", "U32"),
    "i32": ("WS-I32", "I32"),
    "u128": ("RM-GRAPHINV-U128", "U128"),
    "poly": ("RM-GRAPHINV-POLY", "POLY"),
    "tutte": ("RM-GRAPHINV-TUTTE", "TUTTE"),
    "graph": ("WS-GRAPH2", "GRAPH"),
}


def protos() -> list:
    """Give (name, [parameter words]) of each status function."""
    text = (ROOT / "capi/include/ricemath_graphinv.h").read_text()
    return [(n, [p.replace("const ", "").replace("*", " * ").split()
                 for p in a.split(",")]) for n, a in PROTO.findall(text)]


def block(name: str, args: list) -> str:
    """Give the WHEN block of one function, or '' when it is not replayed."""
    short = name[len("rm_graphinv_"):]
    if short.startswith(("graph_", "error_")) or "spectrum" in short:
        return ""
    names = [a[-1] for a in args]
    kinds = {a[-1]: a for a in args}
    out = kinds["out"]
    if "out_len" in names:
        return (f'           WHEN "{short}"\n'
                f'               CALL "{name}" USING {G}\n'
                f"                   WS-PAIRS(1) BY VALUE WS-A\n"
                f"                   BY REFERENCE WS-COUNT {D}\n"
                f"                   RETURNING WS-RC\n"
                f"               MOVE WS-COUNT TO WS-U64\n"
                f"               PERFORM PUT-U64\n")
    ctype = out[0]
    if ctype == "rm_graphinv_u128":
        kind = "u128"
    elif ctype == "rm_graphinv_poly":
        kind = "poly"
    elif ctype == "rm_graphinv_tutte":
        kind = "tutte"
    elif ctype == "rm_graphinv_graph":
        kind = "graph"
    else:
        kind = {"size_t": "size", "uint64_t": "u64", "uint32_t": "u32",
                "int32_t": "i32"}[ctype]
    var, para = KINDS[kind]
    pre = []
    if "g" in names:
        pre.append(G)
    if "n" in names:
        pre.append("BY VALUE WS-ARG")
    if "v" in names:
        pre.append("BY VALUE WS-ARG")
    if "k" in names:
        pre.append("BY VALUE WS-K")
    pre.append(f"BY REFERENCE {var} {D}")
    text = (f'           WHEN "{short}"\n'
            f'               CALL "{name}" USING\n'
            f"                   {' '.join(pre)}\n"
            f"                   RETURNING WS-RC\n")
    if kind == "size":
        text += "               MOVE WS-SZ TO WS-U64\n"
    if kind in ("size", "u64"):
        text += "               PERFORM PUT-U64\n"
    elif kind == "u32":
        text += "               MOVE WS-U32 TO WS-U64\n               PERFORM PUT-U64\n"
    elif kind == "i32":
        text += "               MOVE WS-I32 TO WS-U64\n               PERFORM PUT-U64\n"
    else:
        text += f"               PERFORM PUT-{para}\n"
    return text


def ctor() -> str:
    """Give the WHEN blocks of the constructors that take one size."""
    out = ""
    for name, args in protos():
        short = name[len("rm_graphinv_"):]
        if (short.startswith("graph_") and [a[-1] for a in args] ==
                ["n", "out", "detail"] or [a[-1] for a in args] == ["d", "out", "detail"]):
            out += (f'                   WHEN "{short[6:]}"\n'
                    f'                       CALL "{name}" USING\n'
                    f"                           BY VALUE WS-N BY REFERENCE\n"
                    f"                           WS-GRAPH2 {D}\n"
                    f"                           RETURNING WS-RC\n")
    return out.rstrip("\n")


def main() -> int:
    skel = (ROOT / "cobol/tools/replay.skel").read_text()
    body = "".join(block(n, a) for n, a in protos()).rstrip("\n")
    text = skel.replace("@DISPATCH@", body).replace("@CTOR@", ctor())
    path = ROOT / "cobol/test/replay.cob"
    if "--check" in sys.argv:
        if not path.exists() or path.read_text() != text:
            print("cobol/test/replay.cob is out of date: run cobol/tools/gen.py")
            return 1
        return 0
    path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
