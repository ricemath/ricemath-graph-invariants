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
from fractions import Fraction
from itertools import combinations
from math import comb, factorial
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

# ---------------------------------------------------------------- route S and route X


def principal_minor_poly(m: list) -> str:
    """det(x I - m) by the principal minor census (route S, a vertex-subset method)."""
    n = len(m)
    co = [0] * (n + 1)
    co[n] = 1
    for size in range(1, n + 1):
        total = 0
        for sub in combinations(range(n), size):
            total += F.det_fraction([[m[i][j] for j in sub] for i in sub])
        co[n - size] = (-1) ** size * total
    return poly_str(co)


def matrices(g: Graph) -> dict:
    """Integer matrices of the characteristic polynomial rows (None: disconnected distance)."""
    n, edges = g
    eset = set(edges)
    adj = [[int((i, j) in eset or (j, i) in eset) for j in range(n)] for i in range(n)]
    d = F.distances_s(g)
    return {
        "characteristic_polynomial": adj,
        "laplacian_characteristic_polynomial": F.lap_matrix(g),
        "signless_laplacian_characteristic_polynomial": F.lap_matrix(g, 1),
        "seidel_characteristic_polynomial": [
            [0 if i == j else (-1 if adj[i][j] else 1) for j in range(n)] for i in range(n)],
        "distance_characteristic_polynomial": d if all(x >= 0 for r in d for x in r) else None,
    }


def dominating_census(n: int, edges: tuple) -> tuple[list[int], int]:
    """Dominating sets by size from closed neighbourhood sets (route S, itertools census)."""
    closed = [{v} for v in range(n)]
    for u, v in edges:
        closed[u].add(v)
        closed[v].add(u)
    counts, indep = [0] * (n + 1), n
    for size in range(n + 1):
        for sub in combinations(range(n), size):
            if set().union(*(closed[v] for v in sub)) | set() == set(range(n)):
                counts[size] += 1
                if all(w not in closed[v] or w == v for v in sub for w in sub):
                    indep = min(indep, size)
    return counts, indep


def walks_s(adj: list, k: int) -> tuple[int, int]:
    """Total and closed k-walks by repeated vector products (route S)."""
    n = len(adj)

    def power(vec: list) -> list:
        for _ in range(k):
            vec = [sum(adj[i][j] * vec[j] for j in range(n)) for i in range(n)]
        return vec

    total = sum(power([1] * n))
    closed = sum(power([int(i == j) for i in range(n)])[j] for j in range(n))
    return total, closed


