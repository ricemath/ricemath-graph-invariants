"""Generate exact chromatic data with independent enumeration checks."""
import argparse
import importlib.metadata
import importlib.util
import itertools
import pathlib
import platform


def encode(n: int, edges: tuple) -> str:
    """Encode a graph in the fixture edge-list format."""
    return f"{n}:" + ",".join(f"{u}-{v}" for u, v in edges)


def edge_index(n: int, edges: tuple) -> int:
    """Find an edge colouring directly by backtracking endpoint colour masks."""
    masks = [0] * n

    def search(pos: int, k: int) -> bool:
        if pos == len(edges):
            return True
        u, v = edges[pos]
        for c in range(k):
            bit = 1 << c
            if not (masks[u] | masks[v]) & bit:
                masks[u] |= bit
                masks[v] |= bit
                if search(pos + 1, k):
                    return True
                masks[u] ^= bit
                masks[v] ^= bit
        return False

    return next(k for k in range(len(edges) + 1) if search(0, k))


def vertex_index(n: int, edges: tuple) -> int:
    """Find vertex colourability independently using colour classes."""
    classes = []

    def search(v: int, k: int) -> bool:
        if v == n:
            return True
        for members in classes:
            if not any((u, v) in edges for u in members):
                members.add(v)
                if search(v + 1, k):
                    return True
                members.remove(v)
        if len(classes) < k:
            classes.append({v})
            if search(v + 1, k):
                return True
            classes.pop()
        return False

    return next(k for k in range(n + 1) if search(0, k))


def orientations(n: int, edges: tuple) -> int:
    """Enumerate all orientations and count those removed by topological sorting."""
    count = 0
    for mask in range(1 << len(edges)):
        outgoing, degree = [[] for _ in range(n)], [0] * n
        for i, (u, v) in enumerate(edges):
            a, b = (u, v) if mask >> i & 1 else (v, u)
            outgoing[a].append(b)
            degree[b] += 1
        ready = [v for v in range(n) if degree[v] == 0]
        visited = 0
        while ready:
            visited += 1
            for v in outgoing[ready.pop()]:
                degree[v] -= 1
                if degree[v] == 0:
                    ready.append(v)
        count += visited == n
    return count


def main() -> None:
    """Compare independent exact routes before writing the fixture."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    spec = importlib.util.spec_from_file_location("formulas", pathlib.Path(__file__).with_name("formulas.py"))
    assert spec is not None
    assert spec.loader is not None
    oracle = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(oracle)
    graphs = {f"k{n}": (n, tuple(itertools.combinations(range(n), 2))) for n in (1, 2, 4, 5, 6)}
    graphs.update({f"c{n}": (n, tuple((i, (i + 1) % n) for i in range(n))) for n in (4, 5, 7)})
    cycle = tuple((i, (i + 1) % 5) for i in range(5))
    graphs.update({"p5": (5, tuple((i, i + 1) for i in range(4))),
                   "k33": (6, tuple((u, v) for u in range(3) for v in range(3, 6))),
                   "star6": (6, tuple((0, v) for v in range(1, 6))),
                   "wheel6": (6, tuple((u + 1, v + 1) for u, v in cycle)
                              + tuple((0, v) for v in range(1, 6))),
                   "q3": (8, tuple((v, v ^ (1 << b)) for v in range(8) for b in range(3)
                                   if v < v ^ (1 << b))),
                   "petersen": (10, cycle + tuple((i, i + 5) for i in range(5))
                                + tuple((i + 5, (i + 2) % 5 + 5) for i in range(5))),
                   "grid3x3": (9, tuple((v, v + d) for v in range(9) for d in (1, 3)
                                        if v + d < 9 and (d == 3 or v % 3 < 2))),
                   "tree": (7, ((0, 1), (0, 2), (1, 3), (1, 4), (2, 5), (2, 6))),
                   "two_triangles": (6, ((0, 1), (0, 2), (1, 2), (3, 4), (3, 5), (4, 5))),
                   "null": (0, ()), "isolates": (3, ())})
    versions = "; ".join(f"{p} {importlib.metadata.version(p)}"
                         for p in ("mpmath", "numpy", "scipy", "sympy"))
    lines = [f"# gen_chromatic_more.py version 1.0; Python {platform.python_version()}; {versions}",
             f"# date {args.date}; precision exact integers; rule exact equality; o: exact Python; x: brute-force route S",
             "# columns function case graph ints error o x"]
    for case, (n, raw) in graphs.items():
        edges = tuple(sorted((min(u, v), max(u, v)) for u, v in raw))
        line = tuple((i, j) for i, e in enumerate(edges) for j, f in enumerate(edges)
                     if i < j and (e[0] in f or e[1] in f))
        second = tuple((i, j) for i, j in itertools.combinations(range(len(edges)), 2)
                       if set(edges[i]) & set(edges[j]))
        poly = oracle.chromatic_o(n, frozenset(edges))
        pairs = [("line_graph", "-", encode(len(edges), line), encode(len(edges), second)),
                 ("chromatic_index", "-", vertex_index(len(edges), line), edge_index(n, edges)),
                 ("acyclic_orientation_count", "-", abs(oracle.poly_value(poly, -1)), orientations(n, edges))]
        pairs.extend(("proper_colouring_count", str(k), oracle.poly_value(poly, k),
                      oracle.colourings((n, edges), k)) for k in range(6))
        for function, ints, o, x in pairs:
            assert o == x, (case, function, ints, o, x)
            lines.append(f"{function}\t{case}\t{encode(n, edges)}\t{ints}\t-\t{o}\t{x}")
    k9 = encode(9, tuple(itertools.combinations(range(9), 2)))
    lines.extend(f"{f}\tk9\t{k9}\t-\tInvalidInput:g\t-\t-"
                 for f in ("line_graph", "chromatic_index"))
    target = pathlib.Path(__file__).resolve().parents[2] / "tests/data/chromatic_more.tsv"
    target.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
