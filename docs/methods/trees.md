# Methods of the module trees

Each section says what the code does. See docs/bibliography/README.md.

## spanning_tree_count

What it calculates: the number of spanning trees of `G` (trees that use every vertex and only edges of `G`). The graph with no vertex gives 0, the graph with one vertex gives 1, and a graph that is not connected gives 0.

Equation: Kirchhoff's matrix-tree theorem: the count is the determinant of the Laplacian `L = D - A` with row and column 0 removed.

Steps the code does: if the order is 0 it returns 0. For each of three primes `p` near `2^62` (`PRIMES`) it builds the `(n-1) x (n-1)` reduced Laplacian modulo `p` (degree on the diagonal, `p - 1` for an edge, 0 otherwise) and finds its determinant by Gaussian elimination: it looks for a non-zero pivot in the column (a row swap flips the sign of the determinant; no pivot gives 0), multiplies the determinant by the pivot, and removes the column below with the pivot inverse found by Fermat's little theorem (`a^(p-2)`). For odd `p` the products use Montgomery form (`Mont`) with `u64` values and `u128` products; `det_mod_plain` is the same with plain `u128` products. The three residues are joined by the Chinese remainder theorem in Garner's steps into one `u128`.

Range and errors: the order is at most 32. A graph of at most 32 vertices has at most `32^30 = 2^150` spanning trees, below the product of the three primes (above `2^185`), so the joined value is the count. `Error::NoValue` when the joined value does not fit `u128`.

Derivation: orient each edge of `G` arbitrarily and let `B` be the incidence matrix with row `n` (the removed vertex) deleted: `B` has `n - 1` rows and `m` columns, with +1 and -1 in the two rows of each edge. Then `B B^T = D - A = L` with row and column removed (the reduced `L`), because the diagonal entry `i` counts the `deg(i)` edges at `i`, and the entry `(i, j)` has the product `-1` for each edge between `i` and `j`. By the Cauchy-Binet formula `det(B B^T) = sum over sets S of n - 1 edges of det(B_S)^2`, where `B_S` is the square submatrix of the columns in `S`. If `S` has a cycle, the columns of that cycle sum to 0 with signs, so `det B_S = 0`. If `S` is a spanning tree, peel a leaf (its row has one entry, `+-1`): expansion along that row removes the leaf and its edge and leaves the same form for a smaller tree, so `det B_S = +-1`. So the sum counts the spanning trees, each once. This is the matrix-tree theorem. The code computes this determinant modulo three primes with Gaussian elimination (the determinant is the product of the pivots, and a row swap flips its sign) and joins the residues by the Chinese remainder theorem; the value is below the product of the primes (see Range), so the joined residue is the count. A disconnected graph has no spanning tree and the determinant is 0.
