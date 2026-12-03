"""Write the fixtures of ricemath-graph-invariants and their MANIFEST.

Run from the repository root with a Python that has mpmath, numpy, scipy and sympy:

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/exact.tsv (integer results: counts and polynomial coefficients),
tests/fixtures/values.tsv (f64 spectra), tests/fixtures/values_f32.tsv (f32 spectra) and
tests/fixtures/MANIFEST. Stops (exit 1) when routes O and S differ, when route X differs from
route O for an exact value, or when the float mirror of the spectrum method gives no value.
"""

import argparse
import hashlib
import importlib.util
import itertools
import pathlib
import platform
import sys
import types
from dataclasses import dataclass

import mpmath as mp
import numpy as np
import scipy
import sympy

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
EXACT_COLUMNS = ["function", "case", "graph", "ints", "error", "o", "x"]
FLOAT_COLUMNS = ["function", "case", "graph", "ints", "error", "o", "scale", "k", "x"]
S_TOL = mp.mpf(10) ** -30
X_TOL = 1e-9
K_FACTOR = 8
K_FLOOR = 32
TYPES = {"f64": np.float64, "f32": np.float32}
SPECTRA = ["adjacency_spectrum", "laplacian_spectrum", "signless_laplacian_spectrum",
           "normalized_laplacian_spectrum"]


def _load(name: str) -> types.ModuleType:
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = _load("formulas")
M = _load("mirror")
RNG = np.random.default_rng(20261201)


# ---------------------------------------------------------------- the graphs


def norm(n: int, edges: list) -> tuple:
    """Return a graph with sorted pairs u < v and no repeats."""
    return (n, sorted({(min(u, v), max(u, v)) for u, v in edges if u != v}))


def path(n: int) -> tuple:
    """Return the path on n vertices."""
    return norm(n, [(i, i + 1) for i in range(n - 1)])


def cycle(n: int) -> tuple:
    """Return the cycle on n vertices."""
    return norm(n, [(i, (i + 1) % n) for i in range(n)])


def complete(n: int) -> tuple:
    """Return the complete graph."""
    return norm(n, list(itertools.combinations(range(n), 2)))


def bipartite(a: int, b: int) -> tuple:
    """Return the complete bipartite graph K_{a,b}."""
    return norm(a + b, [(i, a + j) for i in range(a) for j in range(b)])


def wheel(n: int) -> tuple:
    """Hub 0 and a cycle on 1..n-1."""
    return norm(n, [(0, i) for i in range(1, n)] + [(i, i % (n - 1) + 1) for i in range(1, n)])


def cube(d: int) -> tuple:
    """Return the hypercube Q_d."""
    return norm(1 << d, [(v, v ^ (1 << b)) for v in range(1 << d) for b in range(d)])


def grid(r: int, c: int) -> tuple:
    """Return the r x c grid graph."""
    e = [(i * c + j, i * c + j + 1) for i in range(r) for j in range(c - 1)]
    e += [(i * c + j, (i + 1) * c + j) for i in range(r - 1) for j in range(c)]
    return norm(r * c, e)


def petersen() -> tuple:
    """Return the Petersen graph (outer 0..4, inner 5..9)."""
    e = [(i, (i + 1) % 5) for i in range(5)] + [(i, i + 5) for i in range(5)]
    e += [(5 + i, 5 + (i + 2) % 5) for i in range(5)]
    return norm(10, e)


def gnp(n: int, p: float) -> tuple:
    """Return a seeded random graph G(n, p)."""
    return norm(n, [(u, v) for u, v in itertools.combinations(range(n), 2) if RNG.random() < p])


def random_tree(n: int) -> tuple:
    """Return a seeded random tree (each vertex joins an earlier one)."""
    return norm(n, [(int(RNG.integers(0, v)), v) for v in range(1, n)])


