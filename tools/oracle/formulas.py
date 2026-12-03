"""The oracle of ricemath-graph-invariants: routes O, S and X of every function.

Route O: the definition or a standard exact method, in Python integers and fractions (the
spectra: mpmath eigsy at 60 digits). Route S: a second calculation that shares no code with
route O (brute force over subsets, colourings or permutations, other recurrences, mpmath eig).
Route X: an independent library where one has the function (sympy charpoly and det, numpy
eigvalsh, scipy.sparse.csgraph); None elsewhere. No route calls the Rust code under test.

A graph is (n, edges): n vertices 0..n-1 and a sorted list of pairs (u, v) with u < v.
"""

import itertools
import math
from fractions import Fraction

import mpmath as mp
import numpy as np
import sympy
from scipy.sparse import csgraph

mp.mp.dps = 60

# The domain limits of the enumeration functions (the stub doc of src/families.rs states them).
LIMITS = {
    "labeled_graph_count": 16,
    "connected_labeled_graph_count": 16,
    "labeled_tree_count": 28,
    "unlabeled_graph_count": 16,
    "unlabeled_tree_count": 84,
}
MAX_TUTTE_EDGES = 24
# The largest magnitude of an intermediate value of the last charpoly_fl call.
PEAK = [0]


def adjacency(g: tuple) -> list:
    """Return the neighbour sets of g."""
    n, edges = g
    adj = [set() for _ in range(n)]
    for u, v in edges:
        adj[u].add(v)
        adj[v].add(u)
    return adj


def adj_matrix(g: tuple) -> list:
    """Return the adjacency matrix of g as integer rows."""
    n, edges = g
    a = [[0] * n for _ in range(n)]
    for u, v in edges:
        a[u][v] = a[v][u] = 1
    return a


def lap_matrix(g: tuple, sign: int = -1) -> list:
    """Return D + sign A (the Laplacian for sign -1, the signless Laplacian for +1)."""
    a = adj_matrix(g)
    n = g[0]
    return [[(sum(a[i]) if i == j else sign * a[i][j]) for j in range(n)] for i in range(n)]


def components(g: tuple) -> list:
    """Return the vertex sets of the connected components (route O: depth-first search)."""
    adj = adjacency(g)
    seen: set = set()
    out = []
    for s in range(g[0]):
        if s in seen:
            continue
        stack, comp = [s], set()
        while stack:
            v = stack.pop()
            if v in comp:
                continue
            comp.add(v)
            stack.extend(adj[v] - comp)
        seen |= comp
        out.append(comp)
    return out


# ---------------------------------------------------------------- determinants, polynomials


def det_fraction(m: list) -> int:
    """Return the determinant of an integer matrix by Gaussian elimination in fractions."""
    a = [[Fraction(x) for x in row] for row in m]
    n = len(a)
    d = Fraction(1)
    for k in range(n):
        p = next((i for i in range(k, n) if a[i][k] != 0), None)
        if p is None:
            return 0
        if p != k:
            a[k], a[p] = a[p], a[k]
            d = -d
        d *= a[k][k]
        for i in range(k + 1, n):
            f = a[i][k] / a[k][k]
            for j in range(k, n):
                a[i][j] -= f * a[k][j]
    return int(d)


def charpoly_fl(m: list) -> list:
    """Return det(x I - m), ascending coefficients, by Faddeev-LeVerrier in integers."""
    n = len(m)
    PEAK[0] = 0
    c = [0] * (n + 1)
    c[n] = 1
    mk = [[0] * n for _ in range(n)]
    for k in range(1, n + 1):
        # M_k = A M_{k-1} + c_{n-k+1} I ; c_{n-k} = -tr(A M_k) / k (an exact division)
        prod = [[sum(m[i][t] * mk[t][j] for t in range(n)) for j in range(n)] for i in range(n)]
        mk = [[prod[i][j] + (c[n - k + 1] if i == j else 0) for j in range(n)]
              for i in range(n)]
        tr = sum(sum(m[i][t] * mk[t][i] for t in range(n)) for i in range(n))
        PEAK[0] = max([PEAK[0], abs(tr)] + [abs(v) for row in prod for v in row])
        if tr % k:
            msg = "Faddeev-LeVerrier: inexact division"
            raise SystemExit(msg)
        c[n - k] = -tr // k
    return c


