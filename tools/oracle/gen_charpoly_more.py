"""Generate exact signless and distance polynomial fixtures without the Rust crate."""

import argparse
import importlib.metadata
import itertools
import pathlib
import platform
from collections.abc import Iterator
from fractions import Fraction

import numpy as np


def cases() -> Iterator[tuple[str, int, list[tuple[int, int]]]]:
    """Yield named simple graphs from their defining edge predicates."""
    rng = np.random.default_rng(20261201)
    definitions = [
        ("null", 0, lambda _u, _v: False), ("K1", 1, lambda _u, _v: True),
        ("K2", 2, lambda _u, _v: True), ("P5", 5, lambda u, v: v == u + 1),
        ("C6", 6, lambda u, v: v == u + 1 or (u, v) == (0, 5)),
        ("K5", 5, lambda _u, _v: True), ("K3_4", 7, lambda u, v: u < 3 <= v),
        ("star7", 7, lambda u, _v: u == 0),
        ("W7", 7, lambda u, v: u == 0 or v == u + 1 or (u, v) == (1, 6)),
        ("Q4", 16, lambda u, v: (u ^ v).bit_count() == 1),
        ("Petersen", 10, lambda u, v: (u < 5 and (v == u + 1 or (u, v) == (0, 4)))
         or v == u + 5 or (u >= 5 and v - u in (2, 3))),
        ("grid3_4", 12, lambda u, v: v == u + 4 or (v == u + 1 and v % 4 != 0)),
        ("random12", 12, lambda u, v: v == u + 1 or rng.random() < 0.3),
        ("K32", 32, lambda _u, _v: True),
        ("Q5", 32, lambda u, v: (u ^ v).bit_count() == 1),
        ("C32", 32, lambda u, v: v == u + 1 or (u, v) == (0, 31)),
        ("disconnected", 4, lambda u, v: (u, v) in ((0, 1), (2, 3))),
    ]
    for name, n, predicate in definitions:
        yield name, n, [(u, v) for u, v in itertools.combinations(range(n), 2)
                        if predicate(u, v)]


def matrix(n: int, edges: list[tuple[int, int]], kind: str) -> list[list[int]] | None:
    """Build Q directly, or distances by Floyd-Warshall (independent of Rust BFS)."""
    a = [[0] * n for _ in range(n)]
    for u, v in edges:
        a[u][v] = a[v][u] = 1
    if kind == "signless_laplacian":
        for u in range(n):
            a[u][u] = sum(a[u])
        return a
    d = [[0 if u == v else (1 if a[u][v] else n + 1) for v in range(n)]
         for u in range(n)]
    for k in range(n):
        for u in range(n):
            for v in range(n):
                d[u][v] = min(d[u][v], d[u][k] + d[k][v])
    return None if any(value > n for row in d for value in row) else d


def leverrier(a: list[list[int]]) -> tuple[list[int], bool]:
    """Return route O coefficients and whether every specified i128 operation fits."""
    n = len(a)
    b = [[0] * n for _ in range(n)]
    c = [0] * n + [1]
    fits = True

    def checked(value: int) -> int:
        nonlocal fits
        fits &= -(1 << 127) <= value < (1 << 127)
        return value

    def dot(i: int, j: int) -> int:
        total = 0
        for t in range(n):
            total = checked(total + checked(a[i][t] * b[t][j]))
        return total

    for k in range(1, n + 1):
        product = [[dot(i, j) for j in range(n)] for i in range(n)]
        for i in range(n):
            product[i][i] = checked(product[i][i] + c[n + 1 - k])
        b = product
        trace = 0
        for i in range(n):
            trace = checked(trace + dot(i, i))
        assert trace % k == 0, "nonintegral trace"
        c[n - k] = checked(-checked(trace // k))
    return c, fits


def determinant(a: list[list[int]], x: int) -> Fraction:
    """Evaluate det(xI-M) with Fraction Gaussian elimination for route S."""
    n = len(a)
    b = [[Fraction((x if i == j else 0) - a[i][j]) for j in range(n)]
         for i in range(n)]
    result = Fraction(1)
    for k in range(n):
        pivot = next((i for i in range(k, n) if b[i][k]), None)
        if pivot is None:
            return Fraction(0)
        if pivot != k:
            b[k], b[pivot] = b[pivot], b[k]
            result = -result
        value = b[k][k]
        result *= value
        for i in range(k + 1, n):
            factor = b[i][k] / value
            for j in range(k + 1, n):
                b[i][j] -= factor * b[k][j]
    return result


def interpolate(a: list[list[int]]) -> list[int]:
    """Interpolate n+1 integer samples in the Newton forward-difference basis."""
    n = len(a)
    differences = [determinant(a, x) for x in range(n + 1)]
    result = [Fraction(0)] * (n + 1)
    basis = [Fraction(1)]
    for k in range(n + 1):
        for i, coefficient in enumerate(basis):
            result[i] += differences[0] * coefficient
        differences = [v - u for u, v in itertools.pairwise(differences)]
        following = [Fraction(0)] * (len(basis) + 1)
        for i, coefficient in enumerate(basis):
            following[i] -= k * coefficient / (k + 1)
            following[i + 1] += coefficient / (k + 1)
        basis = following
    assert all(c.denominator == 1 for c in result), "nonintegral interpolation"
    return [int(c) for c in result]


def main() -> None:
    """Write deterministic TSV rows after independent exact and numeric checks."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    try:
        mpmath_version = importlib.metadata.version("mpmath")
    except importlib.metadata.PackageNotFoundError:
        mpmath_version = "not-installed (not used)"
    lines = ["# gen_charpoly_more.py version 1; exact equality; integer/Fraction precision",
             (f"# date {args.date}; Python {platform.python_version()}; "
             f"mpmath {mpmath_version}; numpy {np.__version__}"),
             "# O: checked-range Python LeVerrier; S: Fraction determinant interpolation",
             "# X: numpy.poly(eigvalsh), rounded, n <= 12; coefficients ascending",
             "# function\tcase\tgraph\tints\terror\to\tx"]
    for name, n, edges in cases():
        encoded = f"{n}:" + (",".join(f"{u}-{v}" for u, v in edges) or "-")
        for kind in ("signless_laplacian", "distance"):
            a = matrix(n, edges, kind)
            oracle, fits = leverrier(a) if a is not None else (None, False)
            if a is not None:
                assert oracle == interpolate(a), f"O/S mismatch: {name} {kind}"
            external = "-"
            if fits and n <= 12:
                eigenvalues = np.linalg.eigvalsh(np.array(a, dtype=float).reshape(n, n))
                values = [round(v) for v in np.atleast_1d(np.poly(eigenvalues))[::-1]]
                assert values == oracle, f"O/X mismatch: {name} {kind}"
                external = ",".join(map(str, values))
            value = ",".join(map(str, oracle)) if fits else "-"
            error = "-" if fits else "NoValue"
            lines.append("\t".join((f"{kind}_characteristic_polynomial", name, encoded,
                                    "-", error, value, external)))
    target = pathlib.Path(__file__).resolve().parents[2] / "tests/data/charpoly_more.tsv"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
