Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| capi/src/lib.rs line 62 (build) col 25 | `<` to `<=` | A set bit with u == v returns an error on the line before, so the equal case never reaches the edge call. |
| capi/src/lib.rs line 62 (build) col 25 | `<` to `>` | Symmetry is checked first, so each pair is seen in both orders and `with_edge` stores the same undirected edge either way. |

Timeout list:

| Location | Mutation | Loop limit |
|---|---|---|
| capi/src/lib.rs line 177 (copy_text) | `-=` to `/=` | No limit stops the loop if `end` is not a char boundary and is 1 or more: `end / 1` does not change `end`. Every caller passes ASCII text, so the loop is not reached today. The code is not changed in this row. |
