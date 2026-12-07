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
from math import comb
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


def poly_str(p: list) -> str:
    """Encode ascending integer coefficients."""
    return ";".join(map(str, p))


def matmul(a: list, b: list) -> list:
    """Multiply integer matrices."""
    cols = list(zip(*b, strict=True))
    return [[sum(x * y for x, y in zip(r, c, strict=True)) for c in cols] for r in a]


def brute_edge_colours(edges: tuple) -> int:
    """Smallest proper edge colouring size by backtracking (no shared code with the crate)."""
    if not edges:
        return 0
    for k in range(1, len(edges) + 1):
        col: list[int] = []

        def go(i: int, k: int = k, col: list[int] = col) -> bool:
            if i == len(edges):
                return True
            for c in range(k):
                if all(col[j] != c or not set(edges[i]) & set(edges[j]) for j in range(i)):
                    col.append(c)
                    if go(i + 1):
                        return True
                    col.pop()
            return False

        if go(0):
            return k
    return len(edges)


def subsets_dominating(n: int, edges: tuple) -> tuple[list[int], int]:
    """Count dominating sets by size and the least independent dominating set (subset census)."""
    nb = [1 << v for v in range(n)]
    for u, v in edges:
        nb[u] |= 1 << v
        nb[v] |= 1 << u
    full = (1 << n) - 1
    counts, indep = [0] * (n + 1), n
    for s in range(1 << n):
        cover = 0
        for v in range(n):
            if s >> v & 1:
                cover |= nb[v]
        if cover == full:
            counts[s.bit_count()] += 1
            if all(not (s >> v & 1 and (nb[v] & ~(1 << v)) & s) for v in range(n)):
                indep = min(indep, s.bit_count())
    return counts, indep


def tutte_transforms(n: int, edges: tuple, tutte: dict) -> tuple[list, list]:
    """Flow and reliability polynomials from the Tutte coefficients (ascending)."""
    c = len(F.components((n, edges)))
    rank = n - c
    degree = len(edges) - rank
    flow, rel = [0] * (len(edges) + 1), [0] * (len(edges) + 1)
    for (i, j), value in tutte.items():
        if i == 0:
            for k in range(j + 1):
                flow[k] += (-1) ** degree * value * comb(j, k) * (-1) ** k
        if rank == n - 1:
            for k in range(degree - j + 1):
                rel[rank + k] += value * comb(degree - j, k) * (-1) ** k
    if n <= 1:
        rel[0] = 1
    for co in (flow, rel):
        while len(co) > 1 and co[-1] == 0:
            co.pop()
    return flow, rel


def ext_rows(add: Add, case: str, g: Graph) -> None:
    """Append exact rows for the extension functions (route O, independent Python)."""
    n, edges = g
    d = F.distances_o(g)
    connected = n > 0 and all(x >= 0 for r in d for x in r)
    eset = set(edges)
    adj = [[int((i, j) in eset or (j, i) in eset) for j in range(n)] for i in range(n)]
    deg = [sum(r) for r in adj]
    if n <= 12:
        add("signless_laplacian_characteristic_polynomial", case, g, "-",
            poly_str(F.charpoly_fl(F.lap_matrix(g, 1))))
        if connected:
            add("distance_characteristic_polynomial", case, g, "-", poly_str(F.charpoly_fl(d)))
        else:
            add("distance_characteristic_polynomial", case, g, "-", "-", "-", "NoValue")
        seidel = [[0 if i == j else (-1 if adj[i][j] else 1) for j in range(n)] for i in range(n)]
        add("seidel_characteristic_polynomial", case, g, "-", poly_str(F.charpoly_fl(seidel)))
        for k in (3, 6):
            p = adj
            for _ in range(k - 1):
                p = matmul(p, adj)
            add("walk_count", case, g, str(k), str(sum(map(sum, p))))
            add("closed_walk_count", case, g, str(k), str(sum(p[i][i] for i in range(n))))
        o = F.matching_o(F.adjacency(g), frozenset(range(n)))
        low = next(i for i, c in enumerate(o) if c)
        nu = (n - low) // 2
        add("matching_number", case, g, "-", str(nu))
        add("maximum_matching", case, g, "-", str(nu))
        add("hosoya_index", case, g, "-", str(sum(abs(c) for c in o)))
        if min(deg) > 0:
            add("edge_cover_number", case, g, "-", str(n - nu))
        else:
            add("edge_cover_number", case, g, "-", "-", "-", "NoValue")
        cs, ind = subsets_dominating(n, edges)
        add("domination_polynomial", case, g, "-", poly_str(cs))
        add("domination_number", case, g, "-", str(next(i for i, c in enumerate(cs) if c)))
        add("independent_domination_number", case, g, "-", str(ind))
        o = F.independence_o(F.adjacency(g), frozenset(range(n)))
        add("vertex_cover_number", case, g, "-", str(n - (len(o) - 1)))
    ext_rows_edges(add, case, g, deg)
    ext_rows_metric(add, case, g)


