# Methods of the module families

Each section says what the code does. See docs/bibliography/README.md. All counts are `u128` with checked arithmetic: an overflow gives `Error::NoValue`. A value of `n` above the limit of a function gives `Error::InvalidInput` (name `n`).

## labeled_graph_count

What it calculates: the number of graphs on the vertices `1..n` (each pair of vertices is an edge or not).

Equation: `2^(n (n-1) / 2)`. Limit: `n <= 16`.

Steps the code does: it computes `e = n (n-1) / 2` and returns `2^e` with a checked power.

Derivation: a graph on `n` labelled vertices is a choice, for each of the `n (n-1) / 2` unordered pairs, of edge or no edge. The choices are independent, so there are `2^(n (n-1) / 2)` graphs.

## connected_labeled_graph_count

What it calculates: the number of connected graphs on `n` labelled vertices.

Equation: with `g(m) = 2^(m (m-1) / 2)`, `c(m) = g(m) - sum over k = 1..m-1 of C(m-1, k-1) c(k) g(m-k)`, and `c(0) = 1`. Limit: `n <= 16`.

Steps the code does: for `m = 1` to `n` it forms the sum from the earlier `c(k)` with a binomial coefficient (exact, `u128`) and subtracts it from `g(m)`.

Derivation: every graph on `m` labelled vertices has a component that holds vertex 1. Let that component have `k` vertices. Choose its other `k - 1` vertices in `C(m-1, k-1)` ways. The component is a connected graph on those `k` vertices: `c(k)` ways. The other `m - k` vertices carry any graph: `g(m-k)` ways, and there is no edge between the two parts. The cases `k = 1..m` cover each graph once, so `g(m) = sum over k = 1..m of C(m-1, k-1) c(k) g(m-k)`. The term `k = m` is `c(m)` (as `g(0) = 1`); move the other terms to the left side.

## labeled_tree_count

What it calculates: the number of trees on `n` labelled vertices.

Equation: `n^(n-2)` for `n >= 2`; 1 for `n = 0` and `n = 1`. Limit: `n <= 28`.

Steps the code does: it returns 1 for `n < 2`, else a checked power `n^(n-2)`.

Derivation: the labelled trees on `n` vertices are the spanning trees of the complete graph `K_n`, so the count is `det` of the reduced Laplacian of `K_n` (matrix-tree theorem, see `spanning_tree_count`). That matrix has size `n - 1`, with `n - 1` on the diagonal and `-1` elsewhere, that is `n I - J` with `J` the all-ones matrix of size `n - 1`. `J` has the eigenvalue `n - 1` once (vector of ones) and 0 `n - 2` times, so `n I - J` has the eigenvalue `n - (n - 1) = 1` once and `n` `n - 2` times. The determinant is the product, `n^(n-2)`. For `n = 1` the empty product gives 1 and for `n = 0` the code gives 1 by convention.

## unlabeled_graph_count

What it calculates: the number of graphs on `n` vertices up to a relabelling of the vertices.

Equation: the sum over the partitions `lambda` of `n` (the cycle types of permutations of the vertices) of `2^(e(lambda)) / z(lambda)`, where `z(lambda)` is the product over the parts of `l * (multiplicity so far)` and `e(lambda)` is the sum over the parts `a` of `floor(a/2)` plus the sum over each pair of parts of `gcd(a, b)`. The sum is formed as `sum (n!/z) 2^e` and divided at the end by `n!`. Limit: `n <= 16`; `n = 0` gives 1.

Steps the code does: it generates the partitions of `n` in a fixed order with a loop over the array `parts` (it lowers the last part greater than 1 and fills the rest with the largest parts allowed), and adds the term of each partition. It stops after the partition `1 + 1 + ... + 1`.

Derivation (Burnside): the unlabelled graphs are the orbits of the symmetric group `S_n` on the `2^C(n,2)` graphs on `n` labelled vertices. By Burnside's lemma their number is `(1/n!) sum over permutations pi of Fix(pi)`, where `Fix(pi)` is the number of graphs with `pi(E) = E`. A graph is fixed exactly when its edge set is a union of cycles of `pi` acting on the pairs of vertices, so `Fix(pi) = 2^(number of cycles of pi on pairs)`. For a cycle of `pi` of length `l`, the pairs inside it fall into `floor(l/2)` cycles (the pairs at distance `d < l/2` give `l` pairs and one cycle of length `l`... the pairs at distance `d` form one cycle of length `l`; at distance `l/2` for even `l` the cycle has length `l/2`; this makes `floor(l/2)` cycles in all). For two cycles of lengths `l` and `m`, the `l m` pairs with one vertex in each fall into `l m / lcm(l, m) = gcd(l, m)` cycles. So `e(lambda) = sum over parts floor(a/2) + sum over pairs of parts gcd(a, b)`. The number of permutations of the cycle type `lambda` is `n!/z(lambda)` with `z = prod over l of l^(m_l) m_l!`. Hence the count is `sum over lambda of 2^(e(lambda))/z(lambda)`, as the code does it (formed as `sum (n!/z) 2^e` and then divided by `n!`).