def poly_from_roots(roots: list) -> list:
    """Return the ascending coefficients of prod (x - r), rounded to integers (route S)."""
    p = [mp.mpf(1)]
    for r in roots:
        q = [mp.mpf(0)] * (len(p) + 1)
        for i, v in enumerate(p):
            q[i + 1] += v
            q[i] -= r * v
        p = q
    out = []
    for v in p:
        k = int(mp.nint(v))
        if abs(v - k) > mp.mpf(10) ** -20:
            msg = f"route S: coefficient {v} is not near an integer"
            raise SystemExit(msg)
        out.append(k)
    return out


def eig_sym(m: list) -> list:
    """Return the eigenvalues of a symmetric matrix, ascending (route O: mpmath eigsy)."""
    if not m:
        return []
    e = mp.eigsy(mp.matrix(m), eigvals_only=True)
    return sorted(e[i] for i in range(len(m)))


def eig_gen(m: list) -> list:
    """Return the eigenvalues ascending by mpmath eighe (complex Householder; route S)."""
    if not m:
        return []
    e = mp.eighe(mp.matrix(m), eigvals_only=True)
    return sorted(mp.re(e[i]) for i in range(len(m)))


# ---------------------------------------------------------------- spanning trees


def tree_count_o(g: tuple) -> int:
    """Kirchhoff: a cofactor of the Laplacian (0 for n = 0)."""
    n = g[0]
    if n == 0:
        return 0
    lap = lap_matrix(g)
    return det_fraction([row[1:] for row in lap[1:]])


def tree_count_s(g: tuple) -> int:
    """Product of the nonzero Laplacian eigenvalues / n (connected), or brute force."""
    n, edges = g
    if n == 0:
        return 0
    if len(components(g)) > 1:
        return 0
    if len(edges) <= 18:  # brute force: the (n-1)-subsets that connect every vertex
        count = 0
        for sub in itertools.combinations(edges, n - 1):
            if len(components((n, list(sub)))) == 1:
                count += 1
        return count
    mp.mp.dps = 90
    ev = eig_sym([[mp.mpf(x) for x in row] for row in lap_matrix(g)])
    v = mp.fprod(ev[1:]) / n
    mp.mp.dps = 60
    k = int(mp.nint(v))
    if abs(v - k) > mp.mpf(10) ** -20 * max(1, abs(v)):
        msg = "route S: tree count not near an integer"
        raise SystemExit(msg)
    return k


def tree_count_x(g: tuple) -> int:
    """Route X: sympy det of the reduced Laplacian."""
    n = g[0]
    if n == 0:
        return 0
    if n == 1:
        return 1
    lap = sympy.Matrix(lap_matrix(g))
    return int(lap[1:, 1:].det(method="bareiss"))


# ---------------------------------------------------------------- chromatic polynomial


def poly_add(a: list, b: list, sign: int = 1) -> list:
    """Return a + sign b (ascending coefficients)."""
    n = max(len(a), len(b))
    a = a + [0] * (n - len(a))
    b = b + [0] * (n - len(b))
    out = [x + sign * y for x, y in zip(a, b, strict=True)]
    while len(out) > 1 and out[-1] == 0:
        out.pop()
    return out


def poly_value(p: list, x: int) -> int:
    """Return the value of an integer polynomial (ascending coefficients) at x."""
    v = 0
    for c in reversed(p):
        v = v * x + c
    return v


def chromatic_o(n: int, edges: frozenset) -> list:
    """Deletion-contraction: P(G) = P(G - e) - P(G / e)."""
    if not edges:
        return [0] * n + [1]
    e = min(edges)
    u, v = e
    rest = edges - {e}
    merged = set()
    for a, b in rest:
        a2 = u if a == v else a
        b2 = u if b == v else b
        a2, b2 = (a2 - (a2 > v), b2 - (b2 > v))
        if a2 != b2:
            merged.add((min(a2, b2), max(a2, b2)))
    return poly_add(chromatic_o(n, rest), chromatic_o(n - 1, frozenset(merged)), -1)


def colourings(g: tuple, k: int) -> int:
    """Count the proper colourings with k colours by backtracking (route S)."""
    n = g[0]
    adj = adjacency(g)
    col = [-1] * n

    def go(v: int) -> int:
        if v == n:
            return 1
        total = 0
        for c in range(k):
            if all(col[u] != c for u in adj[v] if u < v):
                col[v] = c
                total += go(v + 1)
        col[v] = -1
        return total

    return go(0)


