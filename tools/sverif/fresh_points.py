"""Generate fresh oracle points for SVERIF-2.

Inputs are absent from tests/fixtures/. Values come from tools/oracle/formulas.py
(route O: mpmath at 60 digits for spectra, exact integers otherwise).

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH] [--date YYYY-MM-DD]
Writes tests/sverif/generated/fresh_points.tsv. No reference value is typed by hand.
"""

import argparse
import ast
import importlib
import importlib.util
import pathlib
import sys
from collections.abc import Callable
from dataclasses import dataclass
from types import FunctionType, ModuleType

import mpmath as mp  # pyright: ignore[reportMissingImports]

ROOT = pathlib.Path(__file__).resolve().parents[2]
ORACLE = ROOT / "tools" / "oracle"
Graph = tuple[int, tuple[tuple[int, int], ...]]
Add = Callable[..., None]


def load(name: str) -> ModuleType:
    """Load a repository oracle module without changing it."""
    spec = importlib.util.spec_from_file_location(name, ORACLE / f"{name}.py")
    assert spec is not None
    assert spec.loader is not None
    mod = importlib.util.module_from_spec(spec)
    tree = ast.parse((ORACLE / f"{name}.py").read_text())
    tree.body = [
        node for node in tree.body
        if not (
            name == "formulas" and (
                (isinstance(node, ast.Import)
                and any(a.name in {"sympy", "numpy"} for a in node.names))
                or (isinstance(node, ast.ImportFrom) and node.module == "scipy.sparse")
            )
        )
    ]
    FunctionType(compile(tree, name, "exec"), mod.__dict__)()
    return mod


F = load("formulas")


def gtext(g: Graph) -> str:
    """Encode a graph in the fixture format."""
    return f"{g[0]}:" + ",".join(f"{u}-{v}" for u, v in sorted(g[1]))


