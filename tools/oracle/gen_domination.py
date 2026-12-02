"""Generate exact domination references using inclusion-exclusion and subset census."""
import argparse
import importlib.metadata
import itertools
import math
import pathlib
import platform


def exact(n: int, edges: tuple) -> tuple:
    """Route O: inclusion-exclusion and independent-set recursion."""
    closed = [1 << v for v in range(n)]
    for u, v in edges:
        closed[u] |= 1 << v
        closed[v] |= 1 << u
    poly = [0] * (n + 1)
    def visit(v: int, covered: int, sign: int) -> None:
        if v == n:
            free = n - covered.bit_count()
            for k in range(free + 1):
                poly[k] += sign * math.comb(free, k)
            return
        visit(v + 1, covered, sign)
        visit(v + 1, covered | closed[v], -sign)
    visit(0, 0, 1)
    def independent(available: int, covered: int, size: int) -> tuple:
        if not available:
            return (size if covered == (1 << n) - 1 else n + 1), size
        v = (available & -available).bit_length() - 1
        a, b = independent(available ^ (1 << v), covered, size)
        c, d = independent(available & ~closed[v], covered | closed[v], size + 1)
        return min(a, c), max(b, d)
    minimum, alpha = independent((1 << n) - 1, 0, 0)
    return poly, next(k for k, value in enumerate(poly) if value), minimum, n - alpha

def census(n: int, edges: tuple) -> tuple:
    """Route S: direct vertex subsets, testing domination and independence by definition."""
    assert n <= 16
    poly, minimum, alpha = [0] * (n + 1), n + 1, 0
    for bits in range(1 << n):
        chosen = {v for v in range(n) if bits & (1 << v)}
        independent = all(u not in chosen or v not in chosen for u, v in edges)
        dominated = chosen | {v for u, v in edges if u in chosen} | {
            u for u, v in edges if v in chosen}
        if independent:
            alpha = max(alpha, len(chosen))
        if len(dominated) == n:
            poly[len(chosen)] += 1
            if independent:
                minimum = min(minimum, len(chosen))
    return poly, next(k for k, value in enumerate(poly) if value), minimum, n - alpha

def main() -> None:
    """Compare routes and write data with exact-equality provenance metadata."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    graphs = {f"k{n}": (n, tuple(itertools.combinations(range(n), 2))) for n in (0, 1, 2, 4, 5)}
    graphs.update({f"p{n}": (n, tuple((v, v + 1) for v in range(n - 1))) for n in range(2, 9)})
    graphs.update({f"c{n}": (n, tuple((v, (v + 1) % n) for v in range(n))) for n in range(3, 10)})
    graphs.update({f"k{a}{b}": (a + b, tuple((u, a + v) for u in range(a) for v in range(b)))
                   for a, b in ((3, 3), (2, 4))})
    graphs.update({"star7": (7, tuple((0, v) for v in range(1, 7))),
                   "wheel7": (7, tuple((0, v) for v in range(1, 7))
                              + tuple((v, v % 6 + 1) for v in range(1, 7))),
                   "q3": (8, tuple((u, u ^ (1 << b)) for u in range(8) for b in range(3)
                                   if u < u ^ (1 << b))),
                   "petersen": (10, tuple((v, (v + 1) % 5) for v in range(5))
                                + tuple((v, v + 5) for v in range(5))
                                + tuple((v + 5, (v + 2) % 5 + 5) for v in range(5))),
                   "grid33": (9, tuple((v, v + d) for v in range(9) for d in (1, 3)
                                       if v + d < 9 and (d == 3 or v % 3 < 2))),
                   "tree": (7, ((0, 1), (0, 2), (1, 3), (1, 4), (2, 5), (5, 6))),
                   "edgeless5": (5, ())})
    versions = []
    for name in ("mpmath", "numpy", "scipy", "sympy"):
        try:
            versions.append(f"{name} {importlib.metadata.version(name)}")
        except importlib.metadata.PackageNotFoundError:
            versions.append(f"{name} not installed (not used)")
    lines = [(f"# gen_domination.py version 1.0; Python {platform.python_version()}; "
              + "; ".join(versions)),
             (f"# date {args.date}; precision exact Python integers; rule exact equality; "
              "o: inclusion-exclusion/independent recursion; x: route S subset census; "
              "columns function case graph ints error o x")]
    names = ("domination_polynomial", "domination_number",
             "independent_domination_number", "vertex_cover_number")
    for case, (n, edges) in graphs.items():
        o, x = exact(n, edges), census(n, edges)
        assert o == x, case
        encoded = f"{n}:" + ",".join(f"{u}-{v}" for u, v in edges)
        for function, result in zip(names, o, strict=True):
            if function != names[0] and case != "petersen":
                continue
            value = ",".join(map(str, result)) if isinstance(result, list) else str(result)
            lines.append(f"{function}\t{case}\t{encoded}\t-\t-\t{value}\t{value}")
    encoded = "25:" + ",".join(f"{v}-{v + 1}" for v in range(24))
    lines.extend(f"{name}\tp25\t{encoded}\t-\tInvalidInput:g\t-\t-" for name in names[:2])
    pathlib.Path(__file__).resolve().parents[2].joinpath("tests/data/domination.tsv").write_text(
        "\n".join(lines) + "\n", encoding="utf-8")

if __name__ == "__main__":
    main()
