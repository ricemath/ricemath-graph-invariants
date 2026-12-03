Previously uncaught: 38; killed by this row: 18; equivalent: 19; unresolved: 1.

Locations below use the supplied audit's production-source line numbers. Production
code is unchanged. The focused cargo-mutants run selects exactly these 38 mutations
and runs the library unit tests and `tests/mutants_1_trees_graph.rs`. The full
634-case command was interrupted after 19 outcomes (15 caught, four unviable),
because rebuilding all integration tests for every mutation exceeded the session
budget; full-campaign verification remains outstanding. The classifications below
concern the supplied 38 survivors.

The final focused run with cargo-mutants 27.1.0 completed all 38 cases in four
minutes: 18 caught, 20 missed, zero timeouts and zero unviable mutations. Every
missed mutation is listed below: 19 equivalent and one unresolved. All new
tests pass on the original code and each finishes in under five seconds.
`XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh` exits zero and
ends with `GATE GREEN`; the cache override avoids a read-only default Go lint cache.

## Distinguishable mutations

Each test passes on the original code; the focused mutation run checks its failure
on the changed code. Public tests are in `tests/mutants_1_trees_graph.rs`; private
tests are in the corresponding source module's `#[cfg(test)]` block.

| Location | Mutation | Observable difference and test |
|---|---|---|
| eigen.rs:62:28, rotate | `>` to `==` | `large_finite_theta_keeps_small_rotation` preserves a nonzero negative correction when squaring theta would overflow. |
| eigen.rs:93:37, sort | `>` to `>=` | `sorting_preserves_equal_signed_zero_order` observes the reversed zero sign bits. |
| graph.rs:416:19, with_edge | `&&` to `\|\|` | `edge_insertions_preserve_invalid_inputs` rejects a self-loop through graph equality. |
| graph.rs:416:24, with_edge | `<` to `<=` | `edge_insertions_preserve_invalid_inputs` checks an endpoint exactly at the order, including stored adjacency through equality. |
| graph.rs:416:33, with_edge | `&&` to `\|\|` | `edge_insertions_preserve_invalid_inputs` checks that invalid endpoints leave graph storage unchanged. |
| graph.rs:416:38, with_edge | `<` to `<=` | `edge_insertions_preserve_invalid_inputs` checks the second endpoint exactly at the order. |
| graph.rs:492:19, contract | `\|\|` to `&&` | `contraction_preserves_equal_and_invalid_labels` observes the order change when contracting a vertex with itself. |
| graph.rs:702:14, wheel | `<` to `<=` | `smallest_wheel_and_finite_edge_iteration` accepts the four-vertex wheel, which is K4. |
| poly.rs:64:20, IntPoly::from_coefficients | `>` to `>=` | `coefficient_capacity_is_inclusive` accepts all 33 coefficients. |
| poly.rs:246:15, TuttePoly::from_coefficients | `>` to `==` | `coefficient_capacity_is_inclusive` accepts degree 24 and rejects degree 25 as InvalidInput. |
| poly.rs:246:15, TuttePoly::from_coefficients | `>` to `>=` | `coefficient_capacity_is_inclusive` accepts x degree 24. |
| poly.rs:246:33, TuttePoly::from_coefficients | `\|\|` to `&&` | `coefficient_capacity_is_inclusive` rejects an excessive x degree with matching coefficient length. |
| poly.rs:246:39, TuttePoly::from_coefficients | `>` to `==` | `coefficient_capacity_is_inclusive` accepts degree 24 and rejects an excessive y degree. |
| poly.rs:246:39, TuttePoly::from_coefficients | `>` to `>=` | `coefficient_capacity_is_inclusive` accepts y degree 24. |
| trees.rs:29:19, pow_mod | `%` to `+` | `zero_exponent_and_small_prime_pivoting` checks that a zero exponent returns one. |
| trees.rs:69:22, det_mod | `-` to `+` | `zero_exponent_and_small_prime_pivoting` checks path determinants modulo small primes where pivot swaps change the sign. |
| trees.rs:69:22, det_mod | `-` to `/` | `zero_exponent_and_small_prime_pivoting` checks the nine trees of two joined triangles modulo seven after a pivot swap. |
| trees.rs:69:29, det_mod | `%` to `/` | `zero_exponent_and_small_prime_pivoting` catches a pivot swap incorrectly zeroing the determinant. |