GRAPHS = {
    "null": (0, []), "k1": (1, []), "empty3": (3, []), "k2": complete(2),
    "p3": path(3), "p4": path(4), "p6": path(6), "p10": path(10), "p20": path(20), "p32": path(32),
    "c3": cycle(3), "c4": cycle(4), "c5": cycle(5), "c6": cycle(6), "c8": cycle(8),
    "c12": cycle(12), "c32": cycle(32),
    "k4": complete(4), "k5": complete(5), "k6": complete(6), "k8": complete(8),
    "k10": complete(10), "k16": complete(16), "k32": complete(32),
    "k23": bipartite(2, 3), "k33": bipartite(3, 3), "k34": bipartite(3, 4),
    "k1616": bipartite(16, 16), "star6": bipartite(1, 5),
    "wheel6": wheel(6), "wheel8": wheel(8), "petersen": petersen(),
    "q3": cube(3), "q4": cube(4), "q5": cube(5), "grid33": grid(3, 3), "grid44": grid(4, 4),
    "k3p3": norm(6, [(0, 1), (1, 2), (0, 2), (3, 4), (4, 5)]),
    "isolated": norm(5, [(0, 1), (1, 2), (2, 0), (2, 3)]),
    "bowtie": norm(5, [(0, 1), (1, 2), (0, 2), (2, 3), (3, 4), (2, 4)]),
    "diamond": norm(4, [(0, 1), (0, 2), (1, 2), (1, 3), (2, 3)]),
    "paw": norm(4, [(0, 1), (1, 2), (0, 2), (2, 3)]),
    "gnp8": gnp(8, 0.4), "gnp10": gnp(10, 0.3), "gnp12": gnp(12, 0.25), "gnp16": gnp(16, 0.3),
    "gnp20": gnp(20, 0.2), "gnp32a": gnp(32, 0.15), "gnp32b": gnp(32, 0.5),
    "tree12": random_tree(12), "tree32": random_tree(32),
}


def gtext(g: tuple) -> str:
    """Return the graph field: n:u-v,u-v,..."""
    return f"{g[0]}:" + ",".join(f"{u}-{v}" for u, v in g[1])


def small(g: tuple, n: int, m: int) -> bool:
    """At most n vertices and m edges."""
    return g[0] <= n and len(g[1]) <= m


# ---------------------------------------------------------------- exact rows


@dataclass
class Exact:
    """One row of exact.tsv."""

    fn: str
    case: str
    graph: str
    ints: str
    error: str
    o: list
    x: list | None


EXACT: list = []
GAP_COUNT = {"s": 0, "x": 0}


def check(fn: str, case: str, o: object, s: object, x: object = None) -> None:
    """Stop when route S or route X (where given) differs from route O."""
    if s is not None:
        GAP_COUNT["s"] += 1
        if s != o:
            msg = f"{fn} {case}: route O {o} and route S {s} differ"
            raise SystemExit(msg)
    if x is not None:
        GAP_COUNT["x"] += 1
        if x != o:
            msg = f"{fn} {case}: route O {o} and route X {x} differ"
            raise SystemExit(msg)


def add_exact(fn: str, case: str, g: tuple | None, o: object, *routes: object,
              ints: str = "-") -> None:
    """Add a value row (o None: a NoValue row) after the route checks.

    routes holds the optional route S value, then the optional route X value.
    """
    s, x = (*routes, None, None)[:2]
    check(fn, case, o, s, x)
    graph = "-" if g is None else gtext(g)
    if o is None:
        EXACT.append(Exact(fn, case, graph, ints, "NoValue", [], None))
        return
    vals = o if isinstance(o, list) else [o]
    xs = None if x is None else (x if isinstance(x, list) else [x])
    EXACT.append(Exact(fn, case, graph, ints, "-", vals, xs))


def add_error(fn: str, case: str, g: tuple | None, name: str, ints: str = "-") -> None:
    """Add an InvalidInput row."""
    graph = "-" if g is None else gtext(g)
    EXACT.append(Exact(fn, case, graph, ints, f"InvalidInput:{name}", [], None))


def sympy_charpoly(m: list) -> list | None:
    """Route X: sympy charpoly, ascending."""
    if not m:
        return [1]
    x = sympy.Symbol("x")
    p = sympy.Matrix(m).charpoly(x)
    return [int(c) for c in reversed(p.all_coeffs())]


def eig_poly(m: list) -> list:
    """Route S: the polynomial of the mpmath eigenvalues at 90 digits, rounded."""
    if not m:
        return [1]
    mp.mp.dps = 90
    ev = F.eig_sym([[mp.mpf(v) for v in row] for row in m])
    out = F.poly_from_roots(ev)
    mp.mp.dps = 60
    return out


def tree_rows() -> None:
    """spanning_tree_count."""
    for case, g in GRAPHS.items():
        o = F.tree_count_o(g)
        if o >= 2 ** 128:
            add_exact("spanning_tree_count", case, g, None)
            continue
        add_exact("spanning_tree_count", case, g, o, F.tree_count_s(g), F.tree_count_x(g))


