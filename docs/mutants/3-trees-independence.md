Before: 34 uncaught mutants; killed by this row: 4; equivalent: 29. One remains unresolved.

The original six-file command was started with cargo-mutants 27.1.0 and two
workers (the repository CPU limit). It was interrupted to prioritize the 93
mutations at the supplied survivor sites. The tables account for the original
34 mutants; no production algorithm is changed. The six-file sweep was started
again after adding tests and interrupted after its passing baseline and
colouring survivor; both broad sweeps remain incomplete.

## Regression tests (four original mutants)

| Location | Mutation | Regression test and observable result |
|---|---|---|
| independence::independent_dominating:300 | `+` → `-` | `impossible_partial_domination_has_a_strict_upper_sentinel` requires 4 for an impossible partial state on three vertices. |
| independence::independent_dominating:300 | `+` → `*` | The same private test requires a sentinel strictly above the graph order. |
| matching::nu_on:176 | `<` → `==` | `matching_can_leave_the_lowest_vertex_unmatched` requires two edges despite the isolated lowest vertex. |
| matching::nu_on:176 | `<` → `>` | The same test requires searching the unmatched branch when the current best is zero. |

The public tests are in `tests/mutants_3_trees_independence.rs`; the private test
is in the test module of `src/independence.rs`. The direct subset enumerations
also check independent domination for every five-vertex graph and domination
coefficients for every four-vertex graph, without using the crate recursion.

## Unresolved arithmetic survivor

| Location | Mutation | Reason it is not classified as equivalent |
|---|---|---|
| trees::spanning_tree_count:122:36 | inner `%` → `+` | Left associativity produces `a2 + p2 - a1 + p2`, congruent to the original, but the intermediate subtraction can underflow if `a1 >= p2` and `a2 < a1 - p2`; reachability by a graph is unproved. |

The CRT boundary test checks the complete-graph tree counts for K18, K27 and K28, crossing
both reconstruction moduli, but does not kill this survivor. The exceptional
range has only 30 possible first residues since `p1 - p2 = 30`; absence from
these tests is not a proof of equivalence. This is a concern about mutated code,
not a demonstrated defect in the original implementation.

An arithmetic witness exists within u128: with `q = p2 / 30`,
`x = (q + 2) * p2` has residues `a1 = p2 + 7`, `a2 = 0`.
The mutated subtraction underflows by 7. What remains is to construct an
accepted graph with such residues, or prove those residues unreachable.

## Equivalence arguments (29 original mutants)

One row below groups the three search-order changes at chromatic:118; every
other row describes one mutant. Congruence arguments use primes below 2^62,
so the changed unreduced operands and intermediate sums still fit their types.

| Location | Mutation | Checkable reason |
|---|---|---|
| chromatic::colourable:113 | occupied `|` → `^` | Colour classes are disjoint, so their union equals their XOR. |
| chromatic::colourable:118 | `!=` → `==`, `&` → `|`, `&` → `^` | These expressions only choose the next uncoloured vertex; all permitted colours are still searched. |
| chromatic::line_graph:168 | `+` → `*` | Starting at `i` also visits the current edge, whose self-edge is ignored by `Graph::with_edge`. |
| independence::independence_of:66 | `|` → `^` | A simple graph has no self-neighbour, so `bit(v)` and `N(v)` are disjoint. |
| independence::domination_terms:226:52 | `|` → `^` | XOR binds before union, so the expression is `covered | (bit(v) ^ N(v))`, and the latter operands are disjoint. |
| independence::independent_dominating:304 | `|` → `^` | A vertex and its neighbours are disjoint, so the closed neighbourhood is unchanged. |
| independence::independent_dominating:306:20 | `&` → `|` | Available vertices are undominated, making both tests nonzero at the selected vertex. |
| independence::independent_dominating:306:20 | `&` → `^` | The condition can only disable pruning, leaving the same exhaustive minimum. |
| matching::nu_on:168 | `/` → `*` | Increasing the matching upper bound only disables early termination. |
| matching::nu_on:171 | `<` → `<=` | Once the true upper bound is reached, extra candidates cannot improve it. |
| matching::nu_on:176 | `<` → `<=` | Searching the unmatched branch at the upper bound cannot improve the result. |
| metric::distance_stats:115 | `>` → `<` | Undirected distances are symmetric, so the other half has the same sum. |
| metric::distance_stats:115 | `>` → `>=` | The added diagonal distances are zero. |
| metric::triangle_count:299 | `+` → `*` | The extra candidate is `v`, which is absent from its own neighbour set. |
| metric::weighted_distances:425 | `<=` → `>` | The opposite half has equal distances and symmetric degree weights, and diagonal terms are zero. |
| trees::det_mod:69 | `%` → `+` | The extra multiple of the modulus is removed by the next `mul_mod`. |
| trees::det_mod:75 | `+` → `*` | Including the pivot row after copying it zeroes an already consumed row. |
| trees::spanning_tree_count:122:42 | `%` → `+` | The input to `mul_mod` changes by a multiple of `p2`. |
| trees::spanning_tree_count:122:59 | `%` → `+` | The modular inverse base changes by a multiple of `p2`. |
| trees::spanning_tree_count:125:33 | `%` → `+` | The first `mul_mod` operand changes by a multiple of `p3`. |
| trees::spanning_tree_count:125:42 | `%` → `+` | The second `mul_mod` operand changes by a multiple of `p3`. |
| trees::spanning_tree_count:126:45 | `%` → `+` | The input to `mul_mod` changes by a multiple of `p3`. |
| tutte::Multi::without:81 | `<` → `<=` | The additional assignment copies the last edge to itself before shortening. |
| tutte::Multi::contract_at:94 | `<` → `<=` | The extra iteration renames only the inactive slot at `len`. |
| tutte::is_bridge:144 | `>` → `>=` | `pop` returns `None` at zero and the explicit break exits the loop. |
| tutte::expand:304 | `<` → `<=` | The extra final update computes an unused zero term with numerator zero. |
| tutte::flow_polynomial:341 | `-` → `+` | Nullity changes by twice the vertex count and only its parity is used. |