## Equivalent mutations

Equivalence here concerns valid graphs and the observable result of the helper or
public function; unused scratch-array cells are not outputs.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| eigen.rs:62:28, rotate | `>` to `>=` | At equality theta is the signed power of two 1/epsilon, and both branches round to the same reciprocal power of two. |
| graph.rs:455:31, without_vertex | `\|` to `^` | The low bits below v and the shifted high bits at or above v have disjoint support. |
| graph.rs:496:41, contract | `\|` to `^` | A shared neighbor omitted by XOR is already adjacent to the retained vertex in the copied graph. |
| graph.rs:831:69, Edges::next | `+` to `*` | Changing u+1 to u includes only the self bit, which is absent from every simple graph. |
| metric.rs:115:18, distance_stats | `>` to `<` | Undirected distances are symmetric, so summing the opposite triangle gives the same sum. |
| metric.rs:115:18, distance_stats | `>` to `>=` | Every added diagonal distance is zero. |
| metric.rs:299:80, triangle_count | `+` to `*` | Including bit v adds nothing because N(v) excludes v. |
| trees.rs:69:29, det_mod | `%` to `+` | The stored determinant changes by a multiple of p, and the next mul_mod reduces it before any return. |
| trees.rs:75:48, det_mod | `+` to `*` | Changing `skip(c + 1)` to `skip(c * 1)` also eliminates the current pivot row after its values and determinant factor were copied, and that row is never read again. |
| trees.rs:122:42, spanning_tree_count | `%` to `+` | mul_mod immediately reduces the congruent first argument modulo p2. |
| trees.rs:122:59, spanning_tree_count | `%` to `+` | inv_mod reduces the congruent base through modular multiplication for its positive exponent. |
| trees.rs:125:33, spanning_tree_count | `%` to `+` | mul_mod reduces p1+p3 to the same residue as p1%p3. |
| trees.rs:125:42, spanning_tree_count | `%` to `+` | mul_mod reduces p2+p3 to the same residue as p2%p3. |
| trees.rs:126:45, spanning_tree_count | `%` to `+` | mul_mod immediately reduces the congruent first argument modulo p3. |
| tutte.rs:81:16, Multi::without | `<` to `<=` | At equality the extra assignment copies the last edge onto itself before shortening the length. |
| tutte.rs:94:17, Multi::contract_at | `<` to `<=` | The extra iteration renames only the inactive cell at out.len, which active-edge readers never inspect. |
| tutte.rs:144:14, is_bridge | `>` to `>=` | When sp is zero, pop returns None and the explicit break exits without changing the visited set. |
| tutte.rs:304:14, expand | `<` to `<=` | The final extra update multiplies by zero and discards the resulting term after the loop. |
| tutte.rs:341:64, flow_polynomial | `-` to `+` | The exponent changes by twice the vertex count, preserving its parity within the bounded graph sizes. |

## Unresolved survivor

| Location | Mutation | Remaining question |
|---|---|---|
| trees.rs:122:36, spanning_tree_count | `%` to `+` | The generated expression is `(a2 + p2 - a1 + p2) % p2`, which is congruent to the original when its intermediate subtraction does not underflow; equivalence still requires ruling out valid graphs with `a1 > a2 + p2`. |