def interpolate(points: list) -> list:
    """Return the ascending integer coefficients of the polynomial through the points."""
    n = len(points)
    coeffs = [Fraction(0)] * n
    for i, (xi, yi) in enumerate(points):
        basis = [Fraction(1)]
        denom = Fraction(1)
        for j, (xj, _) in enumerate(points):
            if j == i:
                continue
            basis = [Fraction(0), *basis]
            for t in range(len(basis) - 1):
                basis[t] -= xj * basis[t + 1]
            denom *= xi - xj
        for t in range(n):
            coeffs[t] += yi * basis[t] / denom
    out = [int(c) for c in coeffs]
    if any(Fraction(o) != c for o, c in zip(out, coeffs, strict=True)):
        msg = "route S: interpolation is not integral"
        raise SystemExit(msg)
    while len(out) > 1 and out[-1] == 0:
        out.pop()
    return out


def independent_partitions(g: tuple) -> list:
    """a_j: the partitions of the vertex set into j independent blocks (subset recursion)."""
    n = g[0]
    adj = adjacency(g)
    amask = [sum(1 << u for u in adj[v]) for v in range(n)]
    memo: dict = {}

    def parts(s: int) -> dict:
        if s == 0:
            return {0: 1}
        if s in memo:
            return memo[s]
        v = (s & -s).bit_length() - 1
        rest = s & ~(1 << v)
        out: dict = {}
        sub = rest
        while True:
            block = sub | (1 << v)
            if all(not (amask[u] & block) for u in range(n) if block >> u & 1):
                for j, c in parts(s & ~block).items():
                    out[j + 1] = out.get(j + 1, 0) + c
            if sub == 0:
                break
            sub = (sub - 1) & rest
        memo[s] = out
        return out

    full = parts((1 << n) - 1)
    return [full.get(j, 0) for j in range(n + 1)]


def chromatic_s(g: tuple) -> list:
    """Route S: sum_j a_j k (k - 1) ... (k - j + 1), a_j by independent_partitions."""
    out = [0]
    for j, a in enumerate(independent_partitions(g)):
        falling = [1]
        for i in range(j):
            falling = poly_add([0, *falling], [-i * c for c in falling])
        out = poly_add(out, [a * c for c in falling])
    return out


def chromatic_number_s(g: tuple) -> int:
    """Return the smallest k with a proper colouring (backtracking)."""
    k = 0
    while colourings(g, k) == 0:
        k += 1
    return k


# ---------------------------------------------------------------- Tutte polynomial


def tutte_o(n: int, edges: tuple) -> dict:
    """Deletion-contraction on a multigraph (edges may repeat; loops are (v, v))."""
    if not edges:
        return {(0, 0): 1}
    e = edges[0]
    rest = edges[1:]
    u, v = e
    if u == v:
        return {(i, j + 1): c for (i, j), c in tutte_o(n, rest).items()}
    con = tuple((u if a == v else a, u if b == v else b) for a, b in rest)
    if is_bridge(n, edges, e):
        return {(i + 1, j): c for (i, j), c in tutte_o(n, con).items()}
    out = dict(tutte_o(n, rest))
    for key, c in tutte_o(n, con).items():
        out[key] = out.get(key, 0) + c
    return out


def is_bridge(n: int, edges: tuple, e: tuple) -> bool:
    """Return True when removing one copy of e separates its ends."""
    rest = list(edges)
    rest.remove(e)
    adj: dict = {i: set() for i in range(n)}
    for a, b in rest:
        adj[a].add(b)
        adj[b].add(a)
    seen, stack = {e[0]}, [e[0]]
    while stack:
        x = stack.pop()
        for y in adj[x]:
            if y not in seen:
                seen.add(y)
                stack.append(y)
    return e[1] not in seen


def rank(n: int, edges: list) -> int:
    """Return the rank n - c of an edge set (union-find)."""
    parent = list(range(n))

    def find(x: int) -> int:
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    r = 0
    for a, b in edges:
        ra, rb = find(a), find(b)
        if ra != rb:
            parent[ra] = rb
            r += 1
    return r


def tutte_s(g: tuple) -> dict:
    """Subset expansion: sum over A of (x-1)^(r(E)-r(A)) (y-1)^(|A|-r(A)), expanded."""
    n, edges = g
    re_ = rank(n, edges)
    acc: dict = {}
    for mask in range(1 << len(edges)):
        sub = [e for i, e in enumerate(edges) if mask >> i & 1]
        ra = rank(n, sub)
        key = (re_ - ra, len(sub) - ra)
        acc[key] = acc.get(key, 0) + 1
    out: dict = {}
    for (p, q), cnt in acc.items():
        for i in range(p + 1):
            for j in range(q + 1):
                c = cnt * math.comb(p, i) * (-1) ** (p - i) * math.comb(q, j) * (-1) ** (q - j)
                out[(i, j)] = out.get((i, j), 0) + c
    return {k: v for k, v in out.items() if v != 0}


