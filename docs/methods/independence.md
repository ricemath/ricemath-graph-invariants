# Methods of the module independence

Each section says what the code does. See docs/bibliography/README.md.

## independence_polynomial

What it calculates: the polynomial `I(G, x) = sum over the independent sets S of G of x^|S|` (an independent set has no two joined vertices; the empty set counts). The coefficient of `x^k` is the number of independent sets with `k` vertices.

Equation: `I(G, x) = I(G - v, x) + x I(G - N[v], x)`, where `N[v]` is `v` and its neighbours; `I(empty graph with no vertex) = 1`.

Steps the code does (`independence_of`): it works on a bit set of the vertices that are left. It takes the lowest vertex `v`. It computes the polynomial of the rest without `v` ("skip") and, unless `v` has no neighbour in the rest, the polynomial of the rest without `N[v]` ("take"). The result is `skip + x * take`. If `v` has no neighbour in the rest, take equals skip, so the code reuses it. The empty set gives 1.

Derivation: split the independent sets of `G` by whether they hold `v`. Those without `v` are the independent sets of `G - v`. Those with `v` hold no neighbour of `v`; removing `v` leaves an independent set of `G - N[v]`, and each independent set of `G - N[v]` plus `v` is independent in `G`. Such a set has one more vertex, which gives the factor `x`. The two classes cover each set once. A graph with no vertex has the one set `{}`, so `I = 1`. The recursion ends because the vertex set gets smaller.

Range and errors: the order is at most 32. The function does not fail.

## clique_polynomial

What it calculates: the polynomial `sum over the cliques S of G of x^|S|` (a clique has every two vertices joined; the empty set counts).

Definition: a set is a clique of `G` exactly when it is independent in the complement graph. So the clique polynomial of `G` is the independence polynomial of the complement of `G`.

Steps the code does: `independence_polynomial(g.complement())`.

## independence_number

What it calculates: the size of a largest independent set.

Definition: it is the degree of the independence polynomial, because the coefficient of `x^k` counts the independent sets with `k` vertices. The code returns `independence_polynomial(g).degree()`. An empty graph with no vertex gives 0.

## clique_number

What it calculates: the size of a largest clique.

Definition: it is the degree of the clique polynomial. The code returns `clique_polynomial(g).degree()`. An empty graph with no vertex gives 0.

## domination_polynomial

What it calculates: the polynomial `D(G, x)` whose coefficient of `x^k` is the number of dominating sets with `k` vertices (a set `D` dominates when each vertex is in `D` or has a neighbour in `D`).

Equation: `D(G, x) = sum over the sets S of vertices of (-1)^|S| (1 + x)^(n - |N[S]|)`, where `N[S]` is the union of the closed neighbourhoods of the vertices of `S`.

Steps the code does (`domination_terms`): a recursion over the vertices in index order. For each vertex it either leaves it out of `S` or puts it in `S` (the sign flips and its closed neighbourhood is added to the covered set). When no vertex is left, it adds the sign to `terms[free]`, where `free = n - |N[S]|`. If the covered set is already all vertices, it stops early. Then, for each `m`, it expands `terms[m] (1 + x)^m` with exact binomial coefficients in `i128` and adds to the polynomial.

Derivation: a set `D` is dominating when no vertex is left undominated. For a set `S` of vertices, let `A(S)` be the sets `D` that dominate none of the vertices of `S`. A vertex `s` is dominated by `D` when `D` meets `N[s]`, so `A(S)` is the family of sets `D` that miss `N[S]`. By inclusion and exclusion, the number of sets `D` that leave no vertex undominated is `sum over S of (-1)^|S| |A(S)|`. Counting by the size of `D`, the sets that miss `N[S]` are the subsets of the other `n - |N[S]|` vertices, and their generating function is `(1 + x)^(n - |N[S]|)`. This gives the equation. The early stop is correct: when the covered set of a partial choice is already all vertices, the vertices still to decide give terms with `free = 0` and signs that sum to `(1 - 1)^r = 0` for `r > 0` vertices left, so they add nothing. When no vertex is left, the term is added as normal.

Range and errors: the order is at most 24 (`MAX_DOMINATION_VERTICES`), else `Error::InvalidInput` (name `g`). An overflow gives `Error::NoValue`.

## domination_number

What it calculates: the size of a smallest dominating set.

Definition: it is the least `k` with a dominating set of size `k`, which is the lowest power of `x` that has a positive coefficient in the domination polynomial. The code returns the position of the first positive coefficient (0 if there is none, which happens for the graph with no vertex).

Range and errors: the same as `domination_polynomial`.

## independent_domination_number

What it calculates: the size of a smallest set that is both independent and dominating.

Definition: the least `k` such that some independent set of `k` vertices dominates all vertices.

Steps the code does (`independent_dominating`): it searches over `available` vertices and the `undominated` vertices. If nothing is undominated, it returns 0. If no vertex is available, it returns `n + 1` (no solution on this branch). It takes the lowest available vertex `v` and tries two cases. Take `v`: the cost is 1 plus the result with `N[v]` removed from the available set and from the undominated set. Skip `v`: the cost is the result with `v` removed from the available set. If `v` is undominated and has no available neighbour, skipping cannot dominate `v`, so the code returns "take" without the second case. The result is the minimum. Taking `v` removes its neighbours from the choice, so the chosen set is independent; the search covers all independent sets, so the minimum is exact.

Range and errors: the order is at most 32. The function does not fail. The time can be exponential.

Derivation: an independent set `S` is maximal exactly when each vertex outside `S` has a neighbour in `S`, that is, when `S` dominates. (If a vertex outside `S` had no neighbour in `S`, it could be added and keep `S` independent; if `S` dominates, adding any vertex breaks independence.) So the sets that are both independent and dominating are the maximal independent sets, and the number asked for is the size of the smallest one. The search of the code goes through the independent sets (take `v` removes `N[v]` from the choice; skip `v` removes only `v`) in the order of the lowest available vertex and keeps the least size of a set that leaves no vertex undominated: this is a proof by exhaustion, because each independent set is reached by exactly one path of take and skip choices. The pruning (return `take` when `v` is undominated and has no available neighbour) only skips a branch in which `v` could never be dominated.

## vertex_cover_number

What it calculates: the size of a smallest vertex cover (a set that holds at least one end of each edge).

Equation: `n - independence_number(G)`.

Derivation: a set `C` is a vertex cover exactly when its complement is independent. If `C` is a cover, no edge has both ends outside `C`, so the vertices outside `C` are independent. If the vertices outside `C` are independent, each edge has an end in `C`. So the covers are the complements of the independent sets, and the smallest cover has `n - alpha` vertices, where `alpha` is the size of a largest independent set.
