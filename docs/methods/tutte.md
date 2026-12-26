# Methods of the module tutte

Each section says what the code does. See docs/bibliography/README.md.

## tutte_polynomial

What it calculates: the Tutte polynomial `T(G; x, y) = sum t_ij x^i y^j` of `G`; the coefficients are counts. The graph with no edge gives 1.

Equation: `T(G) = 1` for no edge; `T(G) = y T(G - e)` for a loop `e`; `T(G) = x T(G / e)` for a bridge `e`; `T(G) = T(G - e) + T(G / e)` otherwise.

Steps the code does: if `g.size() > 24` it returns `Error::InvalidInput` (name `g`). It copies the edges into a multigraph `Multi` (an array of at most 24 pairs of `u8`, loops and parallel edges allowed). `deletion_contraction` first calls `reduce`: it removes each loop and counts it, and contracts each bridge (an edge whose end points are not joined by the other edges, found by a search) and counts it; this repeats until neither is left, giving `bridges` and `loops`. If no edge is left it returns the monomial `x^bridges y^loops`. Otherwise it takes edge 0, calls itself on the graph without it and on the graph with it contracted (the end `gone` is replaced by `keep` in the other edges; parallel copies become loops), adds the two polynomials, and multiplies the sum by `x^bridges y^loops` (a shift of the exponents). The running time can grow fast with the number of edges.

Range and errors: `Error::InvalidInput` for more than 24 edges. `Error::NoValue` (the helper `overflow`) if a coefficient or a degree does not fit; the coefficients of a graph of 24 edges are at most `2^24`.

Derivation: define `T(G; x, y) = sum over edge sets A of (x - 1)^(r(E) - r(A)) (y - 1)^(|A| - r(A))`, where `r(A) = n - c(A)` is the rank of `A`. The sum has the three rules of the code. (1) No edge: the only `A` is the empty set, `r = 0`, the term is 1. (2) A loop `e`: `r(A + e) = r(A)` and `r(E) = r(E - e)`; the sets with `e` have the extra factor `(y - 1)`, so `T(G) = (1 + (y - 1)) T(G - e) = y T(G - e)`. (3) A bridge `e`: the sets without `e` have `r(E) - r(A)` one more than in `G - e` (the rank of `G - e` is `r(E) - 1`), giving factor `(x - 1)` times the terms of `G/e`; the sets with `e` give the terms of `G/e` with `|A| - r(A)` and `r(E) - r(A)` the same. Total `((x - 1) + 1) T(G/e) = x T(G/e)`. (4) Otherwise: the sets `A` without `e` give `T(G - e)` (`r(E - e) = r(E)` because `e` is not a bridge), and the sets with `e` map one to one to the sets `A - e` of `G/e` with `r_(G/e)(A - e) = r(A) - 1` and `r_(G/e)(E - e) = r(E) - 1`, which leaves both exponents unchanged: `T(G/e)`. So `T(G) = T(G - e) + T(G/e)`. The four rules determine `T` by induction on the number of edges, whichever edge is taken, so the result does not depend on the order. The code applies them: it removes loops and contracts bridges first, and else takes edge 0.

## flow_polynomial

What it calculates: the flow polynomial `F(G, x)`, whose value at `k` counts the nowhere-zero flows with values in a group of order `k`, as an `IntPoly`.

Equation: as the code does it, `F(G, x) = (-1)^s T(G; 0, 1 - x)` with `s = m + c - n` (edges plus components minus vertices, the nullity).

Steps the code does: it computes `tutte_polynomial(g)`, then the nullity `s = size + component_count - order` and the sign `(-1)^s`. For each `j` it takes the coefficient `t_0j` (the terms with `x^0`) and adds `sign * t_0j * (1 - x)^j`, expanded by the binomial terms `(-1)^k C(j, k) x^k` (function `expand`, with checked `i128` steps).

