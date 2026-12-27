# Methods of the module charpoly

Each section says what the code does. See docs/bibliography/README.md.

## characteristic_polynomial

What it calculates: the characteristic polynomial of the adjacency matrix.

Equation: `p(x) = det(x I - M)`, where `M` is the adjacency matrix (entry 1 when the vertices are joined, else 0, diagonal 0). The entries and `x` are plain numbers without units; the coefficients are integers.

Steps the code does (the Leverrier recursion, `leverrier` in `src/charpoly.rs`), for a matrix `M` of order `n`:

1. Set `c[n] = 1`, `c[k] = 0` for `k < n`, and `N = 0` (the zero matrix).
2. For `k = 1` to `n`: set `N = M*N + c[n-k+1]*I`; then set `c[n-k] = -trace(M*N) / k`.
3. The division by `k` must be exact. If it is not, or if any `i128` product or sum overflows (checked arithmetic), the function returns `Error::NoValue` (an overflow). It never returns a wrong value.
4. The result is the polynomial `c[n] x^n + ... + c[0]`, monic, with `i128` coefficients.

Range and errors: the order `n` is at most 32 (`MAX_VERTICES`). The empty graph (`n = 0`) gives the polynomial 1.

Derivation: let `M` be the matrix and `p(x) = det(x I - M) = sum over j of c_j x^(n-j)` with `c_0 = 1`. The adjugate `B(x) = adj(x I - M)` is a matrix polynomial `B(x) = sum over k = 0..n-1 of B_k x^(n-1-k)` with `(x I - M) B(x) = p(x) I`. Compare the coefficients of `x^(n-k)`: `B_k - M B_(k-1) = c_k I` for `k >= 1` and `B_0 = I`, so `B_k = M B_(k-1) + c_k I`. Jacobi's formula gives `p'(x) = tr adj(x I - M) = tr B(x)`. The coefficient of `x^(n-1-k)` is `(n-k) c_k` in `p'(x)` and `tr B_k` in `tr B(x)`, so `tr B_k = (n-k) c_k`. Take the trace of the recursion: `(n-k) c_k = tr(M B_(k-1)) + n c_k`, so `c_k = -tr(M B_(k-1)) / k`. This is the code: `N` after the update of step `k` is `B_(k-1)` (`B_0 = I` from `N = 0` and `c[n] = 1`), and `c[n-k] = c_k = -trace(M N) / k`. For a whole matrix `M` each `B_k` is whole and `p` has whole coefficients, so `k` divides `tr(M B_(k-1))` exactly; the code returns `Error::NoValue` if it does not (and on overflow). Here `M = A`, the adjacency matrix (entries 0 or 1, zero diagonal).

## laplacian_characteristic_polynomial

What it calculates: the characteristic polynomial of the Laplacian matrix.

Equation: `p(x) = det(x I - M)`, where `M` is the Laplacian matrix `D - A` (diagonal: the degree; off the diagonal: -1 when joined, else 0). The entries and `x` are plain numbers without units; the coefficients are integers.

Steps the code does (the Leverrier recursion, `leverrier` in `src/charpoly.rs`), for a matrix `M` of order `n`:

1. Set `c[n] = 1`, `c[k] = 0` for `k < n`, and `N = 0` (the zero matrix).
2. For `k = 1` to `n`: set `N = M*N + c[n-k+1]*I`; then set `c[n-k] = -trace(M*N) / k`.
3. The division by `k` must be exact. If it is not, or if any `i128` product or sum overflows (checked arithmetic), the function returns `Error::NoValue` (an overflow). It never returns a wrong value.
4. The result is the polynomial `c[n] x^n + ... + c[0]`, monic, with `i128` coefficients.

Range and errors: the order `n` is at most 32 (`MAX_VERTICES`). The empty graph (`n = 0`) gives the polynomial 1.

Derivation: let `M` be the matrix and `p(x) = det(x I - M) = sum over j of c_j x^(n-j)` with `c_0 = 1`. The adjugate `B(x) = adj(x I - M)` is a matrix polynomial `B(x) = sum over k = 0..n-1 of B_k x^(n-1-k)` with `(x I - M) B(x) = p(x) I`. Compare the coefficients of `x^(n-k)`: `B_k - M B_(k-1) = c_k I` for `k >= 1` and `B_0 = I`, so `B_k = M B_(k-1) + c_k I`. Jacobi's formula gives `p'(x) = tr adj(x I - M) = tr B(x)`. The coefficient of `x^(n-1-k)` is `(n-k) c_k` in `p'(x)` and `tr B_k` in `tr B(x)`, so `tr B_k = (n-k) c_k`. Take the trace of the recursion: `(n-k) c_k = tr(M B_(k-1)) + n c_k`, so `c_k = -tr(M B_(k-1)) / k`. This is the code: `N` after the update of step `k` is `B_(k-1)` (`B_0 = I` from `N = 0` and `c[n] = 1`), and `c[n-k] = c_k = -trace(M N) / k`. For a whole matrix `M` each `B_k` is whole and `p` has whole coefficients, so `k` divides `tr(M B_(k-1))` exactly; the code returns `Error::NoValue` if it does not (and on overflow). Here `M = L = D - A`, with whole entries.

