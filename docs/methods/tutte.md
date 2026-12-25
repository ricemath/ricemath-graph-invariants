# Methods of the module tutte

Each section says what the code does. See docs/bibliography/README.md.

## tutte_polynomial

What it calculates: the Tutte polynomial `T(G; x, y) = sum t_ij x^i y^j` of `G`; the coefficients are counts. The graph with no edge gives 1.

Equation: `T(G) = 1` for no edge; `T(G) = y T(G - e)` for a loop `e`; `T(G) = x T(G / e)` for a bridge `e`; `T(G) = T(G - e) + T(G / e)` otherwise. The register names no source that was read for these rules.

Steps the code does: if `g.size() > 24` it returns `Error::InvalidInput` (name `g`). It copies the edges into a multigraph `Multi` (an array of at most 24 pairs of `u8`, loops and parallel edges allowed). `deletion_contraction` first calls `reduce`: it removes each loop and counts it, and contracts each bridge (an edge whose end points are not joined by the other edges, found by a search) and counts it; this repeats until neither is left, giving `bridges` and `loops`. If no edge is left it returns the monomial `x^bridges y^loops`. Otherwise it takes edge 0, calls itself on the graph without it and on the graph with it contracted (the end `gone` is replaced by `keep` in the other edges; parallel copies become loops), adds the two polynomials, and multiplies the sum by `x^bridges y^loops` (a shift of the exponents). The running time can grow fast with the number of edges.

Range and errors: `Error::InvalidInput` for more than 24 edges. `Error::NoValue` (the helper `overflow`) if a coefficient or a degree does not fit; the coefficients of a graph of 24 edges are at most `2^24`.

## flow_polynomial

What it calculates: the flow polynomial `F(G, x)`, whose value at `k` counts the nowhere-zero flows with values in a group of order `k`, as an `IntPoly`.

Equation: as the code does it, `F(G, x) = (-1)^s T(G; 0, 1 - x)` with `s = m + c - n` (edges plus components minus vertices, the nullity). The register names no source that was read for this identity.

Steps the code does: it computes `tutte_polynomial(g)`, then the nullity `s = size + component_count - order` and the sign `(-1)^s`. For each `j` it takes the coefficient `t_0j` (the terms with `x^0`) and adds `sign * t_0j * (1 - x)^j`, expanded by the binomial terms `(-1)^k C(j, k) x^k` (function `expand`, with checked `i128` steps).

Range and errors: the same as `tutte_polynomial` (at most 24 edges), and `Error::NoValue` when a step does not fit `i128`.

## reliability_polynomial

What it calculates: the all-terminal reliability polynomial `R(G, p)`: the chance that the graph stays connected when each edge works with chance `p`, as an `IntPoly` in `p`.

Equation: as the code does it, for a connected graph with `r = n - 1` and nullity `s = m - r`: `R(G, p) = sum_j (sum_i t_ij) p^r (1 - p)^(s - j)`. The register names no source that was read for this identity. For a graph with 0 or 1 vertex the code gives 1; a graph that is not connected gives the zero polynomial.

Steps the code does: it computes `tutte_polynomial(g)`. If the order is at most 1 it sets the polynomial to 1. Otherwise, if `component_count(g) == 1`, then for each `j` it sums the coefficients `t_ij` over `i` and adds `sum * p^r * (1 - p)^(s - j)` with the binomial expansion of `expand`. If the graph is not connected it leaves the polynomial at 0.

Range and errors: the same as `tutte_polynomial` (at most 24 edges), and `Error::NoValue` when a step does not fit `i128`.