def charpoly_rows() -> None:
    """characteristic_polynomial, laplacian_characteristic_polynomial."""
    for case, g in GRAPHS.items():
        for fn, m in (("characteristic_polynomial", F.adj_matrix(g)),
                      ("laplacian_characteristic_polynomial", F.lap_matrix(g))):
            o = F.charpoly_fl(m) if m else [1]
            peak = F.PEAK[0] if m else 0
            if peak >= 2 ** 127:
                add_exact(fn, case, g, None)
                continue
            if peak >= 2 ** 120:
                continue
            s = eig_poly(m) if g[0] <= 20 else None
            add_exact(fn, case, g, o, s, sympy_charpoly(m) if g[0] <= 16 else None)


def chromatic_rows() -> None:
    """chromatic_polynomial, chromatic_number."""
    for case, g in GRAPHS.items():
        if not small(g, 10, 20):
            continue
        o = F.chromatic_o(g[0], frozenset(g[1]))
        add_exact("chromatic_polynomial", case, g, o, F.chromatic_s(g))
        num = next(k for k in range(g[0] + 1) if F.poly_value(o, k) > 0)
        add_exact("chromatic_number", case, g, num, F.chromatic_number_s(g))


def tutte_rows() -> None:
    """tutte_polynomial and its edge limit."""
    for case, g in GRAPHS.items():
        if small(g, 12, 15):
            o = F.tutte_flat(F.tutte_o(g[0], tuple(g[1])))
            add_exact("tutte_polynomial", case, g, o, F.tutte_flat(F.tutte_s(g)))
    for case, g in (("k8", GRAPHS["k8"]), ("q4", GRAPHS["q4"])):
        add_error("tutte_polynomial", case, g, "g")