Range and errors: the same as `tutte_polynomial` (at most 24 edges), and `Error::NoValue` when a step does not fit `i128`.

Derivation: let `F(G, x)` be defined by `F = (x - 1)^k F(G - loops)`-type rules: no edge: `F = 1`; a loop `e`: `F(G) = (x - 1) F(G - e)`; a bridge: `F = 0`; otherwise `F(G) = F(G/e) - F(G - e)`. Put `s(G) = m - n + c` (the nullity) and `U(G) = (-1)^s T(G; 0, 1 - x)`. Check the rules with the rules of `T` (see `tutte_polynomial`): no edge: `s = 0`, `T = 1`, `U = 1`. Loop: `s` goes up by 1 against `G - e`, `T = y T(G - e)` with `y = 1 - x`, `U(G) = -(1 - x) U(G - e) = (x - 1) U(G - e)`. Bridge: `T = x T(G/e)` with `x = 0`, so `U = 0`. Otherwise `T(G) = T(G - e) + T(G/e)`; the nullity of `G - e` is `s - 1` (`e` not a bridge) and that of `G/e` is `s` (one edge and one vertex less), so `U(G) = -U(G - e) + U(G/e)`, which is the rule of `F`. The rules and the start values agree, so `F = U`. This is the identity `F(G, x) = (-1)^s T(G; 0, 1 - x)` that the code uses; it expands `T` by `t_0j (1 - x)^j` with the binomial theorem.

## reliability_polynomial

What it calculates: the all-terminal reliability polynomial `R(G, p)`: the chance that the graph stays connected when each edge works with chance `p`, as an `IntPoly` in `p`.

Equation: as the code does it, for a connected graph with `r = n - 1` and nullity `s = m - r`: `R(G, p) = sum_j (sum_i t_ij) p^r (1 - p)^(s - j)`. For a graph with 0 or 1 vertex the code gives 1; a graph that is not connected gives the zero polynomial.

Steps the code does: it computes `tutte_polynomial(g)`. If the order is at most 1 it sets the polynomial to 1. Otherwise, if `component_count(g) == 1`, then for each `j` it sums the coefficients `t_ij` over `i` and adds `sum * p^r * (1 - p)^(s - j)` with the binomial expansion of `expand`. If the graph is not connected it leaves the polynomial at 0.

Range and errors: the same as `tutte_polynomial` (at most 24 edges), and `Error::NoValue` when a step does not fit `i128`.

Derivation: let `R(G, p)` be the chance that the graph stays connected when each edge works with chance `p`, independently. Condition on an edge `e`: if `e` fails (chance `1 - p`) the graph is `G - e`; if it works (chance `p`) the graph is connected exactly when `G/e` is. So `R(G) = (1 - p) R(G - e) + p R(G/e)`. A loop does not change connection: `R(G) = R(G - e)`. A bridge must work: `R(G) = p R(G/e)`. One vertex: `R = 1`. Put `V(G) = p^(n-1) (1 - p)^s T(G; 1, 1/(1 - p))` with `s = m - n + 1` for a connected graph. With the rules of `T` at `x = 1`: a loop gives `T = y T(G - e)`, `s` goes up by 1, so `V(G) = (1 - p) (1/(1 - p)) V(G - e) = V(G - e)`; a bridge gives `T = T(G/e)` (`x = 1`) and `p^(n-1)` against `p^(n-2)`, `V(G) = p V(G/e)`; otherwise `T(G) = T(G - e) + T(G/e)`, where `G - e` has the same `n` and `s - 1`, and `G/e` has `n - 1` and the same `s`, so `V(G) = (1 - p) V(G - e) + p V(G/e)`. The rules and start values agree: `R = V`. With `T(1, y) = sum over j of (sum over i of t_ij) y^j`, `R(G, p) = sum over j of (sum_i t_ij) p^r (1 - p)^(s - j)`, `r = n - 1`: the code. A disconnected graph has `R = 0`.
