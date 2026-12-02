"""Generate exact metric rows: Python BFS (O), scipy shortest paths (X)."""
import argparse
import importlib.metadata
import itertools
import pathlib
import platform

import numpy as np
from scipy.sparse.csgraph import shortest_path


def values(n: int, edges: tuple, d: list, v: int) -> list:
    """Evaluate the definitions from an independently computed distance matrix."""
    odd = min((2 * row[a] + 1 for row in d for a, b in edges
               if row[a] >= 0 and row[a] == row[b]), default=None)
    if not n or any(x < 0 for row in d for x in row):
        return [None, None, None, int(odd is None), odd, None, None, None]
    ecc = [max(row) for row in d]
    degree = [sum(u in e for e in edges) for u in range(n)]
    pairs = list(itertools.combinations(range(n), 2))
    return [ecc[v], sum(1 << u for u in range(n) if ecc[u] == min(ecc)),
            sum(1 << u for u in range(n) if ecc[u] == max(ecc)), int(odd is None), odd,
            sum((d[u][w] ** 2 + d[u][w]) // 2 for u, w in pairs),
            sum((degree[u] + degree[w]) * d[u][w] for u, w in pairs),
            sum(degree[u] * degree[w] * d[u][w] for u, w in pairs)]


def version(package: str) -> str:
    """Report optional package metadata without requiring unused SymPy."""
    try:
        return importlib.metadata.version(package)
    except importlib.metadata.PackageNotFoundError:
        return "not installed (not used)"


def main() -> None:
    """Check the independent distance routes and emit exact rows and errors."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    graphs = {f"k{n}": (n, tuple(itertools.combinations(range(n), 2))) for n in (1, 2, 4, 5)}
    graphs.update({f"p{n}": (n, tuple((i, i + 1) for i in range(n - 1)))
                   for n in (*range(2, 9), 32)})
    graphs.update({f"c{n}": (n, tuple((i, (i + 1) % n) for i in range(n))) for n in range(3, 10)})
    cycle = tuple((i, (i + 1) % 5) for i in range(5))
    graphs.update({"k33": (6, tuple((u, v) for u in range(3) for v in range(3, 6))),
                   "star6": (6, tuple((0, v) for v in range(1, 6))),
                   "wheel7": (7, tuple((i + 1, (i + 1) % 6 + 1) for i in range(6))
                              + tuple((0, v) for v in range(1, 7))),
                   "q3": (8, tuple((u, u ^ (1 << b)) for u in range(8) for b in range(3)
                                   if u < u ^ (1 << b))),
                   "grid34": (12, tuple((u, v) for u, v in itertools.combinations(range(12), 2)
                                        if (v == u + 1 and u // 4 == v // 4) or v == u + 4)),
                   "petersen": (10, cycle + tuple((i, i + 5) for i in range(5))
                                + tuple((i + 5, (i + 2) % 5 + 5) for i in range(5))),
                   "tree": (7, ((0, 1), (1, 2), (1, 3), (0, 4), (4, 5), (4, 6))),
                   "two_triangles": (6, ((0, 1), (1, 2), (2, 0), (3, 4), (4, 5), (5, 3))),
                   "null": (0, ()), "isolates": (3, ()),
                   "triangle_after_isolate": (4, ((1, 2), (2, 3), (3, 1)))})
    versions = "; ".join(f"{p} {version(p)}" for p in ("mpmath", "numpy", "scipy", "sympy"))
    lines = [f"# gen_metric_more.py version 1.0; Python {platform.python_version()}; {versions}",
             (f"# date {args.date}; precision exact integers; rule exact equality; "
             "o: Python BFS; x: scipy shortest_path; columns function case graph ints error o x")]
    functions = ("eccentricity", "center", "periphery", "is_bipartite", "odd_girth",
                 "hyper_wiener_index", "degree_distance", "gutman_index")
    for case, (n, edges) in graphs.items():
        adjacency = [{b if a == u else a for a, b in edges if u in (a, b)} for u in range(n)]
        d = []
        for s in range(n):
            row, queue = [-1] * n, [s]
            row[s] = 0
            for u in queue:
                for w in adjacency[u]:
                    if row[w] < 0:
                        row[w] = row[u] + 1
                        queue.append(w)
            d.append(row)
        matrix = np.array([[int(v in adjacency[u]) for v in range(n)] for u in range(n)])
        x = shortest_path(matrix, directed=False, unweighted=True) if n else []
        x = [[int(v) if np.isfinite(v) else -1 for v in row] for row in x]
        assert d == x, case
        encoded = f"{n}:" + ",".join(f"{a}-{b}" for a, b in edges)
        for v in range(max(1, n)):
            for i, (fn, o, second) in enumerate(zip(functions, values(n, edges, d, v),
                                                    values(n, edges, x, v), strict=True)):
                if v and i:
                    continue
                error = "InvalidInput:v" if not n and i == 0 else "NoValue" if o is None else "-"
                lines.append(f"{fn}\t{case}\t{encoded}\t{v if i == 0 else '-'}\t{error}\t"
                             f"{o if error == '-' else '-'}\t{second if error == '-' else '-'}")
        lines.extend(f"eccentricity\t{case}_range\t{encoded}\t{v}\tInvalidInput:v\t-\t-"
                     for v in (n, 32))
    target = pathlib.Path(__file__).resolve().parents[2] / "tests/data/metric_more.tsv"
    target.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
