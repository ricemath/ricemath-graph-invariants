Not caught before this row: 6; killed by this row: 2; equivalent: 4.

Lines are those of the current source; the packet lists older line numbers for the same
functions and operators. Tests: `tests/mutants_6_matching_families.rs`.

## Killed

| Location | Mutation | Test that kills it |
| --- | --- | --- |
| `src/matching.rs:200`, `nu_on` | `/` to `*` | `matching_number_of_complete_graph_32_stops_at_the_bound` (and the K_31 and `maximum_matching` tests): the bound becomes `2 |set|`, which is never reached, so the search on K_32 visits every matching and does not stop within 3 s. |
| `src/matching.rs:203`, `nu_on` | `<` to `<=` | Same tests: `best <= bound` is always true, so the loop tries every neighbor at each level and the K_32 search does not stop within 3 s. |

Both kills were checked by hand: each mutant applied alone made 3 of the 4 tests fail at
the 3 s limit; the real code passes all 4 in under 0.01 s.

## Equivalent

| Location | Mutation | Reason (code fact) |
| --- | --- | --- |
| `src/eigen.rs:62`, `rotate` | `>` to `>=` | Only `abs(theta) = 1/epsilon` (a power of two) changes branch; there `theta * theta + 1` rounds to `theta * theta`, its square root is `abs(theta)`, so both branches give `t = sign(theta) / (2 abs(theta))` bit for bit in `f32` and `f64`. |
| `src/families.rs:240`, `labeled_tree_count` | `<` to `<=` | Only `n = 2` changes branch, and the checked power gives `2^0 = 1`, the same value as the shortcut. |
| `src/families.rs:435`, `unlabeled_tree_count` | `<` to `<=` | Only `n = 3` changes branch, and the rooted counts `r_1 = 1, r_2 = 1, r_3 = 2` give `2 - (1 + 1) / 2 = 1`, the same value as the shortcut. |
| `src/matching.rs:208`, `nu_on` | `<` to `<=` | When `best == bound` the extra call `nu_on(g, rest)` returns at most `floor((|set| - 1) / 2) <= bound`, so `best.max(..)` does not change; only the run time grows (about a Fibonacci number of calls, 0.78 s on K_32, measured by hand), which no stable time limit can separate. |

## Timeout review

No loop in `src/matching.rs` or `gcd` has an iteration counter. The real loops stop
because each iteration clears a bit of a `u32` set (at most 32 iterations per loop, and
the recursion depth is at most 32) or because `gcd` remainders decrease. `bit(32)` is 0
and `lowest(0)` is 32, so a mutant that keeps an empty set in a loop does not panic and
repeats forever. The only fixed limit in the three files is `MAX_SWEEPS = 64` in
`src/eigen.rs`, and no timeout mutant is there.

| Location (current) | Mutation | Iteration limit |
| --- | --- | --- |
| `src/families.rs:80`, `gcd` | `%` to `/` | None: `(a, b) = (1, 1)` maps to `(1, 1)` forever. |
| `src/matching.rs:90`, `polynomial_on` | `!=` to `==` | None: with `neighbors == 0` the body keeps `neighbors` at 0 and loops forever. |
| `src/matching.rs:92`, `polynomial_on` | `&=` to `\|=`; delete `!` | None: `neighbors` never becomes 0. |
| `src/matching.rs:155`, `perfect_on` | `&=` to `\|=`; delete `!` | None: `neighbors` never becomes 0. |
| `src/matching.rs:194`, `nu_on` | body replaced with `1` | None in `maximum_matching` (line 255): `nu_on(rest) == 1` holds for ever, so `set` reaches 0 and the outer loop never ends. |
| `src/matching.rs:202`, `nu_on` | `&` to `\|` | Loop bounded (bits are cleared, depth at most 32), but vertices outside `set` are branched on, so the run time is exponential with a large base. |
| `src/matching.rs:203`, `nu_on` | `&&` to `\|\|` | None: with `neighbors == 0` and `1 + nu_on(rest) < bound` the body repeats with the same values forever. |
| `src/matching.rs:205`, `nu_on` | `&=` to `\|=`; delete `!` | None: `neighbors` never becomes 0; only `best == bound` stops the loop. |
| `src/matching.rs:255`, `maximum_matching` | `>` to `==`; `>` to `>=` | None: with `target == 0` the loop keeps `set = 0` and `target = 0` forever. |
| `src/matching.rs:257`, `maximum_matching` | `&` to `^`; `&` to `\|`; delete `!` | None: `set` no longer shrinks, so the outer loop can repeat forever. |
| `src/matching.rs:258`, `maximum_matching` | `==` to `!=` | None: the wrong branch can empty `set` while `target > 0`, then repeat forever. |
| `src/matching.rs:262`, `maximum_matching` | `&` to `^` | None: when no listed neighbor reaches `target`, the outer loop repeats with the same `set`. |
| `src/matching.rs:263`, `maximum_matching` | `!=` to `==` | None: the inner loop is skipped and the outer loop repeats with the same `set` and `target`. |
| `src/matching.rs:265`, `maximum_matching` | delete `!` | None: `neighbors` stays `bit(u)`; only `break` stops the inner loop. |
| `src/matching.rs:266`, `maximum_matching` | `+` to `*`; `+` to `-`; `&` to `^`; `&` to `\|`; delete `!`; `==` to `!=` | None: when no neighbor passes the changed test, the outer loop repeats with the same `set` and `target`. |
| `src/matching.rs:271`, `maximum_matching` | `-=` to `+=`; `-=` to `/=` | None: `target` never reaches 0. |
| `src/matching.rs:272`, `maximum_matching` | `&` to `\|`; delete `!` | None: `set` does not shrink, so the outer loop can repeat forever. |

These are loops that a changed line can make endless. The real code is correct and
terminates; no source change is made in this tests-only row.

## Validation

`cargo mutants` (27.1.0 is installed) needed an approval that this session could not get,
so the scan of work step 1 and step 7 was not run. Each of the 3 `nu_on` survivors was
instead applied by hand, the new tests were run, and the change was undone; `src/` has no
diff against the base.