def tutte_flat(t: dict) -> list:
    """dx; dy; the coefficients row-major (x power i outer, y power j inner)."""
    dx = max(i for i, _ in t)
    dy = max(j for _, j in t)
    return [dx, dy] + [t.get((i, j), 0) for i in range(dx + 1) for j in range(dy + 1)]


# ---------------------------------------------------------------- matchings, independent sets


def matching_o(adj: list, verts: frozenset) -> list:
    """m(G) = m(G - v) - sum over u ~ v of m(G - u - v); ascending in x, degree |verts|."""
    if not verts:
        return [1]
    v = min(verts)
    rest = verts - {v}
    a = [0, *matching_o(adj, rest)]  # x * m(G - v)
    for u in adj[v] & rest:
        b = matching_o(adj, rest - {u})
        a = poly_add(a, b, -1)
    return a


def matching_s(g: tuple) -> list:
    """Count k-matchings by brute force over edge subsets; sum (-1)^k m_k x^(n - 2k)."""
    n, edges = g
    out = [0] * (n + 1)
    for k in range(n // 2 + 1):
        cnt = 0
        for sub in itertools.combinations(edges, k):
            ends = [x for e in sub for x in e]
            if len(set(ends)) == 2 * k:
                cnt += 1
        out[n - 2 * k] += (-1) ** k * cnt
    while len(out) > 1 and out[-1] == 0:
        out.pop()
    return out


def independence_o(adj: list, verts: frozenset) -> list:
    """I(G) = I(G - v) + x I(G - N[v])."""
    if not verts:
        return [1]
    v = min(verts)
    a = independence_o(adj, verts - {v})
    b = [0, *independence_o(adj, verts - {v} - adj[v])]
    return poly_add(a, b)


def independence_s(g: tuple) -> list:
    """Count independent sets of each size by brute force over vertex subsets."""
    n, edges = g
    out = [0] * (n + 1)
    emask = [(1 << u) | (1 << v) for u, v in edges]
    for s in range(1 << n):
        if all((s & m) != m for m in emask):
            out[s.bit_count()] += 1
    while len(out) > 1 and out[-1] == 0:
        out.pop()
    return out


def complement(g: tuple) -> tuple:
    """Return the complement graph."""
    n, edges = g
    es = set(edges)
    return (n, [(u, v) for u in range(n) for v in range(u + 1, n) if (u, v) not in es])


# ---------------------------------------------------------------- distances


def bfs(adj: list, s: int) -> list:
    """Distances from s (-1: unreachable)."""
    d = [-1] * len(adj)
    d[s] = 0
    q = [s]
    for v in q:
        for u in sorted(adj[v]):
            if d[u] < 0:
                d[u] = d[v] + 1
                q.append(u)
    return d


def distances_o(g: tuple) -> list:
    """All distances by breadth-first search."""
    adj = adjacency(g)
    return [bfs(adj, s) for s in range(g[0])]


def distances_s(g: tuple) -> list:
    """All distances by Floyd-Warshall (route S); -1 unreachable."""
    n = g[0]
    inf = n + 1
    d = [[0 if i == j else inf for j in range(n)] for i in range(n)]
    for u, v in g[1]:
        d[u][v] = d[v][u] = 1
    for k in range(n):
        for i in range(n):
            for j in range(n):
                d[i][j] = min(d[i][j], d[i][k] + d[k][j])
    return [[-1 if x >= inf else x for x in row] for row in d]


def metric_value(fn: str, d: list, g: tuple) -> object:
    """component_count, diameter, radius, wiener_index from a distance matrix (None: NoValue)."""
    n = g[0]
    if fn == "component_count":
        return len({frozenset(j for j in range(n) if d[i][j] >= 0) for i in range(n)})
    if n == 0 or any(x < 0 for row in d for x in row):
        return None
    ecc = [max(row) for row in d]
    if fn == "diameter":
        return max(ecc)
    if fn == "radius":
        return min(ecc)
    return sum(sum(row) for row in d) // 2


def girth_o(g: tuple) -> int | None:
    """Shortest cycle: for each edge (u, v), 1 + the distance from u to v without the edge."""
    n, edges = g
    best = None
    for e in edges:
        rest = (n, [f for f in edges if f != e])
        d = bfs(adjacency(rest), e[0])[e[1]]
        if d >= 0 and (best is None or d + 1 < best):
            best = d + 1
    return best


def girth_s(g: tuple) -> int | None:
    """Shortest cycle by brute force: the smallest k with a k-cycle among vertex tuples."""
    n = g[0]
    adj = adjacency(g)
    for k in range(3, n + 1):
        for start in range(n):
            # paths start -> ... of k vertices, all > start, closing back to start
            stack = [(start, (start,))]
            while stack:
                v, path = stack.pop()
                if len(path) == k:
                    if start in adj[v]:
                        return k
                    continue
                stack.extend((u, (*path, u)) for u in adj[v] if u > start and u not in path)
    return None


def triangles_o(g: tuple) -> int:
    """Count triangles over vertex triples."""
    adj = adjacency(g)
    return sum(1 for a, b, c in itertools.combinations(range(g[0]), 3)
               if b in adj[a] and c in adj[a] and c in adj[b])


def triangles_s(g: tuple) -> int:
    """trace(A^3) / 6 in integers (route S)."""
    a = adj_matrix(g)
    n = g[0]
    a2 = [[sum(a[i][k] * a[k][j] for k in range(n)) for j in range(n)] for i in range(n)]
    return sum(sum(a2[i][k] * a[k][i] for k in range(n)) for i in range(n)) // 6


def metric_x(fn: str, g: tuple) -> object:
    """Route X: scipy.sparse.csgraph (components, shortest paths), numpy (triangles)."""
    n = g[0]
    if n == 0:
        return 0 if fn in {"component_count"} else None
    a = np.array(adj_matrix(g), dtype=float)
    if fn == "component_count":
        return int(csgraph.connected_components(a, directed=False)[0])
    if fn == "triangle_count":
        return int(round(np.trace(a @ a @ a) / 6))
    if fn == "girth":
        return None
    d = csgraph.shortest_path(a, unweighted=True, directed=False)
    if not np.isfinite(d).all():
        return None
    ecc = d.max(axis=1)
    if fn == "diameter":
        return int(ecc.max())
    if fn == "radius":
        return int(ecc.min())
    return int(d.sum() // 2)


# ---------------------------------------------------------------- enumerations


def labeled_graphs(n: int) -> int:
    """2^(n (n - 1) / 2)."""
    return 2 ** (n * (n - 1) // 2)


def connected_o(n: int) -> int:
    """c_n = g_n - sum_{k=1}^{n-1} C(n-1, k-1) c_k g_{n-k} (the component of vertex 1)."""
    c = [0] * (n + 1)
    for m in range(1, n + 1):
        c[m] = labeled_graphs(m) - sum(math.comb(m - 1, k - 1) * c[k] * labeled_graphs(m - k)
                                       for k in range(1, m))
    return c[n] if n >= 1 else 1


def connected_s(n: int) -> int:
    """Return the logarithm of the exponential generating function, in fractions (route S)."""
    if n == 0:
        return 1
    g = [Fraction(labeled_graphs(m), math.factorial(m)) for m in range(n + 1)]
    # log(G) = C: C_m = G_m - (1/m) sum_{k=1}^{m-1} k C_k G_{m-k}
    c = [Fraction(0)] * (n + 1)
    for m in range(1, n + 1):
        c[m] = g[m] - sum((k * c[k] * g[m - k] for k in range(1, m)), Fraction(0)) / m
    return int(c[n] * math.factorial(n))


def brute_graphs(n: int) -> tuple:
    """Return (connected labeled, unlabeled, unlabeled trees) by brute force for small n."""
    pairs = list(itertools.combinations(range(n), 2))
    conn = 0
    canon: set = set()
    trees: set = set()
    perms = list(itertools.permutations(range(n)))
    for mask in range(1 << len(pairs)):
        edges = [p for i, p in enumerate(pairs) if mask >> i & 1]
        connected = len(components((n, edges))) == 1
        conn += connected
        forms = []
        for p in perms:
            forms.append(tuple(sorted(tuple(sorted((p[u], p[v]))) for u, v in edges)))
        form = min(forms)
        canon.add(form)
        if connected and len(edges) == n - 1:
            trees.add(form)
    return conn, len(canon), len(trees)


def partitions(n: int, most: int | None = None) -> list:
    """All partitions of n as lists of parts, non-increasing."""
    if n == 0:
        return [[]]
    most = n if most is None else most
    out = []
    for p in range(min(n, most), 0, -1):
        out.extend([p, *rest] for rest in partitions(n - p, p))
    return out


def unlabeled_o(n: int) -> int:
    """Polya: sum over cycle types of count(type) 2^(edge orbits), divided by n!."""
    total = 0
    for lam in partitions(n):
        orbits = sum(c // 2 for c in lam)
        orbits += sum(math.gcd(a, b) for a, b in itertools.combinations(lam, 2))
        z = 1
        for k in set(lam):
            m = lam.count(k)
            z *= k ** m * math.factorial(m)
        total += (math.factorial(n) // z) * 2 ** orbits
    return total // math.factorial(n)


def unlabeled_numerator_max(n: int) -> int:
    """Return the largest partial sum of the stated method of src/families.rs (for the limit)."""
    total = 0
    top = 0
    for lam in partitions(n):
        orbits = sum(c // 2 for c in lam)
        orbits += sum(math.gcd(a, b) for a, b in itertools.combinations(lam, 2))
        z = 1
        for k in set(lam):
            m = lam.count(k)
            z *= k ** m * math.factorial(m)
        total += (math.factorial(n) // z) * 2 ** orbits
        top = max(top, total)
    return top


def unlabeled_s(n: int) -> int:
    """Burnside over every permutation: the mean number of fixed graphs (route S, n <= 8)."""
    total = 0
    pairs = list(itertools.combinations(range(n), 2))
    for p in itertools.permutations(range(n)):
        seen: set = set()
        orbits = 0
        for e in pairs:
            if e in seen:
                continue
            orbits += 1
            x = e
            while x not in seen:
                seen.add(x)
                x = tuple(sorted((p[x[0]], p[x[1]])))
        total += 2 ** orbits
    return total // math.factorial(n)


def rooted_trees(n: int) -> list:
    """r_1..r_n of rooted unlabeled trees: r_{m+1} = (1/m) sum_k (sum_{d|k} d r_d) r_{m-k+1}."""
    r = [0, 1]
    for m in range(1, n):
        s = 0
        for k in range(1, m + 1):
            sd = sum(d * r[d] for d in range(1, k + 1) if k % d == 0)
            s += sd * r[m - k + 1]
        r.append(s // m)
    return r


def unlabeled_trees_o(n: int) -> int:
    """Otter: t_n = r_n - (sum_{i+j=n} r_i r_j - [n even] r_{n/2}) / 2."""
    if n == 0:
        return 1
    r = rooted_trees(n)
    s = sum(r[i] * r[n - i] for i in range(1, n))
    if n % 2 == 0:
        s -= r[n // 2]
    return r[n] - s // 2


def rooted_trees_euler(n: int) -> list:
    """Route S: r = x * EulerTransform(r), by the product prod (1 - x^k)^(-r_k) in series."""
    r = [0] * (n + 1)
    if n >= 1:
        r[1] = 1
    for m in range(2, n + 1):
        # coefficient of x^(m-1) in prod_{k<m} (1 - x^k)^(-r_k)
        series = [0] * m
        series[0] = 1
        for k in range(1, m):
            for _ in range(r[k]) if r[k] < 64 else []:
                for t in range(k, m):
                    series[t] += series[t - k]
            if r[k] >= 64:
                # (1 - x^k)^(-r) = sum_j C(r + j - 1, j) x^(k j)
                new = [0] * m
                for t in range(m):
                    if series[t] == 0:
                        continue
                    j = 0
                    while t + k * j < m:
                        new[t + k * j] += series[t] * math.comb(r[k] + j - 1, j)
                        j += 1
                series = new
        r[m] = series[m - 1]
    return r


def unlabeled_trees_s(n: int) -> int:
    """Route S: free trees from the rooted trees of the Euler transform (dissimilarity)."""
    if n == 0:
        return 1
    r = rooted_trees_euler(n)
    s = sum(r[i] * r[n - i] for i in range(1, n))
    if n % 2 == 0:
        s -= r[n // 2]
    return r[n] - s // 2


def labeled_trees_s(n: int) -> int:
    """Route S: Kirchhoff on K_n in fractions."""
    if n == 1:
        return 1
    return tree_count_o((n, list(itertools.combinations(range(n), 2))))