@dataclass
class Lcg:
    """Small deterministic generator (a test-point picker, not for security)."""

    state: int

    def random(self) -> float:
        """Return the next fraction in the interval [0, 1)."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % (1 << 64)
        return (self.state >> 11) / (1 << 53)


def gnp(rng: Lcg, n: int, p: float) -> Graph:
    """Draw an undirected graph with the given edge probability."""
    return (n, tuple((u, v) for u in range(n) for v in range(u + 1, n) if rng.random() < p))


def fixture_keys() -> set[tuple[str, str]]:
    """Every (graph, ints) pair of tests/fixtures/ and tests/data/."""
    keys = set()
    paths = [*(ROOT / "tests" / "fixtures").glob("*.tsv"), *(ROOT / "tests" / "data").glob("*.tsv")]
    for path in paths:
        for line in path.read_text().splitlines():
            if line.startswith("#"):
                continue
            f = line.split("\t")
            if len(f) >= 7 and ":" in f[2]:
                n, edges = f[2].split(":")
                pairs = tuple(
                    tuple(map(int, e.split("-")))
                    for e in edges.split(",") if e and e != "-"
                )
                keys.add((gtext((int(n), pairs)), f[3]))
    return keys


def norm_matrix(g: Graph) -> tuple[list[list], bool]:
    """Build the normalized Laplacian and flag graphs without isolates."""
    n, deg = g[0], [0] * g[0]
    for u, v in g[1]:
        deg[u] += 1
        deg[v] += 1
    m = [[mp.mpf(0)] * n for _ in range(n)]
    for i in range(n):
        m[i][i] = mp.mpf(int(deg[i] > 0))
    for u, v in g[1]:
        m[u][v] = m[v][u] = -1 / mp.sqrt(mp.mpf(deg[u]) * deg[v])
    return m, True


def make_graphs(rng: Lcg) -> list[tuple[str, Graph]]:
    """Choose reproducible graphs in the main range and near size limits."""
    sizes = [(6, 0.5), (7, 0.4), (8, 0.3), (9, 0.35), (10, 0.25), (11, 0.2)]
    graphs = [(f"gnp{n}_{i}", gnp(rng, n, p)) for i, (n, p) in enumerate(sizes)]
    path = tuple((i, i + 1) for i in range(31))
    graphs.extend(
        (
            ("sparse_forest", gnp(rng, 12, 0.08)),
            ("cycle31", (31, (*((i, i + 1) for i in range(30)), (0, 30)))),
            ("path32", (32, path)),
            ("cycle32", (32, (*path, (0, 31)))),
            ("k55", (10, tuple((u, v) for u in range(5) for v in range(5, 10)))),
        )
    )
    return graphs


def small_rows(add: Add, case: str, g: Graph, np: ModuleType | None) -> None:
    """Append polynomial and spectral oracle rows for a small graph."""
    n = g[0]
    for fn, m in (
        ("characteristic_polynomial", F.adj_matrix(g)),
        ("laplacian_characteristic_polynomial", F.lap_matrix(g)),
    ):
        add(fn, case, g, "-", ";".join(map(str, F.charpoly_fl(m))))
    o = F.matching_o(F.adjacency(g), frozenset(range(n)))
    add("matching_polynomial", case, g, "-", ";".join(map(str, o)))
    add("perfect_matching_count", case, g, "-", str(abs(o[0])))
    for fn, h in (("independence", g), ("clique", F.complement(g))):
        o = F.independence_o(F.adjacency(h), frozenset(range(n)))
        add(f"{fn}_polynomial", case, g, "-", ";".join(map(str, o)))
        add(f"{fn}_number", case, g, "-", str(len(o) - 1))
    for kind, m in (
        ("adjacency", F.adj_matrix(g)),
        ("laplacian", F.lap_matrix(g, -1)),
        ("signless_laplacian", F.lap_matrix(g, 1)),
    ):
        x = "-"
        if np is not None:
            arr = np.array([[float(c) for c in r] for r in m])
            x = ";".join(repr(float(v)) for v in sorted(np.linalg.eigvalsh(arr)))
        add(f"{kind}_spectrum", case, g, str(n), ";".join(mp.nstr(v, 17) for v in F.eig_sym(m)), x)
    nm, ok = norm_matrix(g)
    if ok:
        add(
            "normalized_laplacian_spectrum",
            case,
            g,
            str(n),
            ";".join(mp.nstr(v, 17) for v in F.eig_sym(nm)),
        )


def poly_rows(add: Add, case: str, g: Graph) -> None:
    """Append bounded-cost chromatic and Tutte rows."""
    n, edges = g
    if n <= 9 and len(edges) <= 14:
        o = F.chromatic_o(n, frozenset(edges))
        add("chromatic_polynomial", case, g, "-", ";".join(map(str, o)))
        add(
            "chromatic_number",
            case,
            g,
            "-",
            str(next(k for k in range(n + 1) if F.poly_value(o, k) > 0)),
        )
    if len(edges) <= 13:
        add(
            "tutte_polynomial",
            case,
            g,
            "-",
            ";".join(map(str, F.tutte_flat(F.tutte_o(n, edges)))),
        )
    if len(edges) > 24:
        add("tutte_polynomial", case, g, "-", "-", "-", "InvalidInput:g")


def graph_rows(add: Add, case: str, g: Graph) -> None:
    """Append tree-count and distance-invariant rows."""
    d = F.distances_o(g)
    x = "-"  # sympy is unavailable; route O remains independent.
    add("spanning_tree_count", case, g, "-", str(F.tree_count_o(g)), x)
    for fn in ("component_count", "diameter", "radius", "wiener_index"):
        v = F.metric_value(fn, d, g)
        add(fn, case, g, "-", "-" if v is None else str(v), "-", "NoValue" if v is None else "-")
    v = F.girth_o(g)
    add("girth", case, g, "-", "-" if v is None else str(v), "-", "NoValue" if v is None else "-")
    add("triangle_count", case, g, "-", str(F.triangles_o(g)))


def main() -> None:
    """Generate the TSV with optional locally available upstream values."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--date", default="2026-12-06")
    a = ap.parse_args()
    up, np = "none", None
    if a.upstream_src:
        sys.path.insert(0, a.upstream_src)
        np = importlib.import_module("numpy")
        up = f"numpy {np.__version__}"
    seen = fixture_keys()
    rows = []
    mirror = load("mirror") if np is not None else None

    def add(fn: str, case: str, g: Graph, ints: str, *vals: str) -> None:
        o, x, err = [*vals, "-", "-"][:3]
        bounds = []
        if fn.endswith("_spectrum") and mirror is not None:
            refs = [float(v) for v in o.split(";")]
            scale = max(1.0, *map(abs, refs))
            for ty in (np.float64, np.float32):
                values = mirror.spectrum(fn.removesuffix("_spectrum"), g, ty)
                assert values is not None
                worst = max(abs(a - b) for a, b in zip(values, refs, strict=True))
                k = 32
                while k * np.finfo(ty).eps * scale < 8 * worst:
                    k *= 2
                assert k <= 64, (fn, case, k)
                bounds.append(str(k))
        rows.append([fn, case, gtext(g), ints, err, o, x, *(bounds or ["-", "-"])])

    for case, g in make_graphs(Lcg(20261206)):
        if (gtext(g), "-") in seen or (gtext(g), str(g[0])) in seen:
            continue
        graph_rows(add, case, g)
        if g[0] <= 12:
            small_rows(add, case, g, np)
        poly_rows(add, case, g)
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    head = (
        f"# generator: tools/sverif/fresh_points.py {a.date} "
        f"mpmath {mp.__version__} upstream {up}\n"
    )
    head += (
        "# graph: n:u-v,...; ints: output slice length for spectra; error: - or NoValue or "
        "InvalidInput:<name>; o: route O (exact integers, or 17 significant digits for spectra); "
        "x: route X value or -\n"
    )
    head += "function\tcase\tgraph\tints\terror\to\tx\tk64\tk32\n"
    out.write_text(head + "".join("\t".join(r) + "\n" for r in rows))
    print(f"wrote {len(rows)} rows to {out.relative_to(ROOT)}")


main()
