"""Generate exact family counts with independent formal-series and census checks."""

import argparse
import importlib.util
import itertools
import math
import pathlib
import platform
from fractions import Fraction

LIMITS = {"labeled_rooted_tree_count": 27, "labeled_forest_count": 28,
          "unlabeled_rooted_tree_count": 84}
U128 = (1 << 128) - 1


def encoding(adj: list[set[int]], root: int, parent: int) -> str:
    """Return the balanced-parenthesis canonical form of a rooted tree."""
    return "(" + "".join(sorted(encoding(adj, v, root)
                               for v in adj[root] if v != parent)) + ")"


def main() -> None:
    """Validate routes and limits, then write the generated TSV."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    spec = importlib.util.spec_from_file_location(
        "formulas", pathlib.Path(__file__).with_name("formulas.py"))
    assert spec is not None
    assert spec.loader is not None
    oracle = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(oracle)

    rooted = oracle.rooted_trees(84)
    assert rooted == oracle.rooted_trees_euler(84)
    assert all((n - 1) * value <= U128 for n, value in enumerate(rooted))
    assert all(sum(sum(d * rooted[d] for d in range(1, k + 1) if k % d == 0)
                   * rooted[n - k + 1] for k in range(1, n + 1)) == n * rooted[n + 1]
               for n in range(1, 84))

    # Compare the component recurrence with exp(T(x)) in exact rational series.
    top = LIMITS["labeled_forest_count"]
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
    assert all(v * math.factorial(n) == forests[n] for n, v in enumerate(series))
    labeled = [0] + [n ** (n - 1) for n in range(1, 28)]
    assert labeled == [0] + [n * trees[n] for n in range(1, 28)]
    values = dict(zip(LIMITS, [labeled, forests, rooted], strict=True))

    # Census every edge subset; a forest has n minus its component count edges.
    brute = []
    for n in range(7):
        edges = list(itertools.combinations(range(n), 2))
        forest_total, rooted_total = 0, 0
        shapes: set[str] = set()
        for mask in range(oracle.labeled_graphs(n)):
            selected = [edge for i, edge in enumerate(edges) if mask & (1 << i)]
            graph = (n, selected)
            if len(selected) != n - len(oracle.components(graph)):
                continue
            forest_total += 1
            if n and len(selected) == n - 1:
                rooted_total += n
                adj = oracle.adjacency(graph)
                shapes.update(encoding(adj, root, -1) for root in range(n))
        brute.append((rooted_total, forest_total, len(shapes)))

    lines = [f"# generator: tools/oracle/gen_families_more.py version 1.0; date {args.date}",
             (f"# Python {platform.python_version()}; mpmath {oracle.mp.__version__}; "
              f"numpy {oracle.np.__version__}"),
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
