Not caught before this row: 4; killed by this row: 1; equivalent: 3.

Scope: `src/families.rs`, `src/eigen.rs`, `src/matching.rs`. Rows 6 and 10 listed all 4 as
equivalent. This row finds that the `nu_on` mutant is not, because its extra search can be
made too long to finish.

## Killed

| Location | Mutation | Test in `tests/mutants_12_families_eigen.rs` |
| --- | --- | --- |
| `src/matching.rs:208`, `nu_on` | `<` to `<=` | `matching_number_stops_when_the_bound_is_reached`: the changed code searches the matchings of `K_29` for a bound that cannot be reached and misses the 4 s limit. |

## Equivalent

| Location | Mutation | Reason (code fact) |
| --- | --- | --- |
| `src/eigen.rs:62`, `rotate` | `>` to `>=` | Only `abs(theta) = 1/epsilon` changes branch, and there `theta * theta + 1` rounds to `theta * theta`, so both branches give `0.5 / theta` bit for bit in `f32` and `f64` (the sealed `Float` types). |
| `src/families.rs:240`, `labeled_tree_count` | `<` to `<=` | Only `n = 2` changes branch, and there `base.checked_pow(n - 2)` is 1, the value of the shortcut. |
| `src/families.rs:435`, `unlabeled_tree_count` | `<` to `<=` | Only `n = 3` changes branch, and there the rooted counts 1, 1, 2 give `2 - 2 / 2 = 1`, the value of the shortcut. |

## Timeout review

No loop in this table has an iteration counter. The real loops stop because each iteration
clears one bit of a `u32` set, or because the `gcd` remainder decreases. The only fixed limit
in the three files is `MAX_SWEEPS = 64` in `src/eigen.rs`, and no timeout mutant is there.

| Location | Mutation | Iteration limit that stops it |
| --- | --- | --- |
| `src/families.rs:80`, `gcd` | `%` to `/` | None: `(a, b) = (1, 1)` maps to itself. |
| `src/matching.rs:90`, `polynomial_on` | `!=` to `==` | None: with `neighbors == 0` the body keeps it at 0. |
| `src/matching.rs:92`, `polynomial_on` | `&=` to `\|=`; delete `!` | None: `neighbors` never becomes 0. |
| `src/matching.rs:155`, `perfect_on` | `&=` to `\|=`; delete `!` | None: `neighbors` never becomes 0. |
| `src/matching.rs:195`, `nu_on` | body replaced with `1` | None: in `maximum_matching`, `set` can reach 0 while `target` stays above 0. |
| `src/matching.rs:199`, `nu_on` | `&` to `^` | None: the set of the recursive call keeps `v`, so the recursion has no depth limit. |
| `src/matching.rs:202`, `nu_on` | `&` to `\|` | Ends (each set is smaller than the last, depth at most 32), but the extra branches make the run time very long. |
| `src/matching.rs:203`, `nu_on` | `&&` to `\|\|` | None: with `neighbors == 0` and `best < bound` the body repeats. |
| `src/matching.rs:205`, `nu_on` | `&=` to `\|=`; delete `!` | None: `neighbors` never becomes 0; only `best == bound` stops the loop. |
| `src/matching.rs:255`, `maximum_matching` | `>` to `==`; `>` to `>=` | None: with `target == 0` the loop keeps `set = 0`. |
| `src/matching.rs:257`, `maximum_matching` | `&` to `^`; `&` to `\|`; delete `!` | None: `set` no longer shrinks. |
| `src/matching.rs:258`, `maximum_matching` | `==` to `!=` | None: `set` can be emptied while `target > 0`. |
| `src/matching.rs:262`, `maximum_matching` | `&` to `^` | None: if no neighbor reaches `target`, the outer loop repeats with the same `set`. |
| `src/matching.rs:263`, `maximum_matching` | `!=` to `==` | None: the inner loop is skipped and the outer loop repeats. |
| `src/matching.rs:265`, `maximum_matching` | delete `!` | None: `neighbors` stays `bit(u)`; only `break` stops the inner loop. |
| `src/matching.rs:266`, `maximum_matching` | `+` to `*`; `+` to `-`; `&` to `^`; `&` to `\|`; delete `!`; `==` to `!=` | None: if no neighbor passes the changed test, the outer loop repeats. |
| `src/matching.rs:271`, `maximum_matching` | `-=` to `+=`; `-=` to `/=` | None: `target` never reaches 0. |
| `src/matching.rs:272`, `maximum_matching` | `&` to `\|`; delete `!` | None: `set` does not shrink. |

## Validation

`cargo mutants` was not run for this row: the session did not permit the command. Each of
the 4 listed mutants was applied by hand. `src/matching.rs:208` fails the new test, which
passes on the real code. The other 3, applied together, pass `cargo test`. The timeout table
comes from reading the code; it was not measured again.
