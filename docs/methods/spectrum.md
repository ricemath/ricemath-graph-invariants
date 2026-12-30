# Methods of the module spectrum

Each section says what the code does. See docs/bibliography/README.md.

All four functions do the same two steps (`spectrum_of`). First `check_out` returns `Error::InvalidInput` (name `out`) when `out` has fewer than `order` places. Then `matrix_of` builds the symmetric matrix in the caller float type `T`, and `symmetric_eigenvalues` (module `eigen`, the cyclic Jacobi method of design point C6 in `PLAN.md`) writes its eigenvalues, sorted ascending, into `out[..order]` and the function returns `order`. The Jacobi method stops when the sum of the squares of the off-diagonal entries is at most `eps^2` times the sum of the squares of all entries, and returns `Error::NoValue` if that does not happen within 64 sweeps.

## adjacency_spectrum

What it calculates: the eigenvalues of the adjacency matrix `A`, with `A_ij = 1` when `i` and `j` are joined and 0 otherwise.

Equation: the numbers `lambda` with `det(A - lambda I) = 0`, each with its multiplicity.

Steps the code does: see the text above, with `matrix_of(Adjacency)`.

Range and errors: the order is at most 32. `Error::InvalidInput` when `out` is too short; `Error::NoValue` when the Jacobi method does not stop. The graph with no vertex gives 0 values.

Derivation: the matrix `M` is symmetric: `A`, `D` and ``A`` all have `M_ij = M_ji` by definition. A real symmetric matrix of order `n` has `n` real eigenvalues (spectral theorem), so the list sorted ascending has `n` entries. The cyclic Jacobi method applies the rotation `R` of the plane `(p, q)` with `a_pq != 0` chosen so that `(R^T M R)_pq = 0`. A rotation is orthogonal, so `R^T M R` has the same eigenvalues as `M` and the same Frobenius sum of squares. Only the rows and columns `p` and `q` change; the pair `a_pp, a_qq` takes the whole mass of `a_pq` from the off-diagonal part, so the sum of the squares of the off-diagonal entries falls by exactly `2 a_pq^2`. That sum is bounded below by 0 and falls at each rotation, so the sweeps drive it below the stop bound `eps^2` times the total, and the diagonal then gives the eigenvalues; if 64 sweeps do not suffice the code returns `Error::NoValue`. Check for `A`: the trace is 0 (no loops), so the eigenvalues sum to 0.

## laplacian_spectrum

What it calculates: the eigenvalues of the Laplacian `L = D - A`, `D` the diagonal matrix of the degrees.

Equation: `L_ii = deg(i)`, `L_ij = -1` for joined `i != j`, 0 otherwise; the eigenvalues are the roots of `det(L - lambda I)`.

Steps the code does: see the text above, with `matrix_of(Laplacian)`.

Range and errors: as `adjacency_spectrum`.

Derivation: the matrix `M` is symmetric: `A`, `D` and ``L = D - A`` all have `M_ij = M_ji` by definition. A real symmetric matrix of order `n` has `n` real eigenvalues (spectral theorem), so the list sorted ascending has `n` entries. The cyclic Jacobi method applies the rotation `R` of the plane `(p, q)` with `a_pq != 0` chosen so that `(R^T M R)_pq = 0`. A rotation is orthogonal, so `R^T M R` has the same eigenvalues as `M` and the same Frobenius sum of squares. Only the rows and columns `p` and `q` change; the pair `a_pp, a_qq` takes the whole mass of `a_pq` from the off-diagonal part, so the sum of the squares of the off-diagonal entries falls by exactly `2 a_pq^2`. That sum is bounded below by 0 and falls at each rotation, so the sweeps drive it below the stop bound `eps^2` times the total, and the diagonal then gives the eigenvalues; if 64 sweeps do not suffice the code returns `Error::NoValue`. Check for `L`: `x^T L x = sum over edges (x_i - x_j)^2`, because the term `x_i^2` appears `deg(i)` times in `x^T D x` and the cross terms `-2 x_i x_j` come from `-x^T A x`; so `L` is positive semidefinite, all eigenvalues are `>= 0`, and the vector of ones gives the eigenvalue 0 (each row sums to 0).

