"""Writes csharp/README.md from csharp/tools/readme_rows.tsv and docs/pages/functions.md.

Run from the repository root: python3 -I csharp/tools/gen_readme.py
"""
import importlib
import re
import sys
from pathlib import Path

sys.path.insert(0, "tools")
cp = importlib.import_module("check_pages")

root = Path()
ftext = (root / "docs/pages/functions.md").read_text()
parts = cp.HEAD.split(ftext)
ref = {}
for title, raw in zip(parts[1::2], parts[2::2], strict=False):
    body = re.split(r"^##[ \t]", raw, flags=re.MULTILINE)[0]
    fields = {}
    for key in ("In plain words", "Inputs", "Result", "It fails when"):
        m = re.search(r"\*\*" + key + r":\*\*[ \t]*(.*?)(?:\n[ \t]*\n|\Z)", body, re.DOTALL)
        if m:
            fields[key] = " ".join(m.group(1).split())
    for k in cp.keys(title):
        ref[k] = fields

rows_text = (root / "csharp/tools/readme_rows.tsv").read_text()
rows = [line.rstrip("\n").split("\t") for line in rows_text.splitlines()]
sections = []
skipped = []
seen = {}
for name, sig, doc, reason in rows:
    if not sig:
        skipped.append((name, reason))
        continue
    method = re.search(r"(\w+)\(", sig).group(1)
    if method in seen:
        seen[method] += [f"**C# overload:** `{sig}`.", ""]
        continue
    f = ref.get(cp.norm(method))
    out = [f"### {method}", ""]
    if f and "In plain words" in f:
        out += ["**In plain words:** " + f["In plain words"], ""]
        for key in ("Inputs", "Result", "It fails when"):
            if key in f:
                out += [f"**{key}:** " + f[key], ""]
    else:
        out += ["**In plain words:** " + doc, ""]
    out += [f"**C#:** `{sig}`.", ""]
    seen[method] = out

sections.extend("\n".join(out) for out in seen.values())
skip_lines = []
for name, reason in skipped:
    skip_lines.append(f"- `{name}`: {reason}")

