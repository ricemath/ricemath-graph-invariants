"""Builds the heads of go/README.md and docs/perl.md. Every example result comes from a real run."""
import json
import os
import re
import subprocess
import sys
import tempfile

R = os.getcwd()
sys.path.insert(0, R + "/tools")
import check_pages as cp  # noqa: E402

TMP = R + "/docs/worker-notes/tmp"
os.makedirs(TMP, exist_ok=True)
tempfile.tempdir = TMP
F = open(R + "/docs/pages/functions.md").read()
BASE = cp.BASE
GOMOD = "github.com/ricemath/ricemath-graph-invariants-rust/go"


def sec(name):
    m = re.search(r"^### " + re.escape(name) + r"\n(.*?)(?=^##)", F, re.M | re.S)
    b = m.group(1)

    def g(k):
        return re.search(r"\*\*" + k + r":\*\* (.*)", b).group(1)

    return dict(plain=g("In plain words"), inp=g("Inputs"), res=g("Result"), fail=g("It fails when"), method=g("Method"))


GR = {
    "C4": ("GraphCycle(4)", "cycle(4)"),
    "K3": ("GraphComplete(3)", "complete(3)"),
    "K4": ("GraphComplete(4)", "complete(4)"),
    "P4": ("GraphPath(4)", "path(4)"),
    "M2": ("GraphFromEdges(4, [][2]int{{0, 1}, {2, 3}})", "from_edges(4, [[0,1],[2,3]])"),
}
S = [
    ("adjacency_spectrum", "AdjacencySpectrum", "spec", "K3", "none"),
    ("laplacian_spectrum", "LaplacianSpectrum", "specmax", "K4", "none"),
    ("signless_laplacian_spectrum", "SignlessLaplacianSpectrum", "spec", "K3", "none"),
    ("normalized_laplacian_spectrum", "NormalizedLaplacianSpectrum", "specmax", "K3", "none"),
    ("spanning_tree_count", "SpanningTreeCount", "bigerr", "C4", "spanning trees"),
    ("characteristic_polynomial", "CharacteristicPolynomial", "polyerr", "C4", "none"),
    ("laplacian_characteristic_polynomial", "LaplacianCharacteristicPolynomial", "polyerr", "K3", "none"),
    ("chromatic_polynomial", "ChromaticPolynomial", "poly", "C4", "none"),
    ("chromatic_number", "ChromaticNumber", "int", "C4", "colours"),
    ("tutte_polynomial", "TuttePolynomial", "tutte", "K3", "none"),
    ("matching_polynomial", "MatchingPolynomial", "poly", "C4", "none"),
    ("perfect_matching_count", "PerfectMatchingCount", "big", "C4", "perfect matchings"),
    ("independence_polynomial", "IndependencePolynomial", "poly", "C4", "none"),
    ("clique_polynomial", "CliquePolynomial", "poly", "K3", "none"),
    ("independence_number", "IndependenceNumber", "int", "C4", "vertices"),
    ("clique_number", "CliqueNumber", "int", "K4", "vertices"),
    ("labeled_graph_count", "LabeledGraphCount", "count", 4, "graphs"),
    ("connected_labeled_graph_count", "ConnectedLabeledGraphCount", "count", 4, "graphs"),
    ("labeled_tree_count", "LabeledTreeCount", "count", 5, "trees"),
    ("unlabeled_graph_count", "UnlabeledGraphCount", "count", 5, "graphs"),
    ("unlabeled_tree_count", "UnlabeledTreeCount", "count", 10, "trees"),
    ("component_count", "ComponentCount", "int", "M2", "components"),
    ("diameter", "Diameter", "interr", "P4", "edges"),
    ("radius", "Radius", "interr", "P4", "edges"),
    ("wiener_index", "WienerIndex", "interr", "P4", "edges, summed over pairs"),
    ("girth", "Girth", "interr", "C4", "edges"),
    ("triangle_count", "TriangleCount", "int", "K4", "triangles"),
]
CHK = "if err != nil {\n\tfmt.Println(err)\n\treturn\n}\n"


