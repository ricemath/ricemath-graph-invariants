"""Generate exact family counts with independent formal-series and census checks."""

import argparse
import importlib.metadata
import itertools
import math
import pathlib
import platform
from fractions import Fraction

LIMITS = {"labeled_rooted_tree_count": 27, "labeled_forest_count": 28,
          "unlabeled_rooted_tree_count": 84}
U128 = (1 << 128) - 1


def rooted_counts(top: int) -> list[int]:
    """Evaluate the divisor-sum recurrence with exact division."""
    a = [0, 1] + [0] * (top - 1)
    for n in range(1, top):
        numerator = sum(sum(d * a[d] for d in range(1, k + 1) if k % d == 0)
                        * a[n - k + 1] for k in range(1, n + 1))
        assert numerator % n == 0
        assert numerator <= U128
        a[n + 1] = numerator // n
    return a


def euler_counts(top: int) -> list[int]:
    """Build rooted trees from multisets of smaller rooted branches."""
    a = [0, 1]
    for n in range(2, top + 1):
        product = [1] + [0] * (n - 1)
        for k in range(1, n):
            updated = [0] * n
            for j in range(n):
                for copies in range((n - 1 - j) // k + 1):
                    updated[j + copies * k] += product[j] * math.comb(a[k] + copies - 1, copies)
            product = updated
        a.append(product[n - 1])
    return a


def forest_counts(top: int) -> tuple[list[int], list[int]]:
    """Compare component recurrence with exp(T(x)) in exact rational series."""
    trees = [0] + [1 if n == 1 else n ** (n - 2) for n in range(1, top + 1)]
    forests = [1]
    series = [Fraction(1)] + [Fraction(0)] * top
    power = series.copy()
    for components in range(1, top + 1):
        power = [sum((power[n - k] * Fraction(trees[k], math.factorial(k))
                      for k in range(1, n + 1)), Fraction(0)) for n in range(top + 1)]
        series = [v + p / math.factorial(components) for v, p in zip(series, power, strict=True)]
    for n in range(1, top + 1):
        forests.append(sum(math.comb(n - 1, k - 1) * trees[k] * forests[n - k]
                           for k in range(1, n + 1)))
    return forests, [int(v * math.factorial(n)) for n, v in enumerate(series)]


def census(n: int) -> tuple[int, int, int]:
    """Enumerate all edge subsets and canonical rooted encodings of trees."""
    edges = list(itertools.combinations(range(n), 2))
    forests, rooted = 0, 0
    shapes: set[str] = set()
    for mask in range(1 << len(edges)):
        parent = list(range(n))
        adjacency: list[list[int]] = [[] for _ in range(n)]
        count = 0
        for i, (u, v) in enumerate(edges):
            if mask & (1 << i):
                a, b = u, v
                while parent[a] != a:
                    a = parent[a]
                while parent[b] != b:
                    b = parent[b]
                if a == b:
                    break
                parent[a] = b
                adjacency[u].append(v)
                adjacency[v].append(u)
                count += 1
        else:
            forests += 1
            if n and count == n - 1:
                rooted += n
                shapes.update(encoding(adjacency, root, -1) for root in range(n))
    return rooted, forests, len(shapes)


def encoding(adjacency: list[list[int]], root: int, parent: int) -> str:
    """Return the balanced-parenthesis canonical form of a rooted tree."""
    return "(" + "".join(sorted(encoding(adjacency, v, root)
                               for v in adjacency[root] if v != parent)) + ")"


def version(package: str) -> str:
    """Report the installed distribution version without importing package code."""
    try:
        return importlib.metadata.version(package)
    except importlib.metadata.PackageNotFoundError:
        return "unavailable (not used; exact standard-library arithmetic)"


def main() -> None:
    """Validate routes and limits, then write the generated TSV."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rooted = rooted_counts(84)
    assert rooted == euler_counts(84)
    forests, series = forest_counts(28)
    assert forests == series
    labeled = [0] + [n ** (n - 1) for n in range(1, 28)]
    assert labeled == [0] + [n * (1 if n == 1 else n ** (n - 2)) for n in range(1, 28)]
    values = dict(zip(LIMITS, [labeled, forests, rooted], strict=True))
    brute = [census(n) for n in range(7)]
    lines = [f"# generator: tools/oracle/gen_families_more.py version 1.0; date {args.date}",
             (f"# Python {platform.python_version()}; mpmath {version('mpmath')}; "
              f"numpy {version('numpy')}"),
             "# rule: exact equality; Python integers and fractions; no rounded values",
             "# routes: O recurrences; S EGF and Euler product; X edge-subset census n <= 6",
             "# function\tcase\tgraph\tints\terror\to\tx"]
    for index, (name, top) in enumerate(LIMITS.items()):
        for n, value in enumerate(values[name]):
            assert value <= U128
            x = str(brute[n][index]) if n <= 6 else "-"
            assert x == "-" or int(x) == value
            lines.append(f"{name}\tn{n}\t-\t{n}\t-\t{value}\t{x}")
        lines.append(f"{name}\tlimit\t-\t{top + 1}\tInvalidInput:n\t-\t-")
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/data/families_more.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
