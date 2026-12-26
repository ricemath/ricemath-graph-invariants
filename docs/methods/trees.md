# Methods of the module trees

Each section says what the code does. See docs/bibliography/README.md.

## spanning_tree_count

What it calculates: the number of spanning trees of `G` (trees that use every vertex and only edges of `G`). The graph with no vertex gives 0, the graph with one vertex gives 1, and a graph that is not connected gives 0.

Equation: Kirchhoff's matrix-tree theorem: the count is the determinant of the Laplacian `L = D - A` with row and column 0 removed. The register names no source that was read for the theorem.

Steps the code does: if the order is 0 it returns 0. For each of three primes `p` near `2^62` (`PRIMES`) it builds the `(n-1) x (n-1)` reduced Laplacian modulo `p` (degree on the diagonal, `p - 1` for an edge, 0 otherwise) and finds its determinant by Gaussian elimination: it looks for a non-zero pivot in the column (a row swap flips the sign of the determinant; no pivot gives 0), multiplies the determinant by the pivot, and removes the column below with the pivot inverse found by Fermat's little theorem (`a^(p-2)`). For odd `p` the products use Montgomery form (`Mont`) with `u64` values and `u128` products; `det_mod_plain` is the same with plain `u128` products. The three residues are joined by the Chinese remainder theorem in Garner's steps into one `u128`.

Range and errors: the order is at most 32. A graph of at most 32 vertices has at most `32^30 = 2^150` spanning trees, below the product of the three primes (above `2^185`), so the joined value is the count. `Error::NoValue` when the joined value does not fit `u128`.