def metric_more_s(fn: str, g: Graph, ints: str) -> str:
    """Metric extension values from the Floyd-Warshall distances (route S)."""
    n, edges = g
    d = F.distances_s(g)
    deg = [0] * n
    for u, v in edges:
        deg[u] += 1
        deg[v] += 1
    ecc = [max(r) for r in d]
    pairs = list(combinations(range(n), 2))
    value = {
        "eccentricity": lambda: ecc[int(ints)] if ints != "-" else 0,
        "center": lambda: sum(1 << u for u in range(n) if ecc[u] == min(ecc)),
        "periphery": lambda: sum(1 << u for u in range(n) if ecc[u] == max(ecc)),
        "hyper_wiener_index": lambda: sum((d[u][w] ** 2 + d[u][w]) // 2 for u, w in pairs),
        "degree_distance": lambda: sum((deg[u] + deg[w]) * d[u][w] for u, w in pairs),
        "gutman_index": lambda: sum(deg[u] * deg[w] * d[u][w] for u, w in pairs),
    }[fn]
    return str(value())


def odd_girth_s(adj: list) -> int | None:
    """Smallest odd k with trace(A^k) > 0 (route S); None for a bipartite graph."""
    n = len(adj)
    for k in range(1, n + 1, 2):
        if walks_s(adj, k)[1] > 0:
            return k
    return None


def euler_transform(b: list, limit: int) -> list:
    """Multisets of the objects counted by b (index 1..limit)."""
    c = [0] + [sum(dd * b[dd] for dd in range(1, k + 1) if k % dd == 0)
               for k in range(1, limit + 1)]
    a = [1]
    for n in range(1, limit + 1):
        a.append(sum(c[k] * a[n - k] for k in range(1, n + 1)) // n)
    return a


def labeled_forest_s(n: int) -> int:
    """Labelled forests as the exponential of the tree EGF: m a_m = sum k t_k a_(m-k)."""
    t = [Fraction(0)] + [Fraction(k ** (k - 2) if k > 1 else 1, factorial(k))
                         for k in range(1, n + 1)]
    e = [Fraction(1)]
    for m in range(1, n + 1):
        e.append(sum(k * t[k] * e[m - k] for k in range(1, m + 1)) / m)
    return int(e[n] * factorial(n))


def count_s(fn: str, n: int) -> str:
    """Route S for the count functions: a second formula, or '-' where none is coded."""
    table = {
        "labeled_graph_count": lambda: sum(
            comb(n * (n - 1) // 2, k) for k in range(n * (n - 1) // 2 + 1)),
        "connected_labeled_graph_count": lambda: F.connected_s(n),
        "labeled_tree_count": lambda: F.labeled_trees_s(n) if n else 1,
        "labeled_rooted_tree_count": lambda: n * F.labeled_trees_s(n) if n else 0,
        "unlabeled_tree_count": lambda: F.unlabeled_trees_s(n),
        "unlabeled_rooted_tree_count": lambda: F.rooted_trees_euler(n)[n] if n else 0,
        "unlabeled_forest_count": lambda: euler_transform(
            [0] + [F.unlabeled_trees_s(k) for k in range(1, n + 1)], n)[n],
        "labeled_forest_count": lambda: labeled_forest_s(n),
        "labeled_even_graph_count": lambda: 2 ** (n * (n - 1) // 2 - n + 1) if n else 1,
    }
    if n <= 8:  # Burnside over n! permutations
        table["unlabeled_graph_count"] = lambda: F.unlabeled_s(n)
    f = table.get(fn)
    return "-" if f is None else str(f())


def route_s_metric(fn: str, g: Graph, ints: str, adj: list) -> str | None:
    """Route S of the distance and tree functions (None: not a metric function)."""
    table = {
        **dict.fromkeys(("component_count", "diameter", "radius", "wiener_index"),
                        lambda: str(F.metric_value(fn, F.distances_s(g), g))),
        "spanning_tree_count": lambda: str(F.tree_count_s(g)),
        "triangle_count": lambda: str(F.triangles_s(g)),
        **dict.fromkeys(("eccentricity", "center", "periphery", "hyper_wiener_index",
                         "degree_distance", "gutman_index"),
                        lambda: metric_more_s(fn, g, ints)),
    }
    if g[0] <= 12:
        table["girth"] = lambda: str(F.girth_s(g))
        table["is_bipartite"] = lambda: str(int(odd_girth_s(adj) is None))
        table["odd_girth"] = lambda: str(odd_girth_s(adj))
    f = table.get(fn)
    return None if f is None else f()


def route_s(fn: str, g: Graph, ints: str) -> str:
    """Route S value of one exact row (a subset, edge-subset or second-formula method)."""
    n, edges = g
    adj = [[0] * n for _ in range(n)]
    for u, v in edges:
        adj[u][v] = adj[v][u] = 1
    metric = route_s_metric(fn, g, ints, adj)
    if metric is not None or n > 12:
        return metric or "-"
    if fn.endswith("characteristic_polynomial"):
        return principal_minor_poly(matrices(g)[fn])
    if fn in {"walk_count", "closed_walk_count"}:
        return str(walks_s(adj, int(ints))[fn == "closed_walk_count"])
    ms = F.matching_s(g)
    nu = (n - next(i for i, c in enumerate(ms) if c)) // 2
    match = {
        "matching_polynomial": poly_str(ms), "perfect_matching_count": str(abs(ms[0])),
        "matching_number": str(nu), "maximum_matching": str(nu),
        "hosoya_index": str(sum(map(abs, ms))), "edge_cover_number": str(n - nu),
    }
    if fn in match:
        return match[fn]
    return route_s_rest(fn, g, ints)


def route_s_rest(fn: str, g: Graph, ints: str) -> str:
    """Route S of the vertex-subset, domination and edge-subset functions."""
    n, edges = g
    ind, cli = F.independence_s(g), F.independence_s(F.complement(g))
    vert = {
        "independence_polynomial": poly_str(ind), "clique_polynomial": poly_str(cli),
        "independence_number": str(len(ind) - 1), "clique_number": str(len(cli) - 1),
        "vertex_cover_number": str(n - (len(ind) - 1)),
    }
    if fn in vert:
        return vert[fn]
    if fn.startswith("domination") or fn == "independent_domination_number":
        cs, idn = dominating_census(n, edges)
        return {"domination_polynomial": poly_str(cs),
                "domination_number": str(next(i for i, c in enumerate(cs) if c)),
                "independent_domination_number": str(idn)}[fn]
    return route_s_edges(fn, g, ints)


def route_s_edges(fn: str, g: Graph, ints: str) -> str:
    """Route S of the edge-subset functions (line graph, edge colouring, Tutte, chromatic)."""
    n, edges = g
    if fn == "line_graph":
        ld = sorted(sum(1 for f in edges if f != e and set(f) & set(e)) for e in edges)
        return poly_str([len(edges), sum(ld) // 2, *ld])
    if fn == "chromatic_index":
        lg = (len(edges), tuple((i, j) for i, j in combinations(range(len(edges)), 2)
                                if set(edges[i]) & set(edges[j])))
        return str(F.chromatic_number_s(lg))
    if fn in {"tutte_polynomial", "flow_polynomial", "reliability_polynomial"}:
        t = F.tutte_s(g)
        fl, rel = tutte_transforms(n, edges, t)
        return {"tutte_polynomial": poly_str(F.tutte_flat(t)), "flow_polynomial": poly_str(fl),
                "reliability_polynomial": poly_str(rel)}[fn]
    if fn in {"chromatic_polynomial", "chromatic_number", "acyclic_orientation_count",
              "proper_colouring_count"}:
        cp = F.chromatic_s(g)
        return {"chromatic_polynomial": lambda: poly_str(cp),
                "chromatic_number": lambda: str(F.chromatic_number_s(g)),
                "acyclic_orientation_count": lambda: str(abs(F.poly_value(cp, -1))),
                "proper_colouring_count": lambda: str(F.poly_value(cp, int(ints)))}[fn]()
    return "-"


def spectrum_s(fn: str, g: Graph) -> str:
    """Route S of a spectrum: mpmath eighe (complex Householder) at 60 digits."""
    m = {"adjacency_spectrum": F.adj_matrix(g), "laplacian_spectrum": F.lap_matrix(g, -1),
         "signless_laplacian_spectrum": F.lap_matrix(g, 1),
         "normalized_laplacian_spectrum": norm_matrix(g)[0]}[fn]
    return ";".join(mp.nstr(mp.re(v), 17) for v in F.eig_gen(m))


def np_distances(np: ModuleType, g: Graph) -> object:
    """Distances by boolean reachability products in numpy (-1 unreachable)."""
    n = g[0]
    a = np.zeros((n, n), dtype=np.int64)
    for u, v in g[1]:
        a[u, v] = a[v, u] = 1
    d = np.full((n, n), -1, dtype=np.int64)
    reach = np.eye(n, dtype=np.int64)
    np.fill_diagonal(d, 0)
    for k in range(1, n):
        reach = ((reach + reach @ a) > 0).astype(np.int64)
        d[(reach > 0) & (d < 0)] = k
    return d


def route_x(fn: str, g: Graph, ints: str, np: ModuleType) -> str:
    """Route X value of one exact row computed with numpy, or '-'."""
    n, edges = g
    a = np.zeros((n, n), dtype=np.int64)
    for u, v in edges:
        a[u, v] = a[v, u] = 1
    lap = np.diag(a.sum(axis=1)) - a
    if fn == "spanning_tree_count":
        return str(round(float(np.linalg.det(lap[1:, 1:].astype(float))))) if n else "-"
    if fn in {"component_count", "triangle_count"}:
        return str(n - int(np.linalg.matrix_rank(lap.astype(float))) if fn == "component_count"
                   else int(np.trace(a @ a @ a)) // 6)
    if fn in {"walk_count", "closed_walk_count"}:
        p = np.linalg.matrix_power(a, int(ints))
        return str(int(p.trace() if fn == "closed_walk_count" else p.sum()))
    if fn in {"diameter", "radius", "wiener_index", "eccentricity", "hyper_wiener_index"}:
        d = np_distances(np, g)
        ecc = d.max(axis=1)
        return {"diameter": lambda: int(ecc.max()), "radius": lambda: int(ecc.min()),
                "wiener_index": lambda: int(d.sum()) // 2,
                "eccentricity": lambda: int(ecc[int(ints)]),
                "hyper_wiener_index": lambda: int((d * d + d).sum()) // 4}[fn]().__str__()
    if fn in {"characteristic_polynomial", "laplacian_characteristic_polynomial",
              "signless_laplacian_characteristic_polynomial"} and n <= 12:
        m = np.array(matrices(g)[fn], dtype=float)
        co = np.poly(np.linalg.eigvalsh(m))[::-1]
        return poly_str([round(float(c)) for c in co])
    return "-"


def add_routes(rows: list, np: ModuleType | None) -> None:
    """Fill route S (column s) and route X for the exact rows that have a value."""
    for r in rows:
        fn, g_text, ints, err, o = r[0], r[2], r[3], r[4], r[5]
        r.append("-")
        if err not in {"-", "Exhausted"} or o == "-":
            continue
        if g_text == "-":
            r[9] = count_s(fn, int(ints))
            continue
        n, es = g_text.split(":")
        g = (int(n), tuple(tuple(map(int, e.split("-"))) for e in es.split(",") if e))
        if fn.endswith("_spectrum"):
            r[9] = spectrum_s(fn, g)
            if np is not None and r[6] == "-":
                m = np.array([[float(c) for c in row] for row in norm_matrix(g)[0]])
                r[6] = ";".join(repr(float(v)) for v in sorted(np.linalg.eigvalsh(m)))
            continue
        r[9] = route_s(fn, g, ints)
        if np is not None and r[6] == "-":
            r[6] = route_x(fn, g, ints, np)


ENDPOINTS = ("sparse_forest", "cycle31", "path32", "cycle32", "k55")


def keep_six(rows: list) -> list:
    """Keep 3 to 6 graph inputs per function and argument: endpoint regimes first."""
    def key(r: list) -> tuple:
        arg = r[3] if r[0] in {"walk_count", "closed_walk_count", "proper_colouring_count"} else (
            r[3] == "0" if r[0] == "eccentricity" else "")
        return r[0], arg

    def rank(r: list) -> int:
        return ENDPOINTS.index(r[1]) if r[1] in ENDPOINTS else len(ENDPOINTS)

    seen: dict = {}
    keep = []
    for r in sorted(rows, key=rank):
        if r[2] == "-":
            continue
        k = key(r)
        seen[k] = seen.get(k, 0) + 1
        if seen[k] <= 6:
            keep.append(id(r))
    kept = set(keep)
    return [r for r in rows if r[2] == "-" or id(r) in kept]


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
            rows.append(
                [fn, "exhausted", "-", str(limit), "Exhausted", str(values[limit]), "-", "-", "-"])
        if len(fresh) > 6:  # 3 to 6 inputs: both ends of the fresh range and evenly spaced points
            fresh = sorted({fresh[round(i * (len(fresh) - 1) / 5)] for i in range(6)})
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
    rows = keep_six(rows)
    count_rows(rows)
    add_routes(rows, np)
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    head = (
        f"# generator: tools/sverif/fresh_points.py {a.date} "
        f"mpmath {mp.__version__} upstream {up}\n"
    )
    head += (
        "# graph: n:u-v,...; ints: output slice length for spectra; error: - or NoValue or "
        "InvalidInput:<name>; o: route O (exact integers, or 17 significant digits for spectra); "
        "x: route X value (numpy) or -; s: route S (subset, edge-subset or second formula) or -\n"
    )
    head += "function\tcase\tgraph\tints\terror\to\tx\tk64\tk32\ts\n"
    out.write_text(head + "".join("\t".join(r) + "\n" for r in rows))
    print(f"wrote {len(rows)} rows to {out.relative_to(ROOT)}")


main()
