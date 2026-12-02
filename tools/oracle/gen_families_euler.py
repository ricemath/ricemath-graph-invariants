"""Generate Euler family counts using integer recurrences, products and a census."""

import argparse
import itertools
import math
import pathlib
import platform

U128 = (1 << 128) - 1
NAMES = ["unlabeled_connected_graph_count", "unlabeled_forest_count",
         "labeled_even_graph_count", "labeled_bicoloured_graph_count"]


def partitions(n: int, top: int) -> list[list[int]]:
    """Enumerate decreasing integer partitions."""
    return [[]] if n == 0 else [[k, *p] for k in range(1, min(n, top) + 1)
                               for p in partitions(n - k, k)]


def graphs(n: int) -> int:
    """Apply Burnside to vertex cycle types using exact integer weights."""
    total = 0
    for p in partitions(n, n):
        z = math.prod(k ** p.count(k) * math.factorial(p.count(k)) for k in set(p))
        e = sum(k // 2 for k in p) + sum(math.gcd(a, b) for a, b in itertools.combinations(p, 2))
        total += math.factorial(n) // z * 2**e
    return total // math.factorial(n)


def product(counts: list[int]) -> list[int]:
    """Expand the exact Euler product without using the recurrence."""
    top = len(counts) - 1
    result = [1] + [0] * top
    for k, count in enumerate(counts[1:], 1):
        factor = [math.comb(count + j - 1, j) if count else int(j == 0)
                  for j in range(top // k + 1)]
        result = [sum(result[n - j * k] * factor[j] for j in range(n // k + 1))
                  for n in range(top + 1)]
    return result


def census(n: int) -> list[int]:
    """Census labeled graphs and canonicalize unseen orbits by all permutations."""
    edges = list(itertools.combinations(range(n), 2))
    positions = {edge: i for i, edge in enumerate(edges)}
    maps = [[positions[tuple(sorted((p[u], p[v])))] for u, v in edges]
            for p in itertools.permutations(range(n))]
    seen: set[int] = set()
    connected, forests, even, coloured = 0, 0, 0, 0
    for mask in range(1 << len(edges)):
        selected = [i for i in range(len(edges)) if mask & (1 << i)]
        adj = [set() for _ in range(n)]
        for i in selected:
            u, v = edges[i]
            adj[u].add(v)
            adj[v].add(u)
        components, colours = 0, {}
        bipartite = True
        for root in range(n):
            if root in colours:
                continue
            components += 1
            colours[root] = 0
            stack = [root]
            while stack:
                u = stack.pop()
                for v in adj[u]:
                    if v not in colours:
                        colours[v] = 1 - colours[u]
                        stack.append(v)
                    elif colours[v] == colours[u]:
                        bipartite = False
        even += int(all(len(a) % 2 == 0 for a in adj))
        coloured += 2**components if bipartite else 0
        if mask not in seen:
            orbit = {sum(1 << mapping[i] for i in selected) for mapping in maps}
            canonical = min(orbit)
            assert canonical == mask
            seen.update(orbit)
            connected += int(components == 1 or n == 0)
            forests += int(len(selected) == n - components)
    return [connected, forests, even, coloured]


def main() -> None:
    """Check routes and intermediate bounds, then emit reproducible exact rows."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    all_graphs = [graphs(n) for n in range(17)]
    connected, logarithm = [1], [0]
    for n in range(1, 17):
        a = n * all_graphs[n]
        assert a <= U128
        for k in range(1, n):
            a -= logarithm[k] * all_graphs[n - k]
            assert 0 <= a <= U128
        logarithm.append(a)
        numerator = a - sum(d * connected[d] for d in range(1, n) if n % d == 0)
        assert numerator % n == 0
        connected.append(numerator // n)
    assert product(connected) == all_graphs
    rooted = [0, 1]
    for n in range(1, 84):
        rooted.append(sum(sum(d * rooted[d] for d in range(1, k + 1) if k % d == 0)
                          * rooted[n - k + 1] for k in range(1, n + 1)) // n)
    trees = [0] + [rooted[n] - (sum(rooted[k] * rooted[n-k] for k in range(1, n))
                              - (rooted[n//2] if n % 2 == 0 else 0)) // 2 for n in range(1, 85)]
    forests, b = [1], [0]
    for n in range(1, 85):
        b.append(sum(d * trees[d] for d in range(1, n + 1) if n % d == 0))
        numerator = sum(b[k] * forests[n - k] for k in range(1, n + 1))
        if max(b[n], numerator) > U128:
            break
        assert numerator % n == 0
        forests.append(numerator // n)
    assert product(trees)[:len(forests)] == forests
    coloured = []
    for n in itertools.count():
        terms = [math.comb(n, k) * 2 ** (k * (n - k)) for k in range(n + 1)]
        if max([*terms, sum(terms)]) > U128:
            break
        coloured.append(sum(terms))
    values = [connected, forests, [1] + [2 ** ((n - 1) * (n - 2) // 2)
                                       for n in range(1, 18)], coloured]
    brute = [census(n) for n in range(7)]
    lines = [f"# generator: tools/oracle/gen_families_euler.py version 1.0; date {args.date}",
             f"# Python {platform.python_version()}; precision exact integers; tolerance equality",
             "# routes O recurrences; S exact Euler products; X census n<=6",
             "# limits: " + "; ".join(f"{name}={len(v)-1}" for name, v in
                                      zip(NAMES, values, strict=True)),
             "# function\tcase\tgraph\tints\terror\to\tx"]
    for index, (name, seq) in enumerate(zip(NAMES, values, strict=True)):
        assert all(0 <= v <= U128 for v in seq)
        for n in sorted(set(range(11)) | set(range(16, len(seq), 8)) | {len(seq) - 1}):
            x = str(brute[n][index]) if n <= 6 else "-"
            assert x == "-" or int(x) == seq[n]
            lines.append(f"{name}\tn{n}\t-\t{n}\t-\t{seq[n]}\t{x}")
        lines.append(f"{name}\tinvalid\t-\t{len(seq)}\tInvalidInput:n\t-\t-")
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/data/families_euler.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
