"""Generate exact flow and reliability data; stop if independent routes differ.

Run with python3 -I tools/oracle/gen_tutte_more.py --date YYYY-MM-DD.
Only standard-library integer arithmetic is needed; no library code is called.
"""

import argparse
import importlib.metadata
import itertools
import math
import pathlib
import platform
from fractions import Fraction


def forest(n: int, edges: tuple) -> tuple:
    """Return a spanning forest and its cotree using component labels."""
    labels = list(range(n))
    tree, cotree = [], []
    for u, v in edges:
        a, b = labels[u], labels[v]
        if a == b:
            cotree.append((u, v))
        else:
            tree.append((u, v))
            labels = [a if x == b else x for x in labels]
    return tree, cotree


def tutte(n: int, edges: tuple) -> dict:
    """Compute route O by multigraph deletion-contraction."""
    if not edges:
        return {(0, 0): 1}
    (u, v), rest = edges[0], edges[1:]
    if u == v:
        return {(i, j + 1): c for (i, j), c in tutte(n, rest).items()}
    contracted = tuple((u if a == v else a, u if b == v else b) for a, b in rest)
    if len(forest(n, rest)[0]) < len(forest(n, edges)[0]):
        return {(i + 1, j): c for (i, j), c in tutte(n, contracted).items()}
    out = tutte(n, rest)
    for key, value in tutte(n, contracted).items():
        out[key] = out.get(key, 0) + value
    return out


def expand(out: list, offset: int, power: int, scale: int) -> None:
    """Accumulate scale times x^offset (1-x)^power in ascending coefficients."""
    for k in range(power + 1):
        out[offset + k] += scale * math.comb(power, k) * (-1) ** k


def trim(coeffs: list) -> list:
    """Remove trailing zeros, keeping the constant coefficient."""
    while len(coeffs) > 1 and coeffs[-1] == 0:
        coeffs.pop()
    return coeffs


def transforms(n: int, edges: tuple) -> tuple:
    """Expand the Tutte substitutions for route O."""
    rank = len(forest(n, edges)[0])
    nullity = len(edges) - rank
    flow, reliability = [0] * (len(edges) + 1), [0] * (len(edges) + 1)
    for (i, j), value in tutte(n, edges).items():
        if i == 0:
            expand(flow, 0, j, (-1) ** nullity * value)
        if rank == n - 1:
            expand(reliability, rank, nullity - j, value)
    if n <= 1:
        reliability[0] = 1
    return trim(flow), trim(reliability)


def flow_count(n: int, edges: tuple, modulus: int) -> int:
    """Count nonzero modular flows by cotree values and leaf elimination."""
    tree, cotree = forest(n, edges)
    # Each forest edge is oriented from the removed leaf to its surviving neighbor.
    elimination = []
    while tree:
        degrees = [sum(v in e for e in tree) for v in range(n)]
        leaf = degrees.index(1)
        edge = next(e for e in tree if leaf in e)
        elimination.append((leaf, edge[1] if edge[0] == leaf else edge[0]))
        tree.remove(edge)
    count = 0
    for values in itertools.product(range(1, modulus), repeat=len(cotree)):
        balance = [0] * n
        for (u, v), value in zip(cotree, values, strict=True):
            balance[u] += value
            balance[v] -= value
        for u, v in elimination:
            if balance[u] % modulus == 0:
                break
            balance[v] += balance[u]
        else:
            count += 1
    return count


def interpolate(values: list) -> list:
    """Interpolate values at 1 through degree+1 using exact Lagrange arithmetic."""
    result = [Fraction(0)] * len(values)
    for x, value in enumerate(values, 1):
        basis = [Fraction(value)]
        for y in range(1, len(values) + 1):
            if y != x:
                product = [Fraction(0)] * (len(basis) + 1)
                for k, coeff in enumerate(basis):
                    product[k] -= coeff * y / (x - y)
                    product[k + 1] += coeff / (x - y)
                basis = product
        result = [a + b for a, b in zip(result, basis, strict=True)]
    assert all(c.denominator == 1 for c in result)
    return trim([int(c) for c in result])


def subsets(n: int, edges: tuple) -> list:
    """Count connected spanning edge subsets for route S reliability."""
    out = [0] * (len(edges) + 1)
    for mask in range(1 << len(edges)):
        chosen = tuple(e for k, e in enumerate(edges) if mask >> k & 1)
        if n <= 1 or len(forest(n, chosen)[0]) == n - 1:
            expand(out, len(chosen), len(edges) - len(chosen), 1)
    return trim(out)


def main() -> None:
    """Check both routes and write exact TSV rows with provenance metadata."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    graphs = {f"k{n}": (n, tuple(itertools.combinations(range(n), 2))) for n in (1, 2, 4, 5, 8)}
    graphs.update({f"k{a}{b}": (a + b, tuple((u, a + v) for u in range(a) for v in range(b)))
                   for a, b in ((3, 3), (2, 4))})
    graphs.update({f"p{n}": (n, tuple((i, i + 1) for i in range(n - 1))) for n in (4, 9)})
    cycle = tuple((i, (i + 1) % 5) for i in range(5))
    graphs.update({"c5": (5, cycle), "wheel6": (6, tuple((u + 1, v + 1) for u, v in cycle)
                   + tuple((0, v) for v in range(1, 6))),
                   "q3": (8, tuple((v, v ^ (1 << b)) for v in range(8) for b in range(3)
                                   if v < v ^ (1 << b))),
                   "petersen": (10, cycle + tuple((i, i + 5) for i in range(5))
                                + tuple((i + 5, (i + 2) % 5 + 5) for i in range(5))),
                   "two_triangles": (6, ((0, 1), (1, 2), (2, 0), (3, 4), (4, 5), (5, 3))),
                   "bridge": (4, ((0, 1), (1, 2), (2, 0), (2, 3))), "null": (0, ()),
                   "isolates": (3, ())})
    versions = []
    for name in ("mpmath", "numpy", "scipy", "sympy"):
        try:
            versions.append(f"{name} {importlib.metadata.version(name)}")
        except importlib.metadata.PackageNotFoundError:
            versions.append(f"{name} not installed (not used)")
    lines = [f"# gen_tutte_more.py version 1.0; Python {platform.python_version()}; "
             + "; ".join(versions), (f"# date {args.date}; precision exact integers/fractions; "
             "rule exact equality; o: Tutte transform; x: independent route S; "
             "columns function case graph ints error o x")]
    for case, (n, edges) in graphs.items():
        encoded = f"{n}:" + ",".join(f"{u}-{v}" for u, v in edges)
        if len(edges) > 24:
            pairs = [("-", "-")] * 2
        else:
            expected = transforms(n, edges)
            degree = len(edges) - len(forest(n, edges)[0])
            independent = (interpolate([flow_count(n, edges, k) for k in range(1, degree + 2)]),
                           subsets(n, edges))
            assert expected == independent, (case, expected, independent)
            pairs = [( ",".join(map(str, o)), ",".join(map(str, s)))
                     for o, s in zip(expected, independent, strict=True)]
        for function, (o, second) in zip(("flow_polynomial", "reliability_polynomial"), pairs,
                                         strict=True):
            error = "InvalidInput:g" if len(edges) > 24 else "-"
            lines.append(f"{function}\t{case}\t{encoded}\t-\t{error}\t{o}\t{second}")
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data" / "tutte_more.tsv"
    target.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
