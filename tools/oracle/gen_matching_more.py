"""Generate exact matching fixtures (number, maximum, Hosoya, edge cover) without the crate."""

import argparse
import functools
import itertools
import pathlib
import platform
from collections.abc import Iterator

import numpy as np

Edges = list[tuple[int, int]]


def cases() -> Iterator[tuple[str, int, Edges]]:
    """Yield named simple graphs from their defining edge predicates."""
    rng = np.random.default_rng(20261201)
    definitions = [
        ("null", 0, lambda _u, _v: False), ("K1", 1, lambda _u, _v: True),
        ("K2", 2, lambda _u, _v: True), ("P5", 5, lambda u, v: v == u + 1),
        ("C6", 6, lambda u, v: v == u + 1 or (u, v) == (0, 5)),
        ("C7", 7, lambda u, v: v == u + 1 or (u, v) == (0, 6)),
        ("K5", 5, lambda _u, _v: True), ("K3_4", 7, lambda u, v: u < 3 <= v),
        ("star7", 7, lambda u, _v: u == 0),
        ("Petersen", 10, lambda u, v: (u < 5 and (v == u + 1 or (u, v) == (0, 4)))
         or v == u + 5 or (u >= 5 and v - u in (2, 3))),
        ("grid3_4", 12, lambda u, v: v == u + 4 or (v == u + 1 and v % 4 != 0)),
        ("random9", 9, lambda _u, _v: rng.random() < 0.3),
        ("random12", 12, lambda _u, _v: rng.random() < 0.2),
        ("isolated", 6, lambda u, v: v == u + 1 and v < 4),
        ("P32", 32, lambda u, v: v == u + 1),
        ("C32", 32, lambda u, v: v == u + 1 or (u, v) == (0, 31)),
    ]
    for name, n, predicate in definitions:
        yield name, n, [(u, v) for u, v in itertools.combinations(range(n), 2)
                        if predicate(u, v)]


def recursion(n: int, edges: Edges) -> tuple[int, int]:
    """Route O: matching number and matching count by recursion on the lowest vertex."""
    adj = [0] * n
    for u, v in edges:
        adj[u] |= 1 << v
        adj[v] |= 1 << u

    @functools.cache
    def nu(s: int) -> int:
        if s == 0:
            return 0
        v = (s & -s).bit_length() - 1
        rest = s & ~(1 << v)
        best = nu(rest)
        for u in range(n):
            if adj[v] & rest & 1 << u:
                best = max(best, 1 + nu(rest & ~(1 << u)))
        return best

    @functools.cache
    def count(s: int) -> int:
        if s == 0:
            return 1
        v = (s & -s).bit_length() - 1
        rest = s & ~(1 << v)
        return count(rest) + sum(count(rest & ~(1 << u))
                                 for u in range(n) if adj[v] & rest & 1 << u)

    return nu((1 << n) - 1), count((1 << n) - 1)


def brute(n: int, edges: Edges) -> tuple[int, int, int]:
    """Route X: all edge subsets give matching number, matching count, edge cover number."""
    best_match, matchings, best_cover = 0, 0, n + 1
    for mask in range(1 << len(edges)):
        chosen = [edges[i] for i in range(len(edges)) if mask >> i & 1]
        ends = [x for e in chosen for x in e]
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
        nu, count = recursion(n, edges)
        x = brute(n, edges) if len(edges) <= 20 else None
        if x is not None:
            assert x[:2] == (nu, count), f"O/X mismatch: {name}"
        isolated = any(all(v not in e for e in edges) for v in range(n))
        cover = n - nu
        if x is not None and not isolated:
            assert x[2] == cover, f"cover mismatch: {name}"
        rows = [("matching_number", nu, x and x[0])]
        if n <= 12:
            rows += [("maximum_matching", nu, x and x[0]), ("hosoya_index", count, x and x[1])]
            rows.append(("edge_cover_number", None if isolated else cover,
                         None if isolated else x and x[2]))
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
