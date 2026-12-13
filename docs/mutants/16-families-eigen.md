Not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

| Location | Mutation | Reason |
|---|---|---|
| src/eigen.rs line 62 (rotate) | `>` to `>=` | At `|theta| == 1/EPSILON`, `theta*theta+1` rounds to `theta*theta`, so `sign/(|theta|+sqrt(..))` equals `HALF/theta` to the bit. |
| src/families.rs line 240 (labeled_tree_count) | `<` to `<=` | For n = 2 the formula gives `2^0 = 1`, the same as the early return. |
| src/families.rs line 435 (unlabeled_tree_count) | `<` to `<=` | For n = 3 the formula gives 1 (checked by test), the same as the early return. |

TIMEOUT: src/families.rs line 80 (gcd), `%` to `/`. The `while b != 0` loop has no iteration limit: with a = b = 1 the mutant sets t = 1 and loops forever. The real code stops because `a % b < b`. Not changed in this row.