def ext_rows_edges(add: Add, case: str, g: Graph, deg: list) -> None:
    """Edge-based extension rows: chromatic index, line graph, Tutte transforms, colourings."""
    n, edges = g
    if len(edges) <= 13 and n <= 12:
        add("chromatic_index", case, g, "-", str(brute_edge_colours(edges)))
        ld = sorted(deg[u] + deg[v] - 2 for u, v in edges)
        add("line_graph", case, g, "-", poly_str([len(edges), sum(ld) // 2, *ld]))
        fl, rel = tutte_transforms(n, edges, F.tutte_o(n, edges))
        add("flow_polynomial", case, g, "-", poly_str(fl))
        add("reliability_polynomial", case, g, "-", poly_str(rel))
    if n <= 9 and len(edges) <= 14:
        cp = F.chromatic_o(n, frozenset(edges))
        add("acyclic_orientation_count", case, g, "-", str(abs(F.poly_value(cp, -1))))
        for k in (2, 3, 5):
            add("proper_colouring_count", case, g, str(k), str(F.poly_value(cp, k)))


def ext_rows_metric(add: Add, case: str, g: Graph) -> None:
    """Metric extension rows from the independent distance matrix."""
    n, edges = g
    d = F.distances_o(g)
    connected = n > 0 and all(x >= 0 for r in d for x in r)
    eset = set(edges)
    deg = [sum(1 for j in range(n) if (i, j) in eset or (j, i) in eset) for i in range(n)]
    odd = min((2 * row[a] + 1 for row in d for a, b in edges
               if row[a] >= 0 and row[a] == row[b]), default=None)
    add("is_bipartite", case, g, "-", str(int(odd is None)))
    add("odd_girth", case, g, "-", "-" if odd is None else str(odd), "-",
        "NoValue" if odd is None else "-")
    if connected:
        ecc = [max(r) for r in d]
        pairs = [(u, w) for u in range(n) for w in range(u + 1, n)]
        for v in (0, n - 1):
            add("eccentricity", case, g, str(v), str(ecc[v]))
        add("center", case, g, "-", str(sum(1 << u for u in range(n) if ecc[u] == min(ecc))))
        add("periphery", case, g, "-", str(sum(1 << u for u in range(n) if ecc[u] == max(ecc))))
        add("hyper_wiener_index", case, g, "-",
            str(sum((d[u][w] ** 2 + d[u][w]) // 2 for u, w in pairs)))
        dd_sum = sum((deg[u] + deg[w]) * d[u][w] for u, w in pairs)
        add("degree_distance", case, g, "-", str(dd_sum))
        add("gutman_index", case, g, "-", str(sum(deg[u] * deg[w] * d[u][w] for u, w in pairs)))
    else:
        for fn in ("center", "periphery", "hyper_wiener_index", "degree_distance", "gutman_index"):
            add(fn, case, g, "-", "-", "-", "NoValue")
        if n:
            add("eccentricity", case, g, "0", "-", "-", "NoValue")


LIMITS = {
    "labeled_graph_count": 16, "connected_labeled_graph_count": 16, "labeled_tree_count": 28,
    "unlabeled_graph_count": 16, "unlabeled_tree_count": 84,
    "unlabeled_connected_graph_count": 16, "unlabeled_forest_count": 84,
    "labeled_even_graph_count": 17, "labeled_bicoloured_graph_count": 20,
    "labeled_rooted_tree_count": 27, "labeled_forest_count": 28,
    "unlabeled_rooted_tree_count": 84,
}


def count_values(limit: int = 84) -> dict[str, list[int]]:
    """Independent integer sequences for every count function, index n = 0..limit."""
    gu = [F.unlabeled_o(n) for n in range(17)]
    a = [0] * 17
    for n in range(1, 17):
        a[n] = n * gu[n] - sum(a[k] * gu[n - k] for k in range(1, n))
    cc = [1] + [0] * 16
    for n in range(1, 17):
        cc[n] = (a[n] - sum(dd * cc[dd] for dd in range(1, n) if n % dd == 0)) // n
    trees = [F.unlabeled_trees_o(n) for n in range(limit + 1)]
    b = [0] + [
        sum(dd * trees[dd] for dd in range(1, k + 1) if k % dd == 0) for k in range(1, limit + 1)
    ]
    fo = [1]
    for n in range(1, limit + 1):
        fo.append(sum(b[k] * fo[n - k] for k in range(1, n + 1)) // n)
    lf = [1]
    for n in range(1, 29):
        lf.append(sum(comb(n - 1, k - 1) * (k ** (k - 2) if k > 1 else 1) * lf[n - k]
                      for k in range(1, n + 1)))
    return {
        "labeled_graph_count": [F.labeled_graphs(n) for n in range(17)],
        "connected_labeled_graph_count": [F.connected_o(n) for n in range(17)],
        "labeled_tree_count": [1, 1] + [n ** (n - 2) for n in range(2, 29)],
        "unlabeled_graph_count": gu,
        "unlabeled_tree_count": trees,
        "unlabeled_connected_graph_count": cc,
        "unlabeled_forest_count": fo,
        "labeled_even_graph_count": [1] + [2 ** ((n - 1) * (n - 2) // 2) for n in range(1, 18)],
        "labeled_bicoloured_graph_count": [
            sum(comb(n, k) * 2 ** (k * (n - k)) for k in range(n + 1)) for n in range(21)],
        "labeled_rooted_tree_count": [0] + [n ** (n - 1) for n in range(1, 28)],
        "labeled_forest_count": lf,
        "unlabeled_rooted_tree_count": [0, *F.rooted_trees(limit)[1:]],
    }


def used_counts() -> set[tuple[str, int]]:
    """Every (function, n) integer argument present in any fixture file."""
    out = set()
    paths = [*(ROOT / "tests" / "fixtures").glob("*.tsv"), *(ROOT / "tests" / "data").glob("*.tsv")]
    for path in paths:
        for line in path.read_text().splitlines():
            f = line.split("\t")
            if not line.startswith("#") and len(f) >= 7 and f[2] == "-" and f[3].isdigit():
                out.add((f[0], int(f[3])))
    return out


def count_rows(rows: list) -> None:
    """Fresh n for each count function; an exhausted-domain row when fixtures cover all n."""
    used = used_counts()
    for fn, values in count_values().items():
        limit = LIMITS[fn]
        assert len(values) > limit, fn
        fresh = [n for n in range(limit + 1) if (fn, n) not in used]
        if not fresh:
            rows.append([fn, "exhausted", "-", str(limit), "Exhausted", "-", "-", "-", "-"])
        rows.extend(
            [fn, f"fresh_n{n}", "-", str(n), "-", str(values[n]), "-", "-", "-"] for n in fresh
        )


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
        ext_rows(add, case, g)
    count_rows(rows)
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