`large_complete_graph_tree_counts_fit_u128` verifies the exact Cayley counts
for K27 and K28, including reversed residue order, but does not distinguish
this survivor. No valid graph exhibiting the possible underflow is known here;
the earlier unconditional equivalence claim is therefore withdrawn.
For example, the integer `p2 * ((1 + 17*p1) / 30)` fits `u128` and has residues
`a1 = p1 - 1`, `a2 = 0`, making the mutated intermediate subtraction underflow;
this integer has not been established as the spanning-tree count of a valid graph.

## Helper limitation found during validation

`trees.rs:53`, `det_mod`: diagonal degrees are stored without reduction modulo
`p`, so a degree divisible by `p` can be selected as a nonzero pivot even though
it is zero in the field; K4 modulo three returns zero instead of `16 % 3 = 1`.
The public function always uses primes above every possible vertex degree, so
this example does not expose an incorrect public result. Production code is
unchanged; the new pivot test uses moduli larger than all graph degrees.

## Timeout audit

None of the affected progress loops has an independent iteration cap. The bounds
in normal code depend on progress that these mutations can remove. A finite
range in find_bridge does not bound its caller reduce's repeated contractions.
Overflow panics in debug builds are not iteration limits.

| Location | Mutation | Independent limit and termination analysis |
|---|---|---|
| graph.rs:826, Edges::next | return Some([0; 2]) | No; the iterator never returns None, so a consumer can run forever. |
| graph.rs:826, Edges::next | return Some([1; 2]) | No; the iterator never returns None. |
| graph.rs:827 | `+=` to `*=` | No; u can remain zero while the empty-row search repeats. |
| graph.rs:834 | `&=` to `\|=` | No; rest need never lose a bit. |
| graph.rs:834 | `-` to `+` | No; rest can retain its lowest set bit. |
| graph.rs:834 | `-` to `/` | No; rest can remain one. |
| metric.rs:47, distances | `&=` to `\|=` | No; the inner frontier loop can retain all its bits. |
| metric.rs:47, distances | `-` to `+` | No; the inner frontier loop can retain its lowest bit. |
| metric.rs:47, distances | `-` to `/` | No; the inner frontier loop can remain at one. |
| metric.rs:53, distances | `&` to `^` | No; the outer frontier can revisit seen vertices. |
| metric.rs:53, distances | `&` to `\|` | No; the outer frontier can include seen vertices indefinitely. |
| metric.rs:54, distances | `\|=` to `&=` | No; seen loses the monotone growth needed to exclude visited vertices. |
| metric.rs:90, component_count | `!=` to `==` | No; reachable vertices remain in remaining. |
| metric.rs:91, component_count | `&=` to `\|=` | No; remaining does not shrink. |
| metric.rs:91, component_count | delete `!` | No; remaining can retain the source bit forever. |
| trees.rs:30, pow_mod | `>` to `>=` | No; unsigned e remains zero after every right shift. |
| tutte.rs:99, Multi::contract_at | `+=` to `*=` | No; i remains zero for nonempty active storage. |
| tutte.rs:126, pop | return Some(0) | No; callers depending on a decreased stack pointer can repeat forever. |
| tutte.rs:126, pop | return Some(1) | No; callers depending on a decreased stack pointer can repeat forever. |
| tutte.rs:129, pop | `-=` to `/=` | No; dividing sp by one never drains the stack. |
| tutte.rs:155, is_bridge | `\|=` to `&=` | No; revisits can continually replenish the stack. |
| tutte.rs:160, is_bridge | `+=` to `*=` | No; i remains zero in the edge scan. |
| tutte.rs:167, find_bridge | return Some(0) | No; reduce can keep contracting an empty graph of length zero. |
| tutte.rs:167, find_bridge | return Some(1) | No; reduce can keep contracting an empty graph of length zero. |
| tutte.rs:174, strip_loops | `<` to `==` | No; on empty storage the inactive zero edge is repeatedly treated as a loop. |
| tutte.rs:180, strip_loops | `+=` to `*=` | No; the scan remains at index zero on a non-loop edge. |

No production correction is included. All unbounded-loop locations above require
separate owner-authorized work if defensive iteration limits are desired.