def go_example(rust, go, kind, arg):
    if isinstance(arg, int):
        return f"n, err := graphinvariants.{go}({arg})\n" + CHK + "fmt.Println(n)\n"
    head = f"g, err := graphinvariants.{GR[arg][0]}\n" + CHK
    if kind == "specmax":
        return head + f"out := make([]float64, g.Order())\ncount, err := graphinvariants.{go}(&g, out)\n" + CHK + 'fmt.Printf("%d values, the largest is %.4f\\n", count, out[count-1])\n'
    if kind == "spec":
        return head + f"out := make([]float64, g.Order())\ncount, err := graphinvariants.{go}(&g, out)\n" + CHK + 'fmt.Printf("%d values: %.4f\\n", count, out)\n'
    if kind in ("bigerr", "interr"):
        return head + f"n, err := graphinvariants.{go}(&g)\n" + CHK + "fmt.Println(n)\n"
    if kind == "polyerr":
        return head + f"p, err := graphinvariants.{go}(&g)\n" + CHK + "fmt.Println(p.Coefficients())\n"
    if kind == "poly":
        return head + f"p := graphinvariants.{go}(&g)\nfmt.Println(p.Coefficients())\n"
    if kind in ("int", "big"):
        return head + f"fmt.Println(graphinvariants.{go}(&g))\n"
    return (
        head
        + f"p, err := graphinvariants.{go}(&g)\n"
        + CHK
        + "for i := 0; i <= p.XDegree(); i++ {\n\tfor j := 0; j <= p.YDegree(); j++ {\n\t\tif c := p.Coefficient(i, j); c != 0 {\n"
        + '\t\t\tfmt.Printf("%d * x^%d * y^%d\\n", c, i, j)\n\t\t}\n\t}\n}\n'
    )


def perl_example(rust, go, kind, arg):
    use = f"use strict;\nuse warnings;\n\nuse Math::RiceMath::GraphInvariants qw({rust});\n"
    if isinstance(arg, int):
        return use + f'\nprint {rust}({arg}), "\\n";\n'
    use += "use Math::RiceMath::GraphInvariants::Graph ();\n\n"
    use += f"my $g = Math::RiceMath::GraphInvariants::Graph->{GR[arg][1]};\n"
    if kind == "specmax":
        return use + f"my @out = (0) x $g->order;\nmy $count = {rust}( $g, \\@out );\n" + 'printf "%d values, the largest is %.4f\\n", $count, $out[-1];\n'
    if kind == "spec":
        return use + f"my @out = (0) x $g->order;\nmy $count = {rust}( $g, \\@out );\n" + 'print "$count values: ", join( q{ }, map { sprintf \'%.4f\', $_ } @out ), "\\n";\n'
    if kind in ("polyerr", "poly"):
        return use + f'print join( q{{ }}, @{{ {rust}($g)->coefficients }} ), "\\n";\n'
    if kind == "tutte":
        return use + f"my $p = {rust}($g);\nfor my $i ( 0 .. $p->x_degree ) {{\n    for my $j ( 0 .. $p->y_degree ) {{\n        my $c = $p->coefficient( $i, $j );\n" + '        print "$c * x^$i * y^$j\\n" if $c;\n    }\n}\n'
    return use + f'print {rust}($g), "\\n";\n'


def gomod(d):
    open(d + "/go.mod", "w").write(f"module docsrun\n\ngo 1.24\n\nrequire {GOMOD} v0.0.0\n\nreplace {GOMOD} => {R}/go\n")


ENV = {**os.environ, "GOFLAGS": "-mod=mod", "GOWORK": "off", "CGO_ENABLED": "0"}


def gorun(d):
    o = subprocess.run(["go", "run", "."], cwd=d, capture_output=True, text=True, env=ENV)
    if o.returncode:
        sys.exit(o.stderr)
    return o.stdout


def gorun_bodies(bodies):
    d = tempfile.mkdtemp()
    gomod(d)
    src = f'package main\n\nimport (\n\t"errors"\n\t"fmt"\n\n\tgraphinvariants "{GOMOD}"\n)\n\nvar _ = errors.Is\n\n'
    for i, b in enumerate(bodies):
        src += f"func ex{i}() {{\n" + "".join("\t" + x + "\n" if x else "\n" for x in b.splitlines()) + "}\n\n"
    src += "func main() {\n" + "".join(f'\tfmt.Println("=== {i}")\n\tex{i}()\n' for i in range(len(bodies))) + "}\n"
    open(d + "/main.go", "w").write(src)
    return re.split(r"^=== \d+\n", gorun(d), flags=re.M)[1:]


def gorun_full(prog):
    d = tempfile.mkdtemp()
    gomod(d)
    open(d + "/main.go", "w").write(prog)
    return gorun(d)