## unlabeled_tree_count

What it calculates: the number of trees on `n` vertices up to isomorphism.

Equation: with `r(m)` the number of rooted trees on `m` vertices, `t(n) = r(n) - (sum over i = 1..n-1 of r(i) r(n-i) - [n even] r(n/2)) / 2`, for `n >= 3`; 1 for `n < 3`. Limit: `n <= 84`.

Steps the code does: it builds `r` with `rooted_counts` (see `unlabeled_rooted_tree_count`), forms the sum of products, subtracts `r(n/2)` for even `n`, halves it and subtracts the result from `r(n)`.

Derivation: in a tree `T` count the vertex classes (orbits of the automorphism group on the vertices) and the edge classes. Rooting `T` at a vertex of each class gives `r_T` rooted trees, so the vertex classes sum to `r(n)` over all trees `T`. Take the edge classes: the number of classes of edges of `T` is the number of rooted-tree pairs, as follows. Cut an edge: it gives an ordered pair of rooted trees of sizes `i` and `n - i`, up to swapping when the edge is reversed by an automorphism. The number of unordered pairs of rooted trees with sizes summing to `n` is `(sum over i = 1..n-1 of r(i) r(n-i) + [n even] r(n/2))/2`, in which the term `r(n/2)` counts the pairs of equal rooted trees, which are the edges that an automorphism swaps. Each unordered pair joined by an edge is one tree with one marked edge class, and the edge classes with swapped ends are the equal pairs, so (vertex classes) - (edge classes) = 1 for each tree (Otter's dissimilarity count, from `|V| - |E| = 1` for a tree, applied to the orbits: the orbit graph of the automorphism group is again a tree, with the edge `v w` fixed by an automorphism that swaps its ends being counted as a half-edge at its centre). Summing over all trees: `t(n) = r(n) - (number of unordered pairs of unequal rooted trees with total `n`) = r(n) - (sum over i = 1..n-1 of r(i) r(n-i) - [n even] r(n/2))/2`. This is the formula of the code; the pairs `(i, n-i)` and `(n-i, i)` are the same unordered pair, and `sum r(i) r(n-i)` counts each unequal pair twice and each equal pair once, so the pairs of unequal trees are `(sum - [n even] r(n/2))/2`.

## labeled_rooted_tree_count

What it calculates: the number of trees on `n` labelled vertices with one vertex chosen as the root.

Equation: `n^(n-1)` for `n >= 1`; 0 for `n = 0`. Limit: `n <= 27`.

Steps the code does: a checked power `n^(n-1)`.

Derivation: a rooted labelled tree is a labelled tree with one vertex chosen as the root; each of the `n^(n-2)` trees (see `labeled_tree_count`) has `n` choices of the root, so the count is `n * n^(n-2) = n^(n-1)` for `n >= 1`. For `n = 0` there is no vertex to be the root, so the count is 0 (the code does this).

## labeled_forest_count

What it calculates: the number of forests (graphs with no cycle) on `n` labelled vertices.

Equation: `f(0) = 1` and `f(m) = sum over k = 1..m of C(m-1, k-1) t(k) f(m-k)`, where `t(k) = k^(k-2)` is `labeled_tree_count`. Limit: `n <= 28`.

Steps the code does: for `m = 1` to `n` it forms the sum from the earlier values with exact binomial coefficients.

Derivation: let `f(m)` be the number of forests on `m` labelled vertices, `f(0) = 1`. In a forest on `m >= 1` vertices, the component of vertex 1 is a tree with `k` vertices. Its other `k - 1` vertices are chosen in `C(m-1, k-1)` ways, the tree on them in `t(k) = k^(k-2)` ways (`labeled_tree_count`), and the other `m - k` vertices carry any forest, in `f(m-k)` ways, with no edge between the two parts. The sizes `k = 1..m` split the forests into disjoint classes, so `f(m) = sum over k = 1..m of C(m-1, k-1) t(k) f(m-k)`, which is the loop of the code.

## unlabeled_rooted_tree_count

What it calculates: the number of rooted trees on `n` vertices up to isomorphism.

Equation: `r(1) = 1` and `r(m+1) = (sum over k = 1..m of s(k) r(m-k+1)) / m`, where `s(k) = sum over the divisors d of k of d r(d)`. Limit: `n <= 84`.

Steps the code does (`rooted_counts`): for `m = 1` to `n-1` it forms `s(m)` from the divisors of `m`, then the sum, and divides by `m`. The division must be exact, else `Error::NoValue`.

Derivation: a rooted tree is a root with a multiset of rooted trees (the branches). Let `r(m)` be the number of rooted trees on `m` vertices and `R(x) = sum r(m) x^m`. A multiset of objects with the counts `r(k)` has the generating function `prod over k of (1 - x^k)^(-r(k))` (the Euler transform), and the root adds one vertex: `R(x) = x prod over k of (1 - x^k)^(-r(k))`. Take the logarithm and then `x d/dx`: `x R'(x)/R(x) = 1 + sum over k of r(k) k x^k/(1 - x^k) = 1 + sum over n >= 1 of s(n) x^n`, with `s(n) = sum over d | n of d r(d)`. Multiply by `R(x)` and compare the coefficient of `x^(m+1)`: `m r(m+1) + ... `: `(m+1) r(m+1) = r(m+1) + sum over k = 1..m of s(k) r(m+1-k)`, so `m r(m+1) = sum over k = 1..m of s(k) r(m-k+1)`. This is the recursion of the code with `r(1) = 1`; the division by `m` is exact because `r(m+1)` is a whole number.

## unlabeled_connected_graph_count

What it calculates: the number of connected graphs on `n` vertices up to isomorphism.

Equation: let `G(m)` be `unlabeled_graph_count(m)`. The code forms `a(m) = m G(m) - sum over k = 1..m-1 of b(k) G(m-k)`, then `C(m) = (a(m) - sum over the divisors d < m of m of d C(d)) / m`, with `C(0) = 1` and `b(k)` the value `a(k)` before the divisor sum. Limit: `n <= 16`.

Steps the code does: it loops `m = 1..n`, calls `unlabeled_graph_count(m)`, and forms both sums with checked arithmetic.

Derivation: a graph is a multiset of connected graphs, so with `C(k)` the number of connected graphs on `k` vertices and `G(n)` the number of graphs on `n` vertices, `sum G(n) x^n = prod over k >= 1 of (1 - x^k)^(-C(k))` (Euler transform). Take `x d/dx` of the logarithm: `n G(n) = sum over k = 1..n of b(k) G(n-k)`, with `b(k) = sum over d | k of d C(d)` and `G(0) = 1`. The code solves this for `b(m) = m G(m) - sum over k = 1..m-1 of b(k) G(m-k)` (the value `a(m)`), and then `m C(m) = b(m) - sum over the divisors d < m of m of d C(d)`, which is the divisor step of the code; the value `G(m)` is `unlabeled_graph_count(m)` (Burnside). The division by `m` is exact.

## unlabeled_forest_count

What it calculates: the number of forests on `n` vertices up to isomorphism.

Equation: `F(0) = 1` and `m F(m) = sum over k = 1..m of b(k) F(m-k)`, where `b(k) = sum over the divisors d of k of d t(d)` and `t` is `unlabeled_tree_count`. Limit: `n <= 84`.

Steps the code does: it loops `m = 1..n`, forms `b(m)` and the sum, and divides by `m` (integer division).

Derivation: a forest is a multiset of trees, so with `t(d)` the number of trees on `d` vertices (`unlabeled_tree_count`), `sum F(n) x^n = prod over k of (1 - x^k)^(-t(k))` (Euler transform) and the logarithmic derivative gives `m F(m) = sum over k = 1..m of b(k) F(m-k)` with `b(k) = sum over d | k of d t(d)` and `F(0) = 1`: the loop of the code. The division by `m` is exact because the left side is `m` times a whole number.

## labeled_even_graph_count

What it calculates: the number of graphs on `n` labelled vertices in which every vertex has an even degree.

Equation: `2^((n-1)(n-2)/2)` (for `n = 0` the code uses exponent 0, so the result is 1). Limit: `n <= 17`.

Steps the code does: it computes the exponent `(n-1)(n-2)/2` with `saturating_sub` and returns a checked power of 2.

Derivation: for `n >= 1`, take any graph `H` on the vertices `1..n-1`: there are `2^((n-1)(n-2)/2)` of them. Join vertex `n` to exactly the vertices of odd degree in `H`. Every vertex `v < n` then has even degree (its degree in `H` plus 1 if it was odd). The degree of vertex `n` is the number of odd-degree vertices of `H`, which is even, because the sum of the degrees of `H` is twice the number of edges and so the number of odd terms is even. So each `H` gives one even graph. Conversely, an even graph `G` on `1..n` is the graph `H = G - n` plus the edges of `n`; for each `v < n`, the degree of `v` in `G` is even, so `v` is joined to `n` exactly when `v` has odd degree in `H`. So `G` is the graph that the construction gives from `H`. The map is a bijection, so the count is `2^((n-1)(n-2)/2)`. For `n = 1` the count is 1 (the single vertex, exponent 0), as the code gives.

## labeled_bicoloured_graph_count

What it calculates: the number of pairs (`S`, `E`) where `S` is a subset of the vertices `1..n` (one colour class) and `E` is a set of edges that join a vertex of `S` to a vertex outside `S`.

Equation: `sum over k = 0..n of C(n, k) 2^(k (n-k))`. Limit: `n <= 20`.

Steps the code does: for each `k` it adds the exact binomial `C(n, k)` times the checked power `2^(k (n-k))`.

Derivation: choose the colour class `S` with `k` vertices in `C(n, k)` ways. There are `k (n-k)` pairs with one end in `S` and one outside, and each pair is an edge or not, independently: `2^(k (n-k))` choices. The sum over `k` counts each pair (`S`, `E`) once. This count is the definition given here; the code does the sum and nothing else.
