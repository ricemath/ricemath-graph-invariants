import re
import subprocess
import sys

sys.path.insert(0, "tools")
import check_pages as cp  # noqa: E402

T = "docs/worker-notes/tmp/"
GO_NOTES = """## Technical notes

This part is for people who work on the package. Users do not need it.

- The package `go/` ports every public invariant of the Rust crate. It uses the Go standard library only and does not call the C library. Name map from Rust to Go, for every function and method: [docs/go.md](""" + cp.BASE + """docs/go.md).
- Other Go names that this page does not show: the graph builders (`GraphEmpty`, `GraphFromEdges`, `GraphPath`, `GraphCycle`, `GraphComplete`, `GraphCompleteBipartite`, `GraphStar`, `GraphWheel`, `GraphHypercube`, `GraphGrid`, `GraphPetersen`), the graph methods (`Order`, `Size`, `HasEdge`, `Neighbors`, `Degree`, `VertexSet`, `Complement`, `Edges`, `WithoutEdge`, `WithEdge`, `WithoutVertex`, `Contract`), and the constants `MaxVertices` (32), `MaxTutteEdges` (24) and `MaxDominationVertices` (24). The package has 61 invariant functions. This page shows the 27 functions of the core set.
- Limits: expensive recursions (chromatic, Tutte, matching, independence and domination) can take exponential time. The size limits are not promises of running time.
- Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product before the addition, so no processor fuses the two steps into one. Go `math` functions are not the Rust `libm` functions, so spectrum bits can differ.
- Tests: the Go tests replay the generated reference tables that the Rust tests also use. Property tests check graph families, identities, limits and error cases. `TestEveryRustFunctionHasAGoFunction` checks the function map. `TestDocsGoNamesEveryFunction` and `TestDocsGoHoldsTheExample` check docs/go.md. `TestReadmeExamplesRun` runs every example of this page and compares the output with the page.
- Gate steps for Go (from `go/`): `go build ./...`, `go vet ./...`, `gofumpt -l go` and `goimports -l go` (no output), `staticcheck ./...`, `golangci-lint run ./...`, `CGO_ENABLED=1 go test -race -count=1 ./...`, and cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- The cgo package `go/cgo` (import path `""" + "github.com/ricemath/ricemath-graph-invariants-rust/go/cgo" + """`, package `graphinvariantscgo`) calls the C library. Build the C library first: `cargo build --release -p ricemath-graph-invariants-capi`. It needs a C compiler. With `CGO_ENABLED=0` only the package comment is built. Choose pure Go by default. Choose cgo when you need the same spectrum bits as the Rust code.
- Ownership and concurrency: constants and sentinel errors are read-only. `Graph`, `IntPoly` and `TuttePoly` are value types, safe to share between goroutines. Use one `Edges` iterator from one goroutine. Errors are new values owned by the caller. Functions read their input, keep nothing and share no state, so concurrent calls are safe.
"""


def demote(text):
    return re.sub(r"^(#{2,3}) ", lambda m: m.group(1) + "# ", text, flags=re.M)


def go():
    body = open(T + "go.head").read().rstrip("\n")
    open("go/README.md", "w").write(body + "\n\n" + GO_NOTES + "\n" + cp.FOOTER + "\n")


def perl():
    old = subprocess.run(["git", "show", "HEAD:docs/perl.md"], capture_output=True, text=True).stdout
    parts = re.split(r"^## ", old, flags=re.M)
    keep = {}
    for p in parts[1:]:
        title, _, rest = p.partition("\n")
        keep[title] = rest
    notes = "## Technical notes\n\nThis part is for people who work on the module. Users do not need it.\n\n"
    for title in ("Why this route", "API", "Lint and tests"):
        notes += "### " + title + "\n" + demote(keep[title]).rstrip("\n") + "\n\n"
    notes = notes.replace("### API\n", "### API of the other functions and the graph class\n")
    notes += "### Where the pieces are\n\nThe module POD under [`perl/lib/`](" + cp.BASE + "perl/lib/) holds the contract of each module.\n"
    body = open(T + "perl.head").read().rstrip("\n")
    open("docs/perl.md", "w").write(body + "\n\n" + notes + "\n" + cp.FOOTER + "\n")


go()
perl()