## signless_laplacian_characteristic_polynomial

What it calculates: the characteristic polynomial of the signless Laplacian matrix.

Equation: `p(x) = det(x I - M)`, where `M` is the signless Laplacian `D + A` (diagonal: the degree; off the diagonal: 1 when joined, else 0). The entries and `x` are plain numbers without units; the coefficients are integers.

Steps the code does (the Leverrier recursion, `leverrier` in `src/charpoly.rs`), for a matrix `M` of order `n`:

1. Set `c[n] = 1`, `c[k] = 0` for `k < n`, and `N = 0` (the zero matrix).
2. For `k = 1` to `n`: set `N = M*N + c[n-k+1]*I`; then set `c[n-k] = -trace(M*N) / k`.
3. The division by `k` must be exact. If it is not, or if any `i128` product or sum overflows (checked arithmetic), the function returns `Error::NoValue` (an overflow). It never returns a wrong value.
4. The result is the polynomial `c[n] x^n + ... + c[0]`, monic, with `i128` coefficients.

Range and errors: the order `n` is at most 32 (`MAX_VERTICES`). The empty graph (`n = 0`) gives the polynomial 1.

Derivation: let `M` be the matrix and `p(x) = det(x I - M) = sum over j of c_j x^(n-j)` with `c_0 = 1`. The adjugate `B(x) = adj(x I - M)` is a matrix polynomial `B(x) = sum over k = 0..n-1 of B_k x^(n-1-k)` with `(x I - M) B(x) = p(x) I`. Compare the coefficients of `x^(n-k)`: `B_k - M B_(k-1) = c_k I` for `k >= 1` and `B_0 = I`, so `B_k = M B_(k-1) + c_k I`. Jacobi's formula gives `p'(x) = tr adj(x I - M) = tr B(x)`. The coefficient of `x^(n-1-k)` is `(n-k) c_k` in `p'(x)` and `tr B_k` in `tr B(x)`, so `tr B_k = (n-k) c_k`. Take the trace of the recursion: `(n-k) c_k = tr(M B_(k-1)) + n c_k`, so `c_k = -tr(M B_(k-1)) / k`. This is the code: `N` after the update of step `k` is `B_(k-1)` (`B_0 = I` from `N = 0` and `c[n] = 1`), and `c[n-k] = c_k = -trace(M N) / k`. For a whole matrix `M` each `B_k` is whole and `p` has whole coefficients, so `k` divides `tr(M B_(k-1))` exactly; the code returns `Error::NoValue` if it does not (and on overflow). Here `M = Q = D + A`, with whole entries.

## distance_characteristic_polynomial

What it calculates: the characteristic polynomial of the distance matrix.

Equation: `p(x) = det(x I - M)`, where `M` is the distance matrix (entry `(i, j)` is the number of edges of a shortest path, found by a breadth-first search from each vertex over bit sets). The entries and `x` are plain numbers without units; the coefficients are integers.

Steps the code does (the Leverrier recursion, `leverrier` in `src/charpoly.rs`), for a matrix `M` of order `n`:

1. Set `c[n] = 1`, `c[k] = 0` for `k < n`, and `N = 0` (the zero matrix).
2. For `k = 1` to `n`: set `N = M*N + c[n-k+1]*I`; then set `c[n-k] = -trace(M*N) / k`.
3. The division by `k` must be exact. If it is not, or if any `i128` product or sum overflows (checked arithmetic), the function returns `Error::NoValue` (an overflow). It never returns a wrong value.
4. The result is the polynomial `c[n] x^n + ... + c[0]`, monic, with `i128` coefficients.

Range and errors: the order `n` is at most 32 (`MAX_VERTICES`). The empty graph (`n = 0`) gives the polynomial 1.

Extra error: if the graph is not connected, the function returns `Error::NoValue` ("the graph is not connected") before the recursion.

