"""Writes csharp/src/Native.cs and csharp/src/GraphInvariants.cs from the C header.

Run from the repository root: python3 -I csharp/tools/gen_binding.py
"""
import re
from pathlib import Path

h = Path("capi/include/ricemath_graphinv.h").read_text()
FUNC_RE = r"/\* ([^*]*?) \*/\n(?:int32_t|const char \*) ?(rm_graphinv_\w+)\((.*?)\);"
funcs = [(m.group(2), m.group(1), m.group(3)) for m in re.finditer(FUNC_RE, h)]


class BindingError(Exception):
    """A header parameter that the generator does not know."""


def fill(template: str, *values: str) -> str:
    """Replace each percent-s marker of the template by one value, in order."""
    parts = template.split("%s")
    assert len(parts) == len(values) + 1
    out = parts[0]
    for v, part in zip(values, parts[1:], strict=True):
        out += v + part
    return out


def pas(n: str) -> str:
    """Return the PascalCase name of a C function."""
    return "".join(p.capitalize() for p in n.replace("rm_graphinv_", "").split("_"))


def ptype(p: str) -> tuple[str, str]:
    """Split a C parameter into its type and its name."""
    p = p.strip()
    t, name = re.match(r"(.*?)(\w+)$", p).groups()
    return t.strip().replace(" *", "*"), name


nat = []
pub = []
readme = []
NT = {
    "rm_graphinv_graph*": "NGraph", "rm_graphinv_poly*": "NPoly", "rm_graphinv_tutte*": "NTutte",
    "rm_graphinv_u128*": "NU128", "uint64_t*": "ulong", "uint32_t*": "uint", "int32_t*": "int",
    "size_t*": "nuint",
}
PN = {"d": "dimension", "r": "rows", "c": "columns", "a": "first", "b": "second"}
RT = {
    "rm_graphinv_graph*": ("Graph", "Graph.FromNative(res)"),
    "rm_graphinv_poly*": ("Poly", "Poly.FromNative(res)"),
    "rm_graphinv_tutte*": ("Tutte", "Tutte.FromNative(res)"),
    "rm_graphinv_u128*": ("UInt128", "new UInt128(res.hi, res.lo)"),
    "uint64_t*": ("ulong", "res"),
    "uint32_t*": ("uint", "res"),
    "int32_t*": ("bool", "res != 0"),
    "size_t*": ("int", "checked((int)res)"),
}

