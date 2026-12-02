"""Generate independent Seidel polynomial and exact walk reference rows."""
import argparse
import importlib.metadata
import importlib.util
import pathlib
import platform

import numpy as np


def load(name):
    """Load a local oracle by path, including under isolated Python."""
    spec = importlib.util.spec_from_file_location(name, pathlib.Path(__file__).with_name(name + ".py"))
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = load("formulas")
M = load("gen_charpoly_more")


def walks(a, k, closed):
    """Route O: integer vector iteration, tracking each u128 intermediate and total."""
    n, total, fits = len(a), 0, True
    for source in range(n) if closed else [None]:
        v = [int(source is None or source == i) for i in range(n)]
        for _ in range(k):
            v = [sum(a[i][j] * v[j] for j in range(n)) for i in range(n)]
            fits &= all(x < 1 << 128 for x in v)
        total += v[source] if closed else sum(v)
        fits &= total < 1 << 128
    return total, fits


def main():
    """Write only after exact O/S and O/X checks agree."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    versions = "; ".join(f"{p} {importlib.metadata.version(p)}"
                         for p in ("mpmath", "numpy", "scipy", "sympy"))
    lines = ["# gen_charpoly_seidel.py version 1; exact equality; integer/Fraction precision",
             f"# date {args.date}; Python {platform.python_version()}; {versions}",
             "# O: i128-checked LeVerrier; u128-checked vectors; S: Fraction determinant interpolation",
             "# X: rounded numpy.poly(eigvalsh) n <= 12; object-integer matrix_power for walks",
             "# function\tcase\tgraph\tints\terror\to\tx"]
    def row(fn, name, n, edges, k, value, fits, external):
        graph = f"{n}:" + ",".join(f"{u}-{v}" for u, v in edges)
        error = "InvalidInput:k" if k != "-" and k > 128 else "-" if fits else "NoValue"
        lines.append("\t".join(map(str, (fn, name, graph, k, error,
                                      value if error == "-" else "-",
                                      external if error == "-" else "-"))))
    for index, (name, n, edges) in enumerate(M.cases()):
        adjacency = F.adjacency((n, edges))
        a = [[0 if i == j else 1 - 2 * adjacency[i][j] for j in range(n)] for i in range(n)]
        oracle, fits = M.leverrier(a)
        samples = [(x, F.det_fraction([[(x if i == j else 0) - a[i][j]
                    for j in range(n)] for i in range(n)])) for x in range(n + 1)]
        assert oracle == F.interpolate(samples), f"O/S mismatch: {name}"
        external = "-"
        if fits and n <= 12:
            eigen = np.linalg.eigvalsh(np.array(a, dtype=float).reshape(n, n))
            values = [round(v) for v in np.atleast_1d(np.poly(eigen))[::-1]]
            assert oracle == values, f"O/X mismatch: {name}"
            external = ",".join(map(str, values))
        row("seidel_characteristic_polynomial", name, n, edges, "-",
            ",".join(map(str, oracle)), fits, external)
        lengths = [0, 1, 2, 3, 7] if index < 8 else []
        if name in ("null", "K2", "K32"):
            lengths += [25, 26, 27, 128, 129]
        for k in lengths:
            power = np.linalg.matrix_power(np.array(adjacency, dtype=object).reshape(n, n), k)
            for closed in (False, True):
                value, fits = walks(adjacency, k, closed)
                external = int(np.trace(power) if closed else np.sum(power))
                assert value == external, f"walk O/X mismatch: {name} {k}"
                row("closed_walk_count" if closed else "walk_count", name, n, edges,
                    k, value, fits, external)
    target = pathlib.Path(__file__).resolve().parents[2] / "tests/data/charpoly_seidel.tsv"
    target.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
