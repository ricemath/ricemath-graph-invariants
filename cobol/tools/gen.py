"""Writes cobol/test/replay.cob.

It joins the skeleton cobol/tools/replay.skel with one
literal CALL for each function of the C header, sorted by output kind.

Run: python3 -I cobol/tools/gen.py (writes), with --check (compares only).
"""

import re
import sys
from itertools import starmap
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


CTYPES = {"rm_graphinv_u128": "u128", "rm_graphinv_poly": "poly",
          "rm_graphinv_tutte": "tutte", "rm_graphinv_graph": "graph",
          "size_t": "size", "uint64_t": "u64", "uint32_t": "u32",
          "int32_t": "i32"}
ARGS = (("g", G), ("n", "BY VALUE WS-ARG"), ("v", "BY VALUE WS-ARG"),
        ("k", "BY VALUE WS-K"))
MOVES = {"size": "MOVE WS-SZ TO WS-U64 ", "u32": "MOVE WS-U32 TO WS-U64 ",
         "i32": "MOVE WS-I32 TO WS-U64 "}


def wrap(head: str, words: str) -> str:
    """Give the free-format call on one line."""
    return f"{head} {words}\n"


def block(name: str, args: list) -> str:
    """Give the WHEN block of one function, or '' when it is not replayed."""
    short = name[len("rm_graphinv_"):]
    if short.startswith(("graph_", "error_")) or "spectrum" in short:
        return ""
    names = [a[-1] for a in args]
    when = f'           WHEN "{short}"\n'
    call = f'               CALL "{name}" USING'
    if "out_len" in names:
        return (when + wrap(call, f"{G} WS-PAIRS(1) BY VALUE WS-A BY "
                            f"REFERENCE WS-COUNT {D} RETURNING WS-RC")
                + "               MOVE WS-COUNT TO WS-U64 PERFORM PUT-U64\n")
    kind = CTYPES[next(a for a in args if a[-1] == "out")[0]]
    var, para = KINDS[kind]
    pre = [text for key, text in ARGS if key in names]
    pre.append(f"BY REFERENCE {var} {D}")
    put = "PERFORM PUT-U64" if kind in ("size", "u64", "u32", "i32") \
        else f"PERFORM PUT-{para}"
    return (when + wrap(call, " ".join(pre) + " RETURNING WS-RC")
            + f"               {MOVES.get(kind, '')}{put}\n")


def ctor() -> str:
    """Give the WHEN blocks of the constructors that take one size."""
    out = ""
    for name, args in protos():
        short = name[len("rm_graphinv_"):]
        if ((short.startswith("graph_") and [a[-1] for a in args] ==
                ["n", "out", "detail"]) or [a[-1] for a in args] == ["d", "out", "detail"]):
            out += (f'                   WHEN "{short[6:]}"\n'
                    f'                       CALL "{name}" USING\n'
                    f"                           BY VALUE WS-N BY REFERENCE\n"
                    f"                           WS-GRAPH2 {D}\n"
                    f"                           RETURNING WS-RC\n")
    return out.rstrip("\n")


def main() -> int:
    """Write or check replay.cob; return the exit code."""
    skel = (ROOT / "cobol/tools/replay.skel").read_text()
    body = "".join(starmap(block, protos())).rstrip("\n")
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