def matching_rows() -> None:
    """matching_polynomial, perfect_matching_count."""
    for case, g in GRAPHS.items():
        if not small(g, 12, 20):
            continue
        adj = F.adjacency(g)
        o = F.matching_o(adj, frozenset(range(g[0])))
        add_exact("matching_polynomial", case, g, o, F.matching_s(g))
        add_exact("perfect_matching_count", case, g, abs(o[0]),
                  F.matching_s(g)[0] * (-1) ** (g[0] // 2) if g[0] % 2 == 0 else 0)


def independence_rows() -> None:
    """Independence and clique polynomials and numbers."""
    for case, g in GRAPHS.items():
        if g[0] > 16:
            continue
        for fn, h in (("independence", g), ("clique", F.complement(g))):
            o = F.independence_o(F.adjacency(h), frozenset(range(h[0])))
            add_exact(f"{fn}_polynomial", case, g, o, F.independence_s(h))
            add_exact(f"{fn}_number", case, g, len(o) - 1, len(F.independence_s(h)) - 1)


def metric_rows() -> None:
    """component_count, diameter, radius, wiener_index, girth, triangle_count."""
    for case, g in GRAPHS.items():
        do, ds = F.distances_o(g), F.distances_s(g)
        for fn in ("component_count", "diameter", "radius", "wiener_index"):
            add_exact(fn, case, g, F.metric_value(fn, do, g), F.metric_value(fn, ds, g),
                      F.metric_x(fn, g))
        add_exact("girth", case, g, F.girth_o(g), F.girth_s(g) if g[0] <= 12 else None)
        add_exact("triangle_count", case, g, F.triangles_o(g), F.triangles_s(g),
                  F.metric_x("triangle_count", g))


def family_rows() -> None:
    """Return the enumerations, up to their limits, and the first n past each limit."""
    brute = {n: F.brute_graphs(n) for n in range(1, 6)}
    lim = F.LIMITS
    for n in range(lim["labeled_graph_count"] + 1):
        s = (1 << sum(range(n)))
        add_exact("labeled_graph_count", f"n{n}", None, F.labeled_graphs(n), s, ints=str(n))
    for n in range(lim["connected_labeled_graph_count"] + 1):
        x = brute[n][0] if n in brute else None
        add_exact("connected_labeled_graph_count", f"n{n}", None, F.connected_o(n),
                  F.connected_s(n), x, ints=str(n))
    for n in range(lim["labeled_tree_count"] + 1):
        o = 1 if n <= 1 else n ** (n - 2)
        add_exact("labeled_tree_count", f"n{n}", None, o,
                  F.labeled_trees_s(n) if 1 <= n <= 12 else None, ints=str(n))
    for n in range(lim["unlabeled_graph_count"] + 1):
        s = F.unlabeled_s(n) if 1 <= n <= 8 else None
        x = brute[n][1] if n in brute else None
        add_exact("unlabeled_graph_count", f"n{n}", None, F.unlabeled_o(n) if n else 1, s, x,
                  ints=str(n))
    for n in (*range(13), 20, 30, 40, 50, 60, 70, 80, 84):
        x = brute[n][2] if n in brute else None
        add_exact("unlabeled_tree_count", f"n{n}", None, F.unlabeled_trees_o(n),
                  F.unlabeled_trees_s(n), x, ints=str(n))
    for fn, top in lim.items():
        add_error(fn, "limit", None, "n", ints=str(top + 1))
        add_error(fn, "large", None, "n", ints="1000")


# ---------------------------------------------------------------- float rows


@dataclass
class Spec:
    """One row of values.tsv and values_f32.tsv (before the type-dependent k)."""

    fn: str
    case: str
    graph: str
    ints: str
    error: str
    o: list
    x: list | None
    errs: dict


SPEC_ROWS: list = []
S_GAP = [mp.mpf(0)]


def oracle_matrix(kind: str, g: tuple) -> list:
    """Return the exact matrix of a spectrum function at 60 digits."""
    n, _ = g
    adj = F.adj_matrix(g)
    deg = [sum(r) for r in adj]
    if kind == "adjacency":
        return [[mp.mpf(v) for v in r] for r in adj]
    if kind == "laplacian":
        return [[mp.mpf(v) for v in r] for r in F.lap_matrix(g)]
    if kind == "signless_laplacian":
        return [[mp.mpf(v) for v in r] for r in F.lap_matrix(g, 1)]
    out = [[mp.mpf(0)] * n for _ in range(n)]
    for i in range(n):
        for j in range(n):
            if i == j:
                out[i][j] = mp.mpf(1 if deg[i] else 0)
            elif adj[i][j]:
                out[i][j] = -1 / mp.sqrt(deg[i] * deg[j])
    return out


def spectrum_rows() -> None:
    """Return the four spectra of every graph, and the short output slice error rows."""
    for fn in SPECTRA:
        kind = fn.removesuffix("_spectrum")
        for case, g in GRAPHS.items():
            n = g[0]
            m = oracle_matrix(kind, g)
            o = F.eig_sym(m)
            s = F.eig_gen(m)
            for a, b in zip(o, s, strict=True):
                gap = abs(a - b) / max(1, max((abs(v) for v in o), default=1))
                S_GAP[0] = max(S_GAP[0], gap)
                if gap > S_TOL:
                    msg = f"{fn} {case}: routes O and S differ by {gap}"
                    raise SystemExit(msg)
            x = sorted(np.linalg.eigvalsh(np.array([[float(v) for v in r] for r in m]))) \
                if n else []
            errs = {}
            for ty, t in TYPES.items():
                y = M.spectrum(kind, g, t)
                if y is None:
                    msg = f"{fn} {case} {ty}: the mirror gives no value"
                    raise SystemExit(msg)
                sc = max([1.0] + [abs(float(v)) for v in o])
                eps = float(np.finfo(t).eps)
                errs[ty] = max([0.0] + [abs(float(mp.mpf(a) - b)) / (eps * sc)
                                        for a, b in zip(y, o, strict=True)])
            SPEC_ROWS.append(Spec(fn, case, gtext(g), str(n), "-", [float(v) for v in o],
                                  [float(v) for v in x] if n else None, errs))
            if case in {"petersen", "k1616"} and n:
                SPEC_ROWS.append(Spec(fn, "error", gtext(g), str(n - 1), "InvalidInput:out",
                                      [], None, {}))


# ---------------------------------------------------------------- output


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two >= v."""
    k = 1
    while k < v:
        k *= 2
    return k


def fmt(v: float) -> str:
    """Shortest round-trip text of a float64."""
    return repr(float(v))


def sha(path: pathlib.Path) -> str:
    """Return the sha256 of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def versions(date: str) -> str:
    """Return the first header line."""
    return (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python "
            f"{platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__};"
            f" scipy {scipy.__version__}; sympy {sympy.__version__}; date {date}")


def write_exact(date: str) -> pathlib.Path:
    """Write exact.tsv."""
    lines = [
        versions(date),
        f"# file: exact values (integers) of every exact function of the plan; {len(EXACT)} rows",
        ("# graph: n:u-v,u-v,... (n vertices 0..n-1; the edges, u < v; '-': no graph); ints: "
         "the integer arguments (';' between them, '-': none); case: the name of the input"),
        ("# error: '-' (a value), NoValue or InvalidInput:<name>; o: the route O values, exact "
         "integers (';' between them): a polynomial as its coefficients from x^0 up; "
         "tutte_polynomial as dx;dy;c00;c01;..;c0dy;c10;.. (x power outer)"),
        ("# route O check: the result equals o exactly. Route S (a second method in Python "
         "integers, fractions or mpmath at 90 digits) equals o in every row where it ran "
         f"({GAP_COUNT['s']} checks)"),
        ("# x (route X): sympy charpoly and det, scipy.sparse.csgraph and numpy, or a brute "
         "force count of every graph on n <= 5 vertices ('-': none); it equals o"),
        "\t".join(EXACT_COLUMNS),
    ]
    for r in EXACT:
        o = ";".join(str(v) for v in r.o) if r.o else "-"
        x = ";".join(str(v) for v in r.x) if r.x else "-"
        lines.append(f"{r.fn}\t{r.case}\t{r.graph}\t{r.ints}\t{r.error}\t{o}\t{x}")
    path = FIX / "exact.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return path


def write_float(ty: str, date: str) -> pathlib.Path:
    """Write values.tsv or values_f32.tsv."""
    eps = "2^-52" if ty == "f64" else "2^-23"
    lines = [
        versions(date),
        f"# file: {ty} values of the spectrum functions; {len(SPEC_ROWS)} rows; eps = {eps}",
        ("# graph: n:u-v,u-v,... as in exact.tsv; ints: the length of the output slice; "
         "case: the name of the input; o: the eigenvalues, ascending, mpmath eigsy at 60 "
         "digits of the exact matrix, as the nearest binary64 values"),
        ("# route O check: max over i of |y_i - o_i| <= k * eps * scale; scale: max(1, max "
         "|o_i|)"),
        ("# k: the smallest power of two >= 8 * (largest error of the float mirror of the "
         "stated method in this type, tools/oracle/mirror.py, in units of eps * scale) per row,"
         " at least 32"),
        ("# x (route X): numpy eigvalsh in float64 of the exact matrix ('-': none); check max "
         "|y_i - x_i| <= k * eps * scale + max |x_i - o_i|"),
        "\t".join(FLOAT_COLUMNS),
    ]
    for r in SPEC_ROWS:
        if r.error != "-":
            lines.append(f"{r.fn}\t{r.case}\t{r.graph}\t{r.ints}\t{r.error}\t-\t-\t-\t-")
            continue
        k = max(K_FLOOR, pow2_at_least(K_FACTOR * r.errs[ty]))
        sc = max([1.0] + [abs(v) for v in r.o])
        o = ";".join(fmt(v) for v in r.o) if r.o else "-"
        x = ";".join(fmt(v) for v in r.x) if r.x else "-"
        lines.append("\t".join([r.fn, r.case, r.graph, r.ints, "-", o, fmt(sc), str(k), x]))
    path = FIX / ("values.tsv" if ty == "f64" else "values_f32.tsv")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return path


def main() -> int:
    """Generate the fixtures."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    for f in (tree_rows, charpoly_rows, chromatic_rows, tutte_rows, matching_rows,
              independence_rows, metric_rows, family_rows, spectrum_rows):
        f()
    FIX.mkdir(parents=True, exist_ok=True)
    paths = [write_exact(date), write_float("f64", date), write_float("f32", date)]
    counts = [len(EXACT), len(SPEC_ROWS), len(SPEC_ROWS)]
    manifest = [("# sha256 of each fixture file and of the generator sources; rows = data rows "
                 "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
                 "tools/check_fixtures.py.")]
    manifest += [f"{sha(p)}  {c}  tests/fixtures/{p.name}"
                 for p, c in zip(paths, counts, strict=True)]
    manifest += [f"{sha(ROOT / s)}  0  {s}" for s in SOURCES]
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")
    for ty in TYPES:
        top = max(r.errs[ty] for r in SPEC_ROWS if r.error == "-")
        print(f"{ty}: largest mirror error {top:.3g} eps * scale")
    print(f"exact rows {len(EXACT)}; route S checks {GAP_COUNT['s']}, route X checks "
          f"{GAP_COUNT['x']}; spectrum rows {len(SPEC_ROWS)}; largest spectrum O-S gap "
          f"{mp.nstr(S_GAP[0], 3)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