def perlrun(code):
    d = tempfile.mkdtemp()
    open(d + "/x.pl", "w").write(code)
    o = subprocess.run(["perl", f"-I{R}/perl/lib", d + "/x.pl"], capture_output=True, text=True)
    if o.returncode:
        sys.exit(o.stderr)
    return o.stdout


def imp():
    return 'import (\n\t"fmt"\n\n\tgraphinvariants "' + GOMOD + '"\n)\n'


GO_Q1 = (
    "package main\n\n" + imp() + "\nfunc main() {\n\tg, err := graphinvariants.GraphCycle(4)\n\tif err != nil {\n\t\tfmt.Println(err)\n\t\treturn\n\t}\n"
    "\ttrees, err := graphinvariants.SpanningTreeCount(&g)\n\tif err != nil {\n\t\tfmt.Println(err)\n\t\treturn\n\t}\n"
    "\td, err := graphinvariants.Diameter(&g)\n\tif err != nil {\n\t\tfmt.Println(err)\n\t\treturn\n\t}\n"
    '\tfmt.Println("spanning trees:", trees)\n\tfmt.Println("diameter:", d)\n}\n'
)
GO_Q2 = (
    'package main\n\nimport (\n\t"errors"\n\t"fmt"\n\n\tgraphinvariants "' + GOMOD + '"\n)\n\nfunc main() {\n'
    "\tg, err := graphinvariants.GraphComplete(32)\n\tif err != nil {\n\t\tfmt.Println(err)\n\t\treturn\n\t}\n"
    "\t_, err = graphinvariants.SpanningTreeCount(&g)\n"
    '\tfmt.Println("error:", err)\n\tfmt.Println("no value:", errors.Is(err, graphinvariants.ErrNoValue))\n'
    "\tvar detail *graphinvariants.NoValueError\n\tif errors.As(err, &detail) {\n\t\tfmt.Println(\"reason:\", detail.Reason)\n\t}\n}\n"
)


def limits(txt):
    m = re.search(r"(\d+ to \d+ (?:vertices|edges)|from \d+ to \d+)", txt)
    return m.group(1) if m else "none"


