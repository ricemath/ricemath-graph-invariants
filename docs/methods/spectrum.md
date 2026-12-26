# Methods of the module spectrum

Each section says what the code does. See docs/bibliography/README.md.

All four functions do the same two steps (`spectrum_of`). First `check_out` returns `Error::InvalidInput` (name `out`) when `out` has fewer than `order` places. Then `matrix_of` builds the symmetric matrix in the caller float type `T`, and `symmetric_eigenvalues` (module `eigen`, the cyclic Jacobi method of design point C6 in `PLAN.md`) writes its eigenvalues, sorted ascending, into `out[..order]` and the function returns `order`. The Jacobi method stops when the sum of the squares of the off-diagonal entries is at most `eps^2` times the sum of the squares of all entries, and returns `Error::NoValue` if that does not happen within 64 sweeps. The register names no source that was read for the Jacobi method or for the accuracy bound.

## adjacency_spectrum

What it calculates: the eigenvalues of the adjacency matrix `A`, with `A_ij = 1` when `i` and `j` are joined and 0 otherwise.

Equation: the numbers `lambda` with `det(A - lambda I) = 0`, each with its multiplicity.

Steps the code does: see the text above, with `matrix_of(Adjacency)`.

Range and errors: the order is at most 32. `Error::InvalidInput` when `out` is too short; `Error::NoValue` when the Jacobi method does not stop. The graph with no vertex gives 0 values.

## laplacian_spectrum

What it calculates: the eigenvalues of the Laplacian `L = D - A`, `D` the diagonal matrix of the degrees.

Equation: `L_ii = deg(i)`, `L_ij = -1` for joined `i != j`, 0 otherwise; the eigenvalues are the roots of `det(L - lambda I)`.

Steps the code does: see the text above, with `matrix_of(Laplacian)`.

Range and errors: as `adjacency_spectrum`.

## signless_laplacian_spectrum

What it calculates: the eigenvalues of the signless Laplacian `Q = D + A`.

Equation: `Q_ii = deg(i)`, `Q_ij = 1` for joined `i != j`, 0 otherwise.

Steps the code does: see the text above, with `matrix_of(SignlessLaplacian)`.

Range and errors: as `adjacency_spectrum`.

## normalized_laplacian_spectrum

What it calculates: the eigenvalues of the normalized Laplacian `N = I - D^(-1/2) A D^(-1/2)`, where a vertex with degree 0 has a zero row and column.

Equation: `N_ii = 1` when `deg(i) > 0` (0 otherwise), `N_ij = -1 / sqrt(deg(i) deg(j))` for joined `i != j`, 0 otherwise.

Steps the code does: see the text above, with `matrix_of(NormalizedLaplacian)`; the entry `-1 / sqrt(deg(i) deg(j))` is formed in `T`.

Range and errors: as `adjacency_spectrum`.
