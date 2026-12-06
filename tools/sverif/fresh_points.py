#!/usr/bin/env python3
"""Fresh oracle points for SVERIF-2: inputs absent from tests/fixtures/, oracle values from
tools/oracle/formulas.py (route O: mpmath at 60 digits for spectra, exact integers otherwise).

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH] [--date YYYY-MM-DD]
Writes tests/sverif/generated/fresh_points.tsv. No reference value is typed by hand.
"""
import argparse
import importlib.util
import pathlib
import random
import sys

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parents[2]
ORACLE = ROOT / "tools" / "oracle"
mp.mp.dps = 60


def load(name):
    spec = importlib.util.spec_from_file_location(name, ORACLE / f"{name}.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


F = load("formulas")


def gtext(g):
    return f"{g[0]}:" + ",".join(f"{u}-{v}" for u, v in g[1])


def gnp(rng, n, p):
    return (n, tuple((u, v) for u in range(n) for v in range(u + 1, n) if rng.random() < p))


def fixture_keys():
    """Every (graph, ints) pair of tests/fixtures/ and tests/data/."""
    keys = set()
    paths = list((ROOT / "tests" / "fixtures").glob("*.tsv")) + list((ROOT / "tests" / "data").glob("*.tsv"))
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


def fnum(v):
    return mp.nstr(v, 17)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--date", default="2026-12-06")
    a = ap.parse_args()
    up = "none"
    np = None
    if a.upstream_src:
        sys.path.insert(0, a.upstream_src)
        import numpy as np
        up = f"numpy {np.__version__}"
    rng = random.Random(20261206)
    seen = fixture_keys()
    graphs = []
    for i, (n, p) in enumerate([(6, .5), (7, .4), (8, .3), (9, .35), (10, .25), (11, .2)]):
        graphs.append((f"gnp{n}_{i}", gnp(rng, n, p)))
    graphs.append(("sparse_forest", gnp(rng, 12, .08)))
    graphs.append(("cycle31", (31, tuple((i, i + 1) for i in range(30)) + ((0, 30),))))
    graphs.append(("path32", (32, tuple((i, i + 1) for i in range(31)))))
    graphs.append(("cycle32", (32, tuple((i, i + 1) for i in range(31)) + ((0, 31),))))
    graphs.append(("k55", (10, tuple((u, v) for u in range(5) for v in range(5, 10)))))
    rows = []

    def add(fn, case, g, ints, o, x="-", err="-"):
        key = (gtext(g), ints)
        if key in seen and fn not in ("x",):
            pass
        rows.append([fn, case, gtext(g), ints, err, o, x])

    def fresh(g, ints):
        return (gtext(g), ints) not in seen

    for case, g in graphs:
        n, edges = g
        d = F.distances_o(g)
        ints_n = str(n)
        if not fresh(g, "-") or not fresh(g, ints_n):
            continue
        x = str(F.tree_count_x(g)) if (a.upstream_src and n <= 12) else "-"
        add("spanning_tree_count", case, g, "-", str(F.tree_count_o(g)), x)
        for fn in ("component_count", "diameter", "radius", "wiener_index"):
            v = F.metric_value(fn, d, g)
            add(fn, case, g, "-", "-" if v is None else str(v), err="NoValue" if v is None else "-")
        v = F.girth_o(g)
        add("girth", case, g, "-", "-" if v is None else str(v), err="NoValue" if v is None else "-")
        add("triangle_count", case, g, "-", str(F.triangles_o(g)))
        if n <= 12:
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
                e = F.eig_sym(m)
                x = "-"
                if np is not None:
                    arr = np.array([[float(c) for c in r] for r in m])
                    x = ";".join(repr(float(v)) for v in sorted(np.linalg.eigvalsh(arr)))
                add(f"{kind}_spectrum", case, g, ints_n, ";".join(fnum(v) for v in e), x)
            nm, ok = norm_matrix(g)
            if ok:
                add("normalized_laplacian_spectrum", case, g, ints_n, ";".join(fnum(v) for v in F.eig_sym(nm)))
        if n <= 9 and len(edges) <= 14:
            o = F.chromatic_o(n, frozenset(edges))
            add("chromatic_polynomial", case, g, "-", ";".join(map(str, o)))
            add("chromatic_number", case, g, "-", str(next(k for k in range(n + 1) if F.poly_value(o, k) > 0)))
        if len(edges) <= 13:
            add("tutte_polynomial", case, g, "-", ";".join(map(str, F.tutte_flat(F.tutte_o(n, tuple(edges))))))
        if len(edges) > 24:
            add("tutte_polynomial", case, g, "-", "-", err="InvalidInput:g")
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
