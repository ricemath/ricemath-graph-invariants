"""A float64 and float32 mirror (numpy scalars) of the spectrum method of the crate.

It follows `src/eigen.rs` and the matrix builders of `src/spectrum.rs` and the stub doc of
`src/laplacian.rs` operation by operation (only +, -, *, / and sqrt, which IEEE 754 rounds
correctly, so the mirror gives the bits of the Rust code). The generator uses it to set the
tolerance factor k of each spectrum row. It is not code under test.
"""

import numpy as np

MAX_SWEEPS = 64


def matrix(kind: str, g: tuple, ty: type) -> list:
    """Return the symmetric matrix of a spectrum function, built in the type ty."""
    n, edges = g
    adj = [[0] * n for _ in range(n)]
    for u, v in edges:
        adj[u][v] = adj[v][u] = 1
    deg = [sum(row) for row in adj]
    zero, one = ty(0), ty(1)
    m = [[zero] * n for _ in range(n)]
    for i in range(n):
        for j in range(n):
            if kind == "adjacency":
                m[i][j] = ty(adj[i][j])
            elif kind == "laplacian":
                m[i][j] = ty(deg[i]) if i == j else (-one if adj[i][j] else zero)
            elif kind == "signless_laplacian":
                m[i][j] = ty(deg[i]) if i == j else ty(adj[i][j])
            elif i == j:
                m[i][j] = one if deg[i] > 0 else zero
            elif adj[i][j]:
                m[i][j] = -(one / np.sqrt(ty(deg[i] * deg[j])))
    return m


def rotate(a: list, n: int, p: int, q: int, ty: type) -> None:
    """One Jacobi rotation that sets a[p][q] to zero (src/eigen.rs, `rotate`)."""
    apq = a[p][q]
    if apq == 0:
        return
    one, half = ty(1), ty(0.5)
    app, aqq = a[p][p], a[q][q]
    theta = (aqq - app) / (apq + apq)
    big = one / ty(np.finfo(ty).eps)
    if abs(theta) > big:
        t = half / theta
    else:
        sgn = one if theta >= 0 else -one
        t = sgn / (abs(theta) + np.sqrt(theta * theta + one))
    c = one / np.sqrt(t * t + one)
    s = t * c
    tap = t * apq
    a[p][p] = app - tap
    a[q][q] = aqq + tap
    a[p][q] = a[q][p] = ty(0)
    for r in range(n):
        if r in (p, q):
            continue
        arp, arq = a[r][p], a[r][q]
        x = c * arp - s * arq
        y = s * arp + c * arq
        a[r][p] = a[p][r] = x
        a[r][q] = a[q][r] = y


def eigenvalues(m: list, ty: type) -> list | None:
    """Return the cyclic Jacobi method of src/eigen.rs; None when it does not stop (NoValue)."""
    a = [list(row) for row in m]
    n = len(a)
    eps = ty(np.finfo(ty).eps)
    norm2 = ty(0)
    for i in range(n):
        for j in range(n):
            norm2 = norm2 + a[i][j] * a[i][j]
    tol = eps * eps * norm2
    for _ in range(MAX_SWEEPS):
        off = ty(0)
        for p in range(n):
            for q in range(p + 1, n):
                off = off + a[p][q] * a[p][q]
        if off <= tol:
            return sorted(float(a[i][i]) for i in range(n))
        for p in range(n):
            for q in range(p + 1, n):
                rotate(a, n, p, q, ty)
    return None


def spectrum(kind: str, g: tuple, ty: type) -> list | None:
    """Return the mirror value of a spectrum function in the type ty."""
    with np.errstate(over="ignore", under="ignore", invalid="raise", divide="raise"):
        return eigenvalues(matrix(kind, g, ty), ty)