## Timeout audit (all 54 supplied cases)

“Bound” describes a progress measure in the real algorithm, not an independent
watchdog. A mutated progress expression can invalidate that measure. No listed
loop has an independent iteration counter that forcibly stops it.

| Location and supplied multiplicity | Real bound | Risk after mutation |
|---|---|---|
| independence::independent_dominating:306 (4) | Recursion removes at least one available vertex, depth at most 32. | No loop or unbounded depth; disabling pruning can cause exponential work. |
| matching::polynomial_on:79,81 (3) | Each neighbour bit is cleared; each recursive set shrinks. | A broken loop guard or bit clear can repeat indefinitely. |
| matching::perfect_on:133 (2) | Each neighbour bit is cleared. | A broken bit clear can repeat indefinitely. |
| matching::nu_on:163,170,171,173 (5) | Each recursive set shrinks and each neighbour bit is cleared. | Changed base/loop guards or bit clear can defeat termination. |
| matching::maximum_matching:213,215,216,220,221,223,224,229,230 (19) | Each pass removes vertices or decreases target; neighbour bits clear. | A changed update or selection condition can leave target positive forever. |
| metric::distances:47,53,54 (6) | Each frontier bit clears and each layer visits new vertices. | A broken bit clear or seen update can repeat forever. |
| metric::component_count:90,91 (3) | Each component removes at least one remaining vertex. | A broken remaining-set update can repeat forever. |
| trees::pow_mod:30 (2) | Right shift reduces exponent to zero in at most 64 passes. | A changed guard can keep zero in the loop indefinitely. |
| tutte::Multi::contract_at:99 (1) | Index increments to length, at most 24. | A changed index update can fail to reach length. |
| tutte::pop:126,129 (3) | Stack pointer decreases at each pop, at most 32 entries. | Caller traversal can repeat if pop fails to decrease the pointer. |
| tutte::is_bridge:155,160 (2) | Seen bits prevent revisits; edge index increases to length. | A broken seen or index update can remove either bound. |
| tutte::find_bridge:167 (2) | Finite range of at most 24 edges. | Range mutations remain finite; called traversal can take more work. |
| tutte::strip_loops:174,180 (2) | Each pass decreases edge count or increases index. | A changed loop guard or index update can repeat forever. |

The timeout locations above with broken progress have no independent cap. They
are reported here without changing production code, as required by the row.

## Validation

- cargo-mutants 27.1.0, restricted to the reported survivor locations: 93 tested
  in 15 minutes, 58 caught, 29 missed, six timeouts.
- The 29 missed entries comprise 28 proved equivalents and the unresolved CRT
  entry. The equivalent larger matching bound timed out under the shorter
  automatic timeout, accounting for the remaining equivalent classification.
- A separate run of the two unmatched-branch mutants against the final test
  caught both (two tested in 85 seconds).
- The focused integration test file passed in 0.24 seconds; the private test
  also passed in the host and no_std test configurations.
- `tools/gate.sh` did not reach GATE GREEN: its first attempt failed because
  staticcheck's default cache was read-only. With `XDG_CACHE_HOME` and
  `GOLANGCI_LINT_CACHE` under `target/gate-cache`, it passed through Rust,
  no_std, C, WebAssembly, Python, Go, Perl, MATLAB and Excel checks, then failed
  XLL clang-tidy: `misc-include-cleaner` rejects `corecrt.h` in
  `excel-xll/src/xll.c:6` and `excel-xll/tests/harness.c:7`. Those files and
  lint configuration are outside this row's edit scope; neither was changed.