def build(lang):
    L = lang == "go"
    ex = {s[0]: (go_example if L else perl_example)(*s[:4]) for s in S}
    if L:
        outs = dict(zip([s[0] for s in S], gorun_bodies([ex[s[0]] for s in S])))
    else:
        outs = {s[0]: perlrun(ex[s[0]]) for s in S}
    t = []
    A = t.append
    mod = "graphinvariants" if L else "Math::RiceMath::GraphInvariants"
    A(f"# {mod}, for {'Go' if L else 'Perl'}\n\n{cp.LANGS}\n")
    A(re.search(r"## In plain words\n\n(.*?)\n\n## Words", F, re.S).group(1) + "\n")
    wk = re.search(r"## Words to know\n\n(.*?)\n\nEach function", F, re.S).group(0)
    A(wk.replace("\n\nEach function", "\n\nEach function") + " In this page, a polynomial is a list of whole-number coefficients from the constant term upward.\n")
    if L:
        A(f"""## Install

The package is not on a registry. `go get` does not work yet. Build it from a checkout of the repository.

- **Go version:** Go 1.24 or newer.
- **Platforms:** the pure Go package builds for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x. It needs no C compiler and no other Go module.
- **Steps:** clone the repository. In your own `go.mod`, add a `require` line and a `replace` line that points to the `go/` folder of the clone.

```gomod
require {GOMOD} v0.0.0

replace {GOMOD} => ../ricemath-graph-invariants/go
```

Change the path after `=>` to the `go/` folder of your clone. The import line is:

```go
import graphinvariants "{GOMOD}"
```
""")
    else:
        A("""## Install

The module is not on CPAN. Build and use it from a checkout of the repository. It is pure Perl, so it needs no compiler and no other module.

- **Perl version:** Perl 5.20 or newer, on any platform that runs Perl.
- **Version of the module:** 0.1.1.

To use it without installing, run this from the root of the clone:

```sh
perl -Iperl/lib perl/examples/example.pl
```

To install it, run these commands inside a clean copy of the `perl/` folder. `make install` writes into the prefix that you choose. Then add `lib/perl5` of that prefix to `PERL5LIB`.

```sh
perl Makefile.PL INSTALL_BASE="$HOME/perl5"
make
make install
```

Nothing is imported by default. Name each function that you need:

```perl
use Math::RiceMath::GraphInvariants qw(spanning_tree_count diameter);
use Math::RiceMath::GraphInvariants::Graph ();
```
""")
    if L:
        o1, o2 = gorun_full(GO_Q1), gorun_full(GO_Q2)
        A("## Quick start\n\nThis program gets two results for a ring of 4 towns.\n\n```go\n" + GO_Q1 + "```\n\n```text\n" + o1 + "```\n\nThis program shows an error. A complete graph on 32 vertices has more spanning trees than a 128-bit whole number can hold.\n\n```go\n" + GO_Q2 + "```\n\n```text\n" + o2 + "```\n")
    else:
        code = open(R + "/perl/examples/example.pl").read()
        A("## Quick start\n\nThis program gets four results for a ring of 4 towns. At the end, it catches an error: the diameter of a graph with no vertices has no value. The program is the file [`perl/examples/example.pl`](" + BASE + "perl/examples/example.pl).\n\n```perl\n" + code + "```\n\n<!-- expected output of perl/examples/example.pl -->\n```text\n" + perlrun(code) + "```\n")
    idx = ["| Function | What it gives |", "|---|---|"]
    for s in S:
        nm = s[1] if L else s[0]
        idx.append(f"| [`{nm}`](#{nm.lower()}) | {sec(s[0])['plain'].split('. ')[0].rstrip('.')}. |")
    A("## Functions\n\nA graph has at most 32 vertices. This table is the index. Each name links to its section.\n\n" + "\n".join(idx) + "\n")
    if L:
        A("Build a graph first with a constructor, for example `graphinvariants.GraphCycle(4)`. A constructor returns `(Graph, error)`. Pass the graph to a function as `&g`.\n")
    else:
        A("Build a graph first with a constructor of the class `Math::RiceMath::GraphInvariants::Graph`, for example `Math::RiceMath::GraphInvariants::Graph->cycle(4)`. Pass the graph object to a function.\n")
    IP = "`ErrInvalidInput`" if L else "`InvalidInput`"
    NV = "`ErrNoValue`" if L else "`NoValue`"
    for rust, go, kind, arg, unit in S:
        d = sec(rust)
        nm = go if L else rust
        rows = []
        if isinstance(arg, int):
            rows.append(("n", "`int`" if L else "integer", "vertices", "the number of vertices", limits(d["inp"])))
        else:
            meaning = re.sub(r"^`g`: ", "", d["inp"]).split(".")[0]
            rows.append(("g", "`*Graph`" if L else "`Graph` object", "none", meaning, limits(d["inp"])))
        if kind in ("spec", "specmax"):
            rows.append(("out", "`[]float32` or `[]float64`" if L else "array reference of numbers", "none", "the array that gets the eigenvalues", "at least as many slots as vertices"))
        if L:
            rt = {"spec": "(int, error)", "specmax": "(int, error)", "bigerr": "(*big.Int, error)", "polyerr": "(IntPoly, error)", "poly": "IntPoly", "int": "int", "big": "*big.Int", "count": "(*big.Int, error)", "interr": "(int, error)", "tutte": "(TuttePoly, error)"}[kind]
            if go == "WienerIndex":
                rt = "(uint64, error)"
            if go == "TriangleCount":
                rt = "uint64"
            ca = "n int" if isinstance(arg, int) else ("g *Graph, out []T" if kind in ("spec", "specmax") else "g *Graph")
            call = f"`func {go}{'[T Float]' if kind in ('spec', 'specmax') else ''}({ca}) {rt}`"
            rtype = f"`{rt}`"
        else:
            rtype = {"spec": "integer", "specmax": "integer", "bigerr": "exact integer", "polyerr": "`IntPoly` object", "poly": "`IntPoly` object", "int": "integer", "big": "exact integer", "count": "exact integer (`Math::BigInt` when large)", "interr": "integer", "tutte": "`TuttePoly` object"}[kind]
            a = "$n" if isinstance(arg, int) else ("$g, \\@out" if kind in ("spec", "specmax") else "$g")
            call = f"`{rust}({a})`, after `use Math::RiceMath::GraphInvariants qw({rust});`"
            rt = ""
        if "never fails" in d["fail"]:
            errs = "This function gives no error for a valid graph."
        else:
            if kind in ("spec", "specmax"):
                ks = [(IP, "`out` is too short", "Pass an array with at least as many slots as vertices."), (NV, "the method does not settle after 64 sweeps", "The graph gives no result. Try a different graph.")]
            elif kind == "count":
                ks = [(IP, f"`n` is above {limits(d['inp']).split()[-1]}", f"Use `n` from {limits(d['inp']).replace('from ', '')}.")]
            elif kind == "tutte":
                ks = [(IP, "the graph has more than 24 edges", "Use a graph with at most 24 edges.")]
            elif kind in ("bigerr", "polyerr"):
                ks = [(NV, "the result does not fit in a 128-bit whole number", "Use a smaller graph.")]
            else:
                ks = [(NV, d["fail"].rstrip("."), "Use a graph that is not empty and is connected." if rust != "girth" else "Use a graph that has a cycle.")]
            errs = "\n" + "\n".join(f"  - {k}: {c}. {f}" for k, c, f in ks)
        extra = ""
        if kind in ("poly", "polyerr"):
            extra = " The coefficients run from the constant term upward. `IntPoly` has " + ("the methods `Coefficients`, `Coefficient(k)`, `Degree` and `Evaluate`." if L else "the methods `coefficients` (an array reference of decimal strings), `coefficient($k)`, `degree` and `evaluate($x)`.")
        if kind == "tutte":
            extra = " `TuttePoly` has " + ("the methods `Coefficient(i, j)` (a `uint64`, the coefficient of x^i y^j), `XDegree` and `YDegree`." if L else "the methods `coefficient($i, $j)` (the coefficient of x^i y^j), `x_degree` and `y_degree`.")
        if kind in ("spec", "specmax"):
            extra = ("" if "`out`" in d["res"] else " The values are in `out`, from low to high.") + (" For single precision, pass `make([]float32, g.Order())`. All the steps then use `float32`." if L else " Perl has no single-precision mode: all values are double-precision numbers.")
        A(f"### `{nm}`\n")
        A(f"- **In plain words:** {d['plain']}\n")
        A(f"- **Call:** {call}\n")
        A("- **Inputs:**\n\n  | Name | Type | Unit | Meaning | Limits |\n  |---|---|---|---|---|\n" + "\n".join(f"  | `{a}` | {b} | {c} | {m} | {lm} |" for a, b, c, m, lm in rows) + "\n")
        A(f"- **Result:** {rtype}, unit: {unit}. {d['res']}{extra}\n")
        A(f"- **Errors:**{errs}\n" if errs.startswith("\n") else f"- **Errors:** {errs}\n")
        A("- **Example:**\n\n" + ("```go\n" if L else "```perl\n") + ex[rust] + "```\n\n```text\n" + outs[rust] + "```\n")
        A(f"- **Method:** {d['method']}\n")
    sp = json.load(open(R + "/docs/validation-report.json"))
    mx = max(sp[k]["max_o_error_eps_scale"] for k in sp if "spectrum" in k and k.endswith("f64"))
    mx32 = max(sp[k]["max_o_error_eps_scale"] for k in sp if "spectrum" in k and k.endswith("f32"))
    if L:
        A("""## Errors

Errors use the standard Go `error` value. There are two kinds. Each has a sentinel value and a detail type:

| Sentinel | Detail type | Fields | Text |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | `invalid input {name}: {reason}` |
| `ErrNoValue` | `*NoValueError` | `Reason` | `no value: {reason}` |

- **Invalid input:** an argument is wrong. Examples: a graph size above the limit, a bad edge list, an output slice that is too short, or a number out of range. Correct the argument.
- **No value:** the input is valid, but the answer does not exist or does not fit. Examples: an integer overflow, a disconnected graph for a distance, or a graph with no cycle for the girth.

Test the kind with `errors.Is`. Read the fields with `errors.As` and a pointer to a detail pointer. Both work through wrapping with `fmt.Errorf("context: %w", err)`:

```go
if errors.Is(err, graphinvariants.ErrNoValue) {
	// the answer does not exist or does not fit
}
var detail *graphinvariants.InvalidInputError
if errors.As(err, &detail) {
	fmt.Println(detail.Name, detail.Reason)
}
```

The Quick start has a complete program for an error. A graph with no vertices has zero spanning trees. Its characteristic polynomial is 1.

## Number types

- **Counts and exact results:** `*big.Int` from `math/big`. Use its methods. Do not turn a large result into a float.
- **Small counts:** `int` or `uint64`, for example the vertex count and the Wiener index.
- **Polynomials:** `IntPoly` has signed 128-bit coefficients, kept as `*big.Int`, from the constant term upward. `TuttePoly` has `uint64` coefficients.
- **Spectra:** `float32` or `float64`, the type of the slice that you pass.
- **Graphs:** `Graph` is a value type. Edits return a copy. A graph has at most 32 vertices (`MaxVertices`).
""")
        A(f"""## Accuracy

- **Exact results** are whole numbers or whole-number polynomials. The tests compare them with reference values from other tools. They must be equal.
- **Spectra** are decimal numbers. The tests compare them with values from high-precision tools. The largest error was {mx} (double precision) and {mx32} (single precision), in units of machine epsilon times the size of the matrix values. The test limit is 64 of these units.
- The Go tests keep every result inside the same limit. Go uses its own maths library, so the last bits of a spectrum can differ from those of other languages. Compare spectra with a bound, not with `==`.
""")
        A(f"""## Release notes

Newest first. This list shows what a Go user can see. The full list is in [CHANGELOG.md]({BASE}CHANGELOG.md).

- **Unreleased:** the Go package `graphinvariants` is in the repository. It has all the functions, the graph builders, `IntPoly` and `TuttePoly`, the two error kinds, and spectra in `float32` and `float64`. Build it from a checkout. No registry has it.
""")
    else:
        A("""## Errors

Fallible calls throw an object. Its class derives from `Math::RiceMath::GraphInvariants::Error`. Catch it with `eval`, and read `$@` at once. Test the class with `ref` and `->isa`. The object turns into its message text when you print it.

| Class | Fields | Cause and correction |
|---|---|---|
| `Math::RiceMath::GraphInvariants::Error::InvalidInput` | `kind` (`InvalidInput`), `message`, `name`, `reason` | An argument is wrong: a bad size, a loop, a repeated edge, or an output array that is too short. Correct the argument. |
| `Math::RiceMath::GraphInvariants::Error::NoValue` | `kind` (`NoValue`), `message`, `reason` | The answer does not exist or does not fit: a missing distance or cycle, an integer overflow, or a Jacobi run that does not settle in 64 sweeps. Change the graph. |

```perl
my $graph = Math::RiceMath::GraphInvariants::Graph->empty(0);
my $ok    = eval { diameter($graph); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::GraphInvariants::Error::NoValue') ) {
        print 'No value: ', $error->reason, "\\n";
    }
}
```

The Quick start has a complete program that catches an error. The empty graph has characteristic, independence and matching polynomial 1, and spanning tree count 0.

## Number types

- **Exact counts:** Perl scalars, or `Math::BigInt` objects when the number is large. Print them with `"$value"` or `%s` to keep all digits. Do not turn them into floats.
- **Polynomials:** `IntPoly` has signed 128-bit coefficients, from the constant term upward. `coefficients` gives decimal strings. `TuttePoly` has coefficients up to 64 bits.
- **Spectra:** Perl floating-point numbers (double precision). Perl has no single-precision mode.
- **Graphs:** at most 32 vertices. Bitsets use bit v for vertex v.
""")
        A(f"""## Accuracy

- **Exact results** keep the 128-bit limits of the reference code. The tests compare them with reference values from other tools. They must be equal.
- **Spectra** use Perl floating-point arithmetic and square roots. The tests compare the reference code with values from high-precision tools. The largest error was {mx} in units of machine epsilon times the size of the matrix values. The test limit is 64 of these units. Compare Perl spectra with a bound, not with `==`.
""")
        A(f"""## Release notes

Newest first. This list shows what a Perl user can see. The full list is in [CHANGELOG.md]({BASE}CHANGELOG.md).

- **Unreleased:** the module `Math::RiceMath::GraphInvariants` 0.1.1 is in the repository. It is pure Perl and has all the functions, the graph builders, `IntPoly` and `TuttePoly`, and the two error classes. Build it from a checkout. CPAN does not have it.
""")
    A(f"## Help\n\nTo report a fault or ask a question, use the [issues page]({BASE.replace('/blob/main/', '/issues')}).\n")
    return "\n".join(t)


if __name__ == "__main__":
    open(TMP + "/" + sys.argv[1] + ".head", "w").write(build(sys.argv[1]))