Derivation: let `M` be the matrix and `p(x) = det(x I - M) = sum over j of c_j x^(n-j)` with `c_0 = 1`. The adjugate `B(x) = adj(x I - M)` is a matrix polynomial `B(x) = sum over k = 0..n-1 of B_k x^(n-1-k)` with `(x I - M) B(x) = p(x) I`. Compare the coefficients of `x^(n-k)`: `B_k - M B_(k-1) = c_k I` for `k >= 1` and `B_0 = I`, so `B_k = M B_(k-1) + c_k I`. Jacobi's formula gives `p'(x) = tr adj(x I - M) = tr B(x)`. The coefficient of `x^(n-1-k)` is `(n-k) c_k` in `p'(x)` and `tr B_k` in `tr B(x)`, so `tr B_k = (n-k) c_k`. Take the trace of the recursion: `(n-k) c_k = tr(M B_(k-1)) + n c_k`, so `c_k = -tr(M B_(k-1)) / k`. This is the code: `N` after the update of step `k` is `B_(k-1)` (`B_0 = I` from `N = 0` and `c[n] = 1`), and `c[n-k] = c_k = -trace(M N) / k`. For a whole matrix `M` each `B_k` is whole and `p` has whole coefficients, so `k` divides `tr(M B_(k-1))` exactly; the code returns `Error::NoValue` if it does not (and on overflow). Here `M` is the distance matrix; the graph is connected (checked first), so every entry is a finite whole number.

## seidel_characteristic_polynomial

What it calculates: the characteristic polynomial of the Seidel matrix.

Equation: `p(x) = det(x I - M)`, where `M` is the Seidel matrix (diagonal 0; off the diagonal: -1 when joined, +1 when not joined). The entries and `x` are plain numbers without units; the coefficients are integers.

Steps the code does (the Leverrier recursion, `leverrier` in `src/charpoly.rs`), for a matrix `M` of order `n`:

1. Set `c[n] = 1`, `c[k] = 0` for `k < n`, and `N = 0` (the zero matrix).
2. For `k = 1` to `n`: set `N = M*N + c[n-k+1]*I`; then set `c[n-k] = -trace(M*N) / k`.
3. The division by `k` must be exact. If it is not, or if any `i128` product or sum overflows (checked arithmetic), the function returns `Error::NoValue` (an overflow). It never returns a wrong value.
4. The result is the polynomial `c[n] x^n + ... + c[0]`, monic, with `i128` coefficients.

Range and errors: the order `n` is at most 32 (`MAX_VERTICES`). The empty graph (`n = 0`) gives the polynomial 1.

Derivation: let `M` be the matrix and `p(x) = det(x I - M) = sum over j of c_j x^(n-j)` with `c_0 = 1`. The adjugate `B(x) = adj(x I - M)` is a matrix polynomial `B(x) = sum over k = 0..n-1 of B_k x^(n-1-k)` with `(x I - M) B(x) = p(x) I`. Compare the coefficients of `x^(n-k)`: `B_k - M B_(k-1) = c_k I` for `k >= 1` and `B_0 = I`, so `B_k = M B_(k-1) + c_k I`. Jacobi's formula gives `p'(x) = tr adj(x I - M) = tr B(x)`. The coefficient of `x^(n-1-k)` is `(n-k) c_k` in `p'(x)` and `tr B_k` in `tr B(x)`, so `tr B_k = (n-k) c_k`. Take the trace of the recursion: `(n-k) c_k = tr(M B_(k-1)) + n c_k`, so `c_k = -tr(M B_(k-1)) / k`. This is the code: `N` after the update of step `k` is `B_(k-1)` (`B_0 = I` from `N = 0` and `c[n] = 1`), and `c[n-k] = c_k = -trace(M N) / k`. For a whole matrix `M` each `B_k` is whole and `p` has whole coefficients, so `k` divides `tr(M B_(k-1))` exactly; the code returns `Error::NoValue` if it does not (and on overflow). Here `M = J - I - 2A` (entries -1, +1 and 0 on the diagonal), with whole entries.

## walk_count

What it calculates: the number of walks with `k` edges in the graph, over all start vertices.

Definition: a walk of length `k` is a list of `k + 1` vertices where each two next to each other are joined (a vertex may repeat). The count is the sum of the entries of `A^k`, where `A` is the adjacency matrix, which is `1^T A^k 1`.

Steps the code does (`walk_vector`): start with the vector `v` of ones. Repeat `k` times: the new `v[i]` is the sum of `v[j]` over the neighbours `j` of `i`. The result is the sum of `v[i]` over all vertices. Each `v[i]` after `t` steps is the number of walks with `t` edges that start at `i`, because a walk from `i` is a first edge to a neighbour `j` followed by a walk from `j`.

Range and errors: `k` is at most 128, else `Error::InvalidInput` (name `k`). Sums use checked `u128` arithmetic: an overflow gives `Error::NoValue`. `k = 0` gives the number of vertices.

## closed_walk_count

What it calculates: the number of closed walks with `k` edges (a walk that ends where it starts), summed over all start vertices.

Definition: the count is `trace(A^k)`, the sum over `i` of the number of walks with `k` edges from `i` to `i`.

Steps the code does: for each source vertex `s`, start with the unit vector `e_s` and apply the neighbour-sum step of `walk_count` `k` times. Entry `s` of the result is the number of walks with `k` edges from `s` to `s`. The function adds these over all `s`.

Range and errors: `k` is at most 128, else `Error::InvalidInput` (name `k`). An overflow of `u128` gives `Error::NoValue`. `k = 0` gives the number of vertices.
