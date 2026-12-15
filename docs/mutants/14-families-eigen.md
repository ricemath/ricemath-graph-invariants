Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

| Location | Mutation | Reason |
|---|---|---|
| src/eigen.rs `rotate`, `theta.abs() > 1/EPS` | `>` to `>=` | At theta exactly 1/EPS both branches give t = 1/(2 theta), because theta*theta + 1 rounds to theta*theta, so the results are bit-equal. |
| src/families.rs `labeled_tree_count`, `n < 2` | `<` to `<=` | For n = 2 the general path computes 2^0 = 1, the same value as the early return. |
| src/families.rs `unlabeled_tree_count`, `n < 3` | `<` to `<=` | For n = 3 the general path gives r(3) - (r(1)r(2)+r(2)r(1))/2 = 2 - 1 = 1, the same as the early return. |

## TIMEOUT

`src/families.rs` `gcd`, `%` to `/`: the `while b != 0` loop has no iteration limit. With a = b = 1 it gives t = 1, a = 1, b = 1 forever, so the mutant can loop with no limit. The code is not changed in this row. The mutant is caught in effect (the test run times out); `tests/mutants_14_families_eigen.rs` only adds boundary checks.
