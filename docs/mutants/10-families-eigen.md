Not caught before this row: 4; killed by this row: 0; equivalent: 4.

Scope: `src/families.rs`, `src/eigen.rs`, `src/matching.rs`. Lines are those of the current
source; they match the lines of the packet except `nu_on` (the packet says 195, the function
starts at line 194). The same 4 survivors were found by row 6 and are listed there as
equivalent (`docs/mutants/6-matching-families.md`); this row checked each reason again in the
current code. No test can kill an equivalent mutant, so this row adds no test file.

## Equivalent

| Location | Mutation | Reason (code fact) |
| --- | --- | --- |
| `src/eigen.rs:62`, `rotate` | `>` to `>=` | Only `abs(theta) = 1/epsilon` (`2^52` in `f64`, `2^23` in `f32`) changes branch; there `theta * theta + 1` rounds to `theta * theta`, its square root is `abs(theta)`, so the other branch gives `sign / (2 abs(theta))`, which is `0.5 / theta` bit for bit (all values are powers of two). |
| `src/families.rs:240`, `labeled_tree_count` | `<` to `<=` | Only `n = 2` changes branch, and there `base.checked_pow(n - 2)` is `2^0 = 1`, the same value as the shortcut `Ok(1)`. |
| `src/families.rs:435`, `unlabeled_tree_count` | `<` to `<=` | Only `n = 3` changes branch, and the rooted counts `r_1 = 1, r_2 = 1, r_3 = 2` give `pairs = 1*1 + 1*1 = 2` (odd `n`, no subtraction) and `r_3 - pairs / 2 = 1`, the same value as the shortcut `Ok(1)`. |
| `src/matching.rs:208`, `nu_on` | `<` to `<=` | When `best == bound` the extra call `nu_on(g, rest)` returns at most `floor((|set| - 1) / 2) <= bound`, so `best.max(..)` keeps `best`; only the run time grows (row 6 measured 0.78 s on K_32 by hand), which no stable time limit in a 5 s test can separate. |

## Timeout review

The packet lists 31 mutants whose test run took more than 120 seconds. No loop among them
has an iteration counter. The real loops stop because each iteration clears one bit of a
`u32` set (at most 32 iterations per loop, recursion depth at most 32) or because the `gcd`
remainder decreases. `bit(32)` is 0 and `lowest(0)` is 32, so a mutant that keeps an empty
set in a loop does not panic and repeats forever. The only fixed limit in the three files is
`MAX_SWEEPS = 64` in `src/eigen.rs` (the Jacobi sweep loop), and no timeout mutant is there.

| Location (current) | Mutation | Iteration limit that stops it |
| --- | --- | --- |
| `src/families.rs:80`, `gcd` | `%` to `/` | None: `(a, b) = (1, 1)` maps to `(1, 1)` forever. |
| `src/matching.rs:90`, `polynomial_on` | `!=` to `==` | None: with `neighbors == 0` the body keeps `neighbors` at 0 and loops forever. |
| `src/matching.rs:92`, `polynomial_on` | `&=` to `\|=`; delete `!` | None: `neighbors` never becomes 0. |
| `src/matching.rs:155`, `perfect_on` | `&=` to `\|=`; delete `!` | None: `neighbors` never becomes 0. |
| `src/matching.rs:194`, `nu_on` | body replaced with `1` | None in `maximum_matching` (line 255): `nu_on(g, rest) == 1` holds for ever, so `set` reaches 0 and the outer loop never ends. |
| `src/matching.rs:199`, `nu_on` | `&` to `^` | None: `set ^ !bit(v)` keeps `v` and adds every bit outside `set`, so the set of the recursive call does not shrink and the recursion does not end. |
| `src/matching.rs:202`, `nu_on` | `&` to `\|` | Loop bounded (bits are cleared, depth at most 32), but vertices outside `set` are branched on, so the run time is exponential with a large base. |
| `src/matching.rs:203`, `nu_on` | `&&` to `\|\|` | None: with `neighbors == 0` and `best < bound` the body repeats with the same values forever. |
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

A changed line can make these loops endless: `gcd` (`src/families.rs:80`), the `neighbors`
loops of `polynomial_on` (`src/matching.rs:90`), `perfect_on` (`src/matching.rs:153`) and
`nu_on` (`src/matching.rs:203`), and the outer `while target > 0` loop of `maximum_matching`
(`src/matching.rs:255`). The real code is correct and terminates; this tests-only row
changes no source line.

## Validation

`cargo mutants` 27.1.0 ran the command of work step 1 with `--timeout 20` added (so that the
31 slow mutants end within the session) on the head of this row: 347 mutants tested, 305
caught, 4 missed, 31 timeouts, 7 unviable. The 4 missed mutants are the 4 rows of the
"Equivalent" table and the 31 timeouts are the mutations of the "Timeout review" table.
This row changes no line of `src/` and adds no test, so the scan of work step 7 has the same result.
