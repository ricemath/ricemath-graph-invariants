"""Fresh oracle points for SVERIF-2: inputs absent from tests/fixtures/, oracle values from
tools/oracle/formulas.py (route O: mpmath at 60 digits for spectra, exact integers otherwise).

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH] [--date YYYY-MM-DD]
Writes tests/sverif/generated/fresh_points.tsv. No reference value is typed by hand.
"""
import argparse
import importlib.util
import pathlib
import sys

import mpmath as mp  # pyright: ignore[reportMissingImports]

ROOT = pathlib.Path(__file__).resolve().parents[2]
ORACLE = ROOT / "tools" / "oracle"


def load(name):
    spec = importlib.util.spec_from_file_location(name, ORACLE / f"{name}.py")
    assert spec is not None
    assert spec.loader is not None
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


F = load("formulas")


def gtext(g):
    return f"{g[0]}:" + ",".join(f"{u}-{v}" for u, v in g[1])


class Lcg:
    """Small deterministic generator (a test-point picker, not for security)."""

    def __init__(self, seed):
        self.state = seed

    def random(self):
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % (1 << 64)
        return (self.state >> 11) / (1 << 53)


def gnp(rng, n, p):
    return (n, tuple((u, v) for u in range(n) for v in range(u + 1, n) if rng.random() < p))


def fixture_keys():
    """Every (graph, ints) pair of tests/fixtures/ and tests/data/."""
    keys = set()
    paths = [*(ROOT / "tests" / "fixtures").glob("*.tsv"), *(ROOT / "tests" / "data").glob("*.tsv")]
    for path in paths:
        cols = None
        for line in path.read_text().splitlines():
            if line.startswith("#"):
                continue
            f = line.split("\t")
            if cols is None:
                cols = f
                continue
            if "graph" in cols and "ints" in cols:
                keys.add((f[cols.index("graph")], f[cols.index("ints")]))
    return keys


def norm_matrix(g):
    n, deg = g[0], [0] * g[0]
    for u, v in g[1]:
        deg[u] += 1
        deg[v] += 1
    m = [[mp.mpf(0)] * n for _ in range(n)]
    for i in range(n):
        m[i][i] = mp.mpf(1)
    for u, v in g[1]:
        m[u][v] = m[v][u] = -1 / mp.sqrt(mp.mpf(deg[u]) * deg[v])
    return m, min(deg) > 0


def make_graphs(rng):
    sizes = [(6, .5), (7, .4), (8, .3), (9, .35), (10, .25), (11, .2)]
    graphs = [(f"gnp{n}_{i}", gnp(rng, n, p)) for i, (n, p) in enumerate(sizes)]
    path = tuple((i, i + 1) for i in range(31))
    graphs.append(("sparse_forest", gnp(rng, 12, .08)))
    graphs.append(("cycle31", (31, (*((i, i + 1) for i in range(30)), (0, 30)))))
    graphs.append(("path32", (32, path)))
    graphs.append(("cycle32", (32, (*path, (0, 31)))))
    graphs.append(("k55", (10, tuple((u, v) for u in range(5) for v in range(5, 10)))))
    return graphs


def upstream_spectrum(np, m):
    arr = np.array([[float(c) for c in r] for r in m])
    return ";".join(repr(float(v)) for v in sorted(np.linalg.eigvalsh(arr)))


def small_rows(add, case, g, np):
    n = g[0]
    for fn, m in (("characteristic_polynomial", F.adj_matrix(g)),
                  ("laplacian_characteristic_polynomial", F.lap_matrix(g))):
        add(fn, case, g, "-", ";".join(map(str, F.charpoly_fl(m))))
    o = F.matching_o(F.adjacency(g), frozenset(range(n)))
    add("matching_polynomial", case, g, "-", ";".join(map(str, o)))
    add("perfect_matching_count", case, g, "-", str(abs(o[0])))
    for fn, h in (("independence", g), ("clique", F.complement(g))):
        o = F.independence_o(F.adjacency(h), frozenset(range(n)))
        add(f"{fn}_polynomial", case, g, "-", ";".join(map(str, o)))
        add(f"{fn}_number", case, g, "-", str(len(o) - 1))
    for kind, m in (("adjacency", F.adj_matrix(g)), ("laplacian", F.lap_matrix(g, -1)),
                    ("signless_laplacian", F.lap_matrix(g, 1))):
        x = upstream_spectrum(np, m) if np is not None else "-"
        add(f"{kind}_spectrum", case, g, str(n), ";".join(mp.nstr(v, 17) for v in F.eig_sym(m)), x)
    nm, ok = norm_matrix(g)
    if ok:
        add("normalized_laplacian_spectrum", case, g, str(n), ";".join(mp.nstr(v, 17) for v in F.eig_sym(nm)))


def poly_rows(add, case, g):
    n, edges = g
    if n <= 9 and len(edges) <= 14:
        o = F.chromatic_o(n, frozenset(edges))
        add("chromatic_polynomial", case, g, "-", ";".join(map(str, o)))
        add("chromatic_number", case, g, "-", str(next(k for k in range(n + 1) if F.poly_value(o, k) > 0)))
    if len(edges) <= 13:
        add("tutte_polynomial", case, g, "-", ";".join(map(str, F.tutte_flat(F.tutte_o(n, tuple(edges))))))
    if len(edges) > 24:
        add("tutte_polynomial", case, g, "-", "-", "-", "InvalidInput:g")


def graph_rows(add, case, g, x_ok):
    d = F.distances_o(g)
    x = str(F.tree_count_x(g)) if (x_ok and g[0] <= 12) else "-"
    add("spanning_tree_count", case, g, "-", str(F.tree_count_o(g)), x)
    for fn in ("component_count", "diameter", "radius", "wiener_index"):
        v = F.metric_value(fn, d, g)
        add(fn, case, g, "-", "-" if v is None else str(v), "-", "NoValue" if v is None else "-")
    v = F.girth_o(g)
    add("girth", case, g, "-", "-" if v is None else str(v), "-", "NoValue" if v is None else "-")
    add("triangle_count", case, g, "-", str(F.triangles_o(g)))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--date", default="2026-12-06")
    a = ap.parse_args()
    up, np = "none", None
    if a.upstream_src:
        sys.path.insert(0, a.upstream_src)
        import numpy as np  # pyright: ignore[reportMissingImports]
        up = f"numpy {np.__version__}"
    seen = fixture_keys()
    rows = []

    def add(fn, case, g, ints, *vals):
        o, x, err = [*vals, "-", "-"][:3]
        rows.append([fn, case, gtext(g), ints, err, o, x])

    for case, g in make_graphs(Lcg(20261206)):
        if (gtext(g), "-") in seen or (gtext(g), str(g[0])) in seen:
            continue
        graph_rows(add, case, g, bool(a.upstream_src))
        if g[0] <= 12:
            small_rows(add, case, g, np)
        poly_rows(add, case, g)
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    head = f"# generator: tools/sverif/fresh_points.py {a.date} mpmath {mp.__version__} upstream {up}\n"
    head += ("# graph: n:u-v,...; ints: output slice length for spectra; error: - or NoValue or "
             "InvalidInput:<name>; o: route O (exact integers, or 17 significant digits for spectra); "
             "x: route X value or -\n")
    head += "function\tcase\tgraph\tints\terror\to\tx\n"
    out.write_text(head + "".join("\t".join(r) + "\n" for r in rows))
    print(f"wrote {len(rows)} rows to {out.relative_to(ROOT)}")


main()