for name, doc, params in funcs:
    short = name.replace("rm_graphinv_", "")
    if short in ("error_kind", "error_kind_name"):
        reason = ("takes a numeric status code. C# never returns a status "
                  "code, so the exception carries the kind as an enum.")
        readme.append((name, None, doc, reason))
        continue
    if short == "version":
        pub.append("    /// <summary>Returns the core version.</summary>\n"
                   "    public static string Version() => "
                   "Marshal.PtrToStringUTF8(Native.rm_graphinv_version()) ?? string.Empty;\n")
        nat.append("    [LibraryImport(Lib)]\n"
                   "    internal static partial nint rm_graphinv_version();\n")
        readme.append((name, "string Version()", doc, None))
        continue
    ps = [ptype(p) for p in params.split(",")]
    is_f32 = short.endswith("_f32")
    base = short[:-4] if is_f32 else short
    spect = "spectrum" in short and "polynomial" not in short
    mm = "maximum_matching" in short
    fe = short == "graph_from_edges"
    nd = []
    for t, n in ps:
        if n == "detail":
            nd.append("ref NDetail detail")
        elif t == "const rm_graphinv_graph*":
            nd.append("in NGraph g")
        elif n == "out" and spect:
            nd.append(("float*" if t == "float*" else "double*") + " output")
        elif n == "out" and mm:
            nd.append("nuint* output")
        elif n == "out":
            nd.append("out " + NT[t] + " result")
        elif n == "count":
            nd.append("out nuint count")
        elif n in ("out_len", "edge_count"):
            nd.append("nuint " + n)
        elif t == "const size_t*":
            nd.append("nuint* edges")
        elif t == "size_t":
            nd.append("nuint " + n)
        elif t == "uint32_t":
            nd.append("uint " + n)
        else:
            raise BindingError((name, t, n))
    nat.append(fill("    [LibraryImport(Lib)]\n    internal static unsafe partial int %s(%s);\n",
                    name, ", ".join(nd)))
    if is_f32 and not spect:
        readme.append((name, None, doc, fill(
            "gives the same result as `%s`, so `%s` serves both names.", base, pas(base))))
        continue
    if spect:
        et = "float" if is_f32 else "double"
        code = fill("""    public static int %s(in Graph g, Span<%s> output)
    {
        NGraph ng = g.ToNative();
        NDetail det = default;
        %s dummy = 0;
        fixed (%s* p0 = output)
        {
            %s* p = p0 == null ? &dummy : p0;
            int st = Native.%s(in ng, p, (nuint)output.Length, out nuint cnt, ref det);
            Check(st, in det);
            return checked((int)cnt);
        }
    }
""", pas(base), et, et, et, et, name)
        pub.append(fill("    /// <summary>%s Returns the number of values written."
                        "</summary>\n", doc) + code)
        readme.append((name, fill("int %s(in Graph g, Span<%s> output)", pas(base), et), doc, None))
        continue
    if mm:
        code = fill("""    public static (int A, int B)[] MaximumMatching(in Graph g)
    {
        NGraph ng = g.ToNative();
        NDetail det = default;
        nuint* buf = stackalloc nuint[(2 * Graph.MaxVertices) + 2];
        int st = Native.%s(in ng, buf, (nuint)((Graph.MaxVertices / 2) + 1), out nuint cnt, \
ref det);
        Check(st, in det);
        var pairs = new (int A, int B)[(int)cnt];
        for (int i = 0; i < pairs.Length; i++) { pairs[i] = ((int)buf[2 * i], \
(int)buf[(2 * i) + 1]); }
        return pairs;
    }
""", name)
        pub.append(fill("    /// <summary>%s</summary>\n", doc) + code)
        readme.append((name, "(int A, int B)[] MaximumMatching(in Graph g)", doc, None))
        continue
    if fe:
        code = """    public static Graph GraphFromEdges(int n, ReadOnlySpan<int> edges)
    {
        if (edges.Length % 2 != 0) { throw RiceMathException.Argument("edges", \
"edges must hold pairs of endpoints"); }
        NDetail det = default;
        nuint[] e = new nuint[edges.Length + 1];
        for (int i = 0; i < edges.Length; i++) { e[i] = Size(edges[i], "edges"); }
        fixed (nuint* pe = e)
        {
            int st = Native.rm_graphinv_graph_from_edges(Size(n, "n"), pe, \
(nuint)(edges.Length / 2), \
out NGraph res, ref det);
            Check(st, in det);
            return Graph.FromNative(res);
        }
    }
"""
        pub.append(fill("    /// <summary>%s</summary>\n", doc) + code)
        readme.append((name, "Graph GraphFromEdges(int n, ReadOnlySpan<int> edges)", doc, None))
        continue
    sigp = []
    call = []
    pre = []
    outt = None
    for t, n in ps:
        if n == "detail":
            call.append("ref det")
        elif t == "const rm_graphinv_graph*":
            sigp.append("in Graph g")
            pre.append("NGraph ng = g.ToNative();")
            call.append("in ng")
        elif n == "out":
            outt = t
            call.append("out " + NT[t] + " res")
        elif t == "size_t":
            sigp.append("int " + PN.get(n, n))
            call.append(fill('Size(%s, "%s")', PN.get(n, n), n))
        elif t == "uint32_t":
            sigp.append("uint " + n)
            call.append(n)
        else:
            raise BindingError((name, t, n))
    if outt is None:
        raise BindingError((name, "no out parameter"))
    rtype, conv = RT[outt]
    pre.append("NDetail det = default;")
    code = fill(
        "    public static %s %s(%s)\n    {\n%s\n        int st = Native.%s(%s);\n"
        "        Check(st, in det);\n        return %s;\n    }\n",
        rtype, pas(short), ", ".join(sigp), "\n".join("        " + x for x in pre), name,
        ", ".join(call), conv)
    pub.append(fill("    /// <summary>%s</summary>\n", doc) + code)
    readme.append((name, fill("%s %s(%s)", rtype, pas(short), ", ".join(sigp)), doc, None))

HEAD = "// <auto-generated>From capi/include/ricemath_graphinv.h.</auto-generated>\n"
Path("csharp/src/Native.cs").write_text(HEAD + """\
using System.Runtime.InteropServices;

namespace RiceMath.GraphInvariants;

internal static partial class Native
{
    internal const string Lib = "ricemath_graph_invariants_capi";

""" + "\n".join(nat) + "}\n")
Path("csharp/src/GraphInvariants.cs").write_text(HEAD + """\
using System.Runtime.InteropServices;

namespace RiceMath.GraphInvariants;

/// <summary>Graph invariants of the RiceMath C library.</summary>
public static unsafe class GraphInvariants
{
    private static nuint Size(int value, string name)
    {
        if (value < 0) { throw RiceMathException.Argument(name, "value must not be negative"); }
        return (nuint)value;
    }

    private static void Check(int status, in NDetail detail)
    {
        if (status != 0) { throw RiceMathException.FromStatus(status, in detail); }
    }

""" + "\n".join(pub) + "}\n")
rows = "".join(fill("%s\t%s\t%s\t%s\n", name, sig or "", doc, reason or "")
               for name, sig, doc, reason in readme)
Path("csharp/tools/readme_rows.tsv").write_text(rows)
print(len(funcs), len(pub))
