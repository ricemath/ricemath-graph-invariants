"""Generate exact signless and distance polynomial fixtures without the Rust crate."""

import argparse
import importlib.metadata
import importlib.util
import itertools
import pathlib
import platform
from collections.abc import Iterator

import numpy as np

# Load the seed oracle by path so isolated Python (-I) also works.
seed = importlib.util.spec_from_file_location(
    "formulas", pathlib.Path(__file__).with_name("formulas.py"))
assert seed is not None, "missing seed oracle"
assert seed.loader is not None, "missing seed oracle loader"
F = importlib.util.module_from_spec(seed)
seed.loader.exec_module(F)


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


def leverrier(a: list[list[int]]) -> tuple[list[int], bool]:
    """Return route O coefficients and whether every specified i128 operation fits."""
    n = len(a)
    b = [[0] * n for _ in range(n)]
    c = [0] * n + [1]
    fits = True
    lower, upper = -(1 << 127), 1 << 127
    def dot(i: int, j: int) -> int:
        nonlocal fits
        total = 0
        for t in range(n):
            term = a[i][t] * b[t][j]
            total += term
            fits &= lower <= term < upper and lower <= total < upper
        return total
    for k in range(1, n + 1):
        product = [[dot(i, j) for j in range(n)] for i in range(n)]
        for i in range(n):
            product[i][i] += c[n + 1 - k]
            fits &= lower <= product[i][i] < upper
        b = product
        trace = 0
        for i in range(n):
            trace += dot(i, i)
            fits &= lower <= trace < upper
        assert trace % k == 0, "nonintegral trace"
        c[n - k] = -(trace // k)
        fits &= lower <= c[n - k] < upper
    return c, fits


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
            g = (n, edges)
            a = F.lap_matrix(g, sign=1) if kind == "signless_laplacian" else F.distances_s(g)
            oracle: list[int] = []
            fits = False
            if all(value >= 0 for row in a for value in row):
                oracle, fits = leverrier(a)
                samples = [(x, F.det_fraction([
                    [(x if i == j else 0) - a[i][j] for j in range(n)]
                    for i in range(n)])) for x in range(n + 1)]
                assert oracle == F.interpolate(samples), f"O/S mismatch: {name} {kind}"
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
