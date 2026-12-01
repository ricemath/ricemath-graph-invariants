"""Generate exact flow and reliability data; stop if independent routes differ.

Run with python3 -I tools/oracle/gen_tutte_more.py --date YYYY-MM-DD.
Uses the seed oracle helpers; mpmath, numpy, scipy and sympy must be installed.
"""
import argparse
import importlib.metadata
import importlib.util
import itertools
import math
import pathlib
import platform


def expand(out: list, offset: int, power: int, scale: int) -> None:
    """Accumulate scale times x^offset (1-x)^power in ascending coefficients."""
    for k in range(power + 1):
        out[offset + k] += scale * math.comb(power, k) * (-1) ** k


def transforms(n: int, edges: tuple, tutte: dict, rank: int) -> tuple:
    """Expand the Tutte substitutions for route O."""
    degree = len(edges) - rank
    flow, reliability = [0] * (len(edges) + 1), [0] * (len(edges) + 1)
    for (i, j), value in tutte.items():
        if i == 0:
            expand(flow, 0, j, (-1) ** degree * value)
        if rank == n - 1:
            expand(reliability, rank, degree - j, value)
    if n <= 1:
        reliability[0] = 1
    for coeffs in (flow, reliability):
        while len(coeffs) > 1 and coeffs[-1] == 0:
            coeffs.pop()
    return flow, reliability


def flow_count(n: int, edges: tuple, modulus: int) -> int:
    """Count nonzero modular flows by cotree values and leaf elimination."""
    labels = list(range(n))
    tree, cotree = [], []
    for u, v in edges:
        a, b = labels[u], labels[v]
        if a == b:
            cotree.append((u, v))
        else:
            tree.append((u, v))
            labels = [a if x == b else x for x in labels]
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


def main() -> None:
    """Check both routes and write exact TSV rows with provenance metadata."""
    source = pathlib.Path(__file__).with_name("formulas.py")
    spec = importlib.util.spec_from_file_location("formulas", source)
    assert spec is not None
    assert spec.loader is not None
    oracle = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(oracle)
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
            rank = oracle.rank(n, edges)
            degree = len(edges) - rank
            expected = transforms(n, edges, oracle.tutte_o(n, edges), rank)
            connected = [0] * (len(edges) + 1)
            for mask in range(1 << len(edges)):
                chosen = [e for k, e in enumerate(edges) if mask >> k & 1]
                if n <= 1 or oracle.rank(n, chosen) == n - 1:
                    expand(connected, len(chosen), len(edges) - len(chosen), 1)
            while len(connected) > 1 and connected[-1] == 0:
                connected.pop()
            independent = (oracle.interpolate([(k, flow_count(n, edges, k))
                                               for k in range(1, degree + 2)]), connected)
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