head = f"""# C# and .NET graph invariants

{cp.LANGS}

This library counts trees, colourings, matchings and graph families. It measures distances
and gives matrix eigenvalues. A graph has at most 32 vertices. Exact results use 128-bit
integers. The assembly is `RiceMath.GraphInvariants`. It targets .NET 10 (`net10.0`).
It calls the RiceMath C library with source-generated P/Invoke and has no third-party package.
F# and Visual Basic call the same assembly.

## Install

Build the package from the source. These steps work today. Run them in a copy of the repository:

1. Build the C library: `cargo build --release -p ricemath-graph-invariants-capi`
2. Build the project: `dotnet build csharp/src/RiceMath.GraphInvariants.csproj`
3. In your project, add a reference to it:
   `dotnet add reference <path of the copy>/csharp/src/RiceMath.GraphInvariants.csproj`
4. Set the environment variable `RICEMATH_GRAPH_INVARIANTS_LIB` to the full path of the C library
   (see the file names below).

When the package is on NuGet, this command installs it:

```
dotnet add package RiceMath.GraphInvariants
```

The package has the C library inside, so you install nothing else. It has no package dependency.
It holds the C library in `runtimes/<rid>/native/` for these platforms:

- `linux-x64` and `linux-arm64`
- `osx-x64` and `osx-arm64`
- `win-x64`

`win-arm64` is not built: the C release workflows build no Windows Arm library. \
On that platform, build the C library
with `cargo build --release -p ricemath-graph-invariants-capi` and set the variable below.
To build the package from a source checkout, run `dotnet pack csharp/src` and see `csharp/check.sh`.

The assembly looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_GRAPH_INVARIANTS_LIB`.
2. The file `runtimes/<rid>/native/<file>` next to the assembly, for example
   `runtimes/linux-x64/native/libricemath_graph_invariants_capi.so`.
3. The system search path of your operating system.

The file is `libricemath_graph_invariants_capi.so` on Linux,
`libricemath_graph_invariants_capi.dylib` on macOS and `ricemath_graph_invariants_capi.dll`
on Windows. When no file is found, the error names the variable and the expected file name.

Calls can run on several threads at the same time. A `Graph` is an immutable value.
Use a separate output span for each call in progress.

## Quick start

```csharp
using RiceMath.GraphInvariants;

Graph petersen = GraphInvariants.GraphPetersen();
Console.WriteLine("SpanningTreeCount: " + GraphInvariants.SpanningTreeCount(petersen));
Console.WriteLine("ChromaticNumber: " + GraphInvariants.ChromaticNumber(petersen));
Console.WriteLine("Girth: " + GraphInvariants.Girth(petersen));
try
{{
    GraphInvariants.Diameter(GraphInvariants.GraphEmpty(0));
}}
catch (RiceMathException error)
{{
    Console.WriteLine("Diameter(empty): " + error.Kind + " | " + error.Field + " | " + \
error.Reason);
}}
```

```text
SpanningTreeCount: 2000
ChromaticNumber: 3
Girth: 5
Diameter(empty): NoValue |  | the graph has no vertices
```

The same calls in F#:

```fsharp
open RiceMath.GraphInvariants

let petersen = GraphInvariants.GraphPetersen()
printfn "SpanningTreeCount: %O" (GraphInvariants.SpanningTreeCount(petersen))
printfn "Girth: %d" (GraphInvariants.Girth(petersen))
try
    GraphInvariants.Diameter(GraphInvariants.GraphEmpty(0)) |> ignore
with :? RiceMathException as error ->
    printfn "Diameter(empty): %O" error.Kind
```

The same calls in Visual Basic:

```vb
Imports RiceMath.GraphInvariants

Module Example
    Sub Main()
        Dim petersen As Graph = GraphInvariants.GraphPetersen()
        Console.WriteLine("SpanningTreeCount: " & GraphInvariants.SpanningTreeCount(petersen)\
.ToString())
        Console.WriteLine("Girth: " & GraphInvariants.Girth(petersen))
        Try
            GraphInvariants.Diameter(GraphInvariants.GraphEmpty(0))
        Catch ex As RiceMathException
            Console.WriteLine("Diameter(empty): " & ex.Kind.ToString())
        End Try
    End Sub
End Module
```

## Errors and number types

A failed C call throws `RiceMathException`. No status number goes back to you.
`Kind` is an `ErrorKind` enum: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or
`UnknownError`. `Field` names the input at fault and `Reason` explains the error.
`ArgumentPosition` is the zero-based position of the argument, or null.
`Expected`, `Found` and `Index` are `ulong?`; `ExpectedValue` and `FoundValue` are `double?`.
A field is null when the C library gave no value for it. The process continues after an error,
and an output span stays unchanged when the C library rejects a call.

Exact counts use `UInt128`. A polynomial is a `Poly` with its signed coefficients, starting at
the constant term. A Tutte polynomial is a `Tutte` with its degrees and coefficients.
A `Graph` holds the number of vertices and 32 adjacency bitsets. `Center` and `Periphery`
return a bitset in a `uint`. Other counts and distances are `int` or `ulong`.
Units are counts or numbers of edges along paths. Spectra and polynomial coefficients have no
physical units.

## Functions

All methods below are static on `GraphInvariants`. Parameters named `g` take a `Graph`.
Vertex indices start at zero. Each spectrum method has an overload for `Span<double>` and
one for `Span<float>`; it returns the number of values written. `MaximumMatching` returns an
array of endpoint pairs. The C library has no callback and no solve function, so no
delegate is needed. Names that end in `_f32` for exact results give the same result as the
name without the suffix, and one method serves both.

These C functions have no method of their own, for the reason given:

{chr(10).join(skip_lines)}

"""

tail = """## Release notes

### 0.1.2

- First release of the C# and .NET binding for the C graph invariants library.
- Exact `UInt128` results, `double` and `float` spectra, and one exception type with the error kind.
- No third-party package.

Source and help: [C# package](https://github.com/ricemath/ricemath-graph-invariants/tree/main/csharp).

"""

(root / "csharp/README.md").write_text(head + "\n".join(sections) + "\n" + tail + cp.FOOTER + "\n")
