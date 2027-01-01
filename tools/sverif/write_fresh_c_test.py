"""Write the C fresh-row dispatch from the checked C header, without reference values."""

import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_graphinv.h"
TARGET = ROOT / "capi/tests/replay_fresh.rs"


def dispatch() -> str:
    """Build explicit C calls for every computing export in the header."""
    out = []
    types = {
        "size_t": ("usize", "0"),
        "uint64_t": ("u64", "0"),
        "uint32_t": ("u32", "0"),
        "int32_t": ("i32", "0"),
        "rm_graphinv_u128": ("RmGraphinvU128", "RmGraphinvU128 { lo: 0, hi: 0 }"),
        "rm_graphinv_poly": (
            "RmGraphinvPoly",
            "RmGraphinvPoly { degree: 0, coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33] }",
        ),
        "rm_graphinv_graph": (
            "RmGraphinvGraph",
            "RmGraphinvGraph { n: 0, adjacency: [0; 32] }",
        ),
        "rm_graphinv_tutte": (
            "RmGraphinvTutte",
            "RmGraphinvTutte { x_degree: 0, y_degree: 0, coefficients: [0; 625] }",
        ),
    }
    for name, signature in re.findall(
        r"int32_t rm_graphinv_(\w+)\(([^;]+)\);", HEADER.read_text()
    ):
        if (
            name.startswith(("graph_", "maximum_matching"))
            or name == "error_kind"
            or "spectrum" in name
        ):
            continue
        args = signature.split(", ")
        result = args[-2].split(" *")[0]
        rust_type, initial = types[result]
        inputs = []
        for arg in args[:-2]:
            if arg.startswith("const rm_graphinv_graph"):
                inputs.append("&raw const graph")
            elif arg.startswith("uint32_t"):
                inputs.append("u32::try_from(integer).unwrap()")
            else:
                inputs.append("integer")
        joined = ", ".join([*inputs, "&raw mut value", "&raw mut detail"])
        out.append(f"""        "{name}" => {{
            let mut value: {rust_type} = {initial};
            // SAFETY: graph, output and detail are separate live objects of the declared types.
            let code = unsafe {{ rm_graphinv_{name}({joined}) }};
            (code, value.text())
        }}""")
    text = "\n".join(out)
    for word in ("graph", "integer", "detail"):
        text = re.sub(r"(?<![\w$])" + word + r"\b", lambda m: "$" + m.group(), text)
    return text


def main() -> None:
    """Replace only the generated dispatch region of the fresh C test."""
    text = TARGET.read_text()
    before, rest = text.split("// dispatch-begin\n")
    _, after = rest.split("// dispatch-end")
    generated = (
        before
        + "// dispatch-begin\n"
        + dispatch()
        + "\n        // dispatch-end"
        + after
    )
    formatted = subprocess.run(
        [
            shutil.which("rustfmt") or "/usr/bin/rustfmt",
            "--edition",
            "2024",
            "--emit",
            "stdout",
        ],
        input=generated,
        text=True,
        capture_output=True,
        check=True,
    ).stdout
    if "--check" in sys.argv:
        if text != formatted:
            message = (
                "fresh C dispatch is stale; run tools/sverif/write_fresh_c_test.py"
            )
            raise SystemExit(message)
    else:
        TARGET.write_text(formatted)


if __name__ == "__main__":
    main()