## signless_laplacian_spectrum

What it calculates: the eigenvalues of the signless Laplacian `Q = D + A`.

Equation: `Q_ii = deg(i)`, `Q_ij = 1` for joined `i != j`, 0 otherwise.

Steps the code does: see the text above, with `matrix_of(SignlessLaplacian)`.

Range and errors: as `adjacency_spectrum`.

Derivation: the matrix `M` is symmetric: `A`, `D` and ``Q = D + A`` all have `M_ij = M_ji` by definition. A real symmetric matrix of order `n` has `n` real eigenvalues (spectral theorem), so the list sorted ascending has `n` entries. The cyclic Jacobi method applies the rotation `R` of the plane `(p, q)` with `a_pq != 0` chosen so that `(R^T M R)_pq = 0`. A rotation is orthogonal, so `R^T M R` has the same eigenvalues as `M` and the same Frobenius sum of squares. Only the rows and columns `p` and `q` change; the pair `a_pp, a_qq` takes the whole mass of `a_pq` from the off-diagonal part, so the sum of the squares of the off-diagonal entries falls by exactly `2 a_pq^2`. That sum is bounded below by 0 and falls at each rotation, so the sweeps drive it below the stop bound `eps^2` times the total, and the diagonal then gives the eigenvalues; if 64 sweeps do not suffice the code returns `Error::NoValue`. Check for `Q`: `x^T Q x = sum over edges (x_i + x_j)^2 >= 0`, by the same count, so all eigenvalues are `>= 0`.

## normalized_laplacian_spectrum

What it calculates: the eigenvalues of the normalized Laplacian `N = I - D^(-1/2) A D^(-1/2)`, where a vertex with degree 0 has a zero row and column.

Equation: `N_ii = 1` when `deg(i) > 0` (0 otherwise), `N_ij = -1 / sqrt(deg(i) deg(j))` for joined `i != j`, 0 otherwise.

Steps the code does: see the text above, with `matrix_of(NormalizedLaplacian)`; the entry `-1 / sqrt(deg(i) deg(j))` is formed in `T`.

Range and errors: as `adjacency_spectrum`.

Derivation: the matrix `M` is symmetric: `A`, `D` and ``N`` all have `M_ij = M_ji` by definition. A real symmetric matrix of order `n` has `n` real eigenvalues (spectral theorem), so the list sorted ascending has `n` entries. The cyclic Jacobi method applies the rotation `R` of the plane `(p, q)` with `a_pq != 0` chosen so that `(R^T M R)_pq = 0`. A rotation is orthogonal, so `R^T M R` has the same eigenvalues as `M` and the same Frobenius sum of squares. Only the rows and columns `p` and `q` change; the pair `a_pp, a_qq` takes the whole mass of `a_pq` from the off-diagonal part, so the sum of the squares of the off-diagonal entries falls by exactly `2 a_pq^2`. That sum is bounded below by 0 and falls at each rotation, so the sweeps drive it below the stop bound `eps^2` times the total, and the diagonal then gives the eigenvalues; if 64 sweeps do not suffice the code returns `Error::NoValue`. Check for `N`: the entry `-1/sqrt(deg(i) deg(j))` is symmetric in `i, j`. On the vertices with `deg > 0`, `N = D^(-1/2) L D^(-1/2)`, so `x^T N x = sum over edges (y_i - y_j)^2` with `y = D^(-1/2) x`, which is `>= 0`; and `(y_i - y_j)^2 <= 2 (y_i^2 + y_j^2)`, which gives `x^T N x <= 2 x^T x`. So the eigenvalues are in `[0, 2]`. A vertex of degree 0 has a zero row and column and gives the eigenvalue 0.
