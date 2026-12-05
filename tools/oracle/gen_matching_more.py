"""Generate exact matching fixtures (number, maximum, Hosoya, edge cover) without the crate."""

import argparse
import importlib.util
import itertools
import pathlib
import platform

import numpy as np

seed = importlib.util.spec_from_file_location(
    "formulas", pathlib.Path(__file__).with_name("formulas.py"))
assert seed is not None, "missing seed oracle"
assert seed.loader is not None, "missing loader"
F = importlib.util.module_from_spec(seed)
seed.loader.exec_module(F)
Edges = list[tuple[int, int]]


def cases() -> list[tuple[str, int, Edges]]:
    """Return named simple graphs as (name, order, edges)."""
    rng = np.random.default_rng(20261201)
    sizes = {"null": 0, "K1": 1, "K2": 2, "P5": 5, "C6": 6, "C7": 7, "K5": 5, "K3_4": 7,
             "star7": 7, "Petersen": 10, "grid3_4": 12, "random9": 9, "random12": 12,
             "isolated": 6, "P32": 32, "C32": 32}
    full = {k: list(itertools.combinations(range(n), 2)) for k, n in sizes.items()}
    path = {k: [(u, u + 1) for u in range(n - 1)] for k, n in sizes.items()}
    edges = {"null": [], "K1": [], "K2": full["K2"], "P5": path["P5"],
             "C6": [*path["C6"], (0, 5)], "C7": [*path["C7"], (0, 6)], "K5": full["K5"],
             "K3_4": [(u, v) for u, v in full["K3_4"] if u < 3 <= v],
             "star7": [(0, v) for v in range(1, 7)],
             "Petersen": [*path["P5"], (0, 4), *[(u, u + 5) for u in range(5)],
                          *[(5 + u, 5 + (u + 2) % 5) for u in range(5)]],
             "grid3_4": [(u, u + 4) for u in range(8)]
             + [(u, u + 1) for u in range(12) if u % 4 != 3],
             "random9": [e for e in full["random9"] if rng.random() < 0.3],
             "random12": [e for e in full["random12"] if rng.random() < 0.2],
             "isolated": path["isolated"][:3], "P32": path["P32"],
             "C32": [*path["C32"], (0, 31)]}
    return [(k, n, edges[k]) for k, n in sizes.items()]


def brute(n: int, edges: Edges) -> tuple[int, int, int]:
    """Route X: all edge subsets give matching number, matching count, edge cover number."""
    best_match, matchings, best_cover = 0, 0, n + 1
    for mask in range(1 << len(edges)):
        chosen = [edges[i] for i in range(len(edges)) if mask >> i & 1]
        ends = list(itertools.chain.from_iterable(chosen))
        if len(set(ends)) == len(ends):
            matchings += 1
            best_match = max(best_match, len(chosen))
        if len(set(ends)) == n:
            best_cover = min(best_cover, len(chosen))
    return best_match, matchings, best_cover


def main() -> None:
    """Write deterministic TSV rows; stop on any difference between the routes."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    lines = ["# gen_matching_more.py version 1; Python " + platform.python_version()
             + "; date " + args.date + "; exact integers; rule exact equality",
             "# o: Python recursion; x: brute force over edge subsets (m <= 20)",
             "# function\tcase\tgraph\tints\terror\to\tx"]
    for name, n, edges in cases():
        encoded = f"{n}:" + (",".join(f"{u}-{v}" for u, v in edges) or "-")
        poly = F.matching_o(F.adjacency((n, edges)), frozenset(range(n)))
        nu = (n - next(i for i, c in enumerate(poly) if c)) // 2
        count = sum(abs(c) for c in poly)
        x = brute(n, edges) if len(edges) <= 20 else None
        if x is not None:
            assert x[:2] == (nu, count), f"O/X mismatch: {name}"
        isolated = any(all(v not in e for e in edges) for v in range(n))
        cover = n - nu
        if x is not None and not isolated:
            assert x[2] == cover, f"cover mismatch: {name}"
        rows: list[tuple[str, int | None, int | None]] = [("matching_number", nu, x and x[0])]
        if n <= 12:
            rows += [("maximum_matching", nu, x and x[0]), ("hosoya_index", count, x and x[1])]
            rows.append(("edge_cover_number", None if isolated else cover,
                         None if isolated or x is None else x[2]))
        for function, o, ext in rows:
            lines.append("\t".join((function, name, encoded, "-",
                                    "-" if o is not None else "NoValue",
                                    "-" if o is None else str(o),
                                    "-" if ext is None else str(ext))))
    target = pathlib.Path(__file__).resolve().parents[2] / "tests/data/matching_more.tsv"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
