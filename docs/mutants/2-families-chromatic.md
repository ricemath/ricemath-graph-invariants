Mutants not caught before this row: 4; killed by this row: 1; listed as equivalent: 3 (the gcd TIMEOUT mutant is counted apart, see below).

| Location | Mutation | Why it is equal to the real code |
|---|---|---|
| src/families.rs `labeled_tree_count` (`n < 2`) | `<` to `<=` | For n = 2 the general branch gives 2^(2-2) = 1, the same as the early return. |
| src/families.rs `unlabeled_tree_count` (`n < 3`) | `<` to `<=` | For n = 3 the general branch gives r(3) - (r(1)r(2) + r(2)r(1))/2 = 2 - 1 = 1, the same as the early return, and `check_n` runs before both. |
| src/independence.rs `independence_of` (`bit(v) \| g.neighbors(v)`) | `\|` to `^` | A simple graph has no loop, so `neighbors(v)` never contains bit `v` and `\|` and `^` give the same mask. |

Killed: src/chromatic.rs `is_complete` replaced with `false`. The polynomial stays equal (deletion and contraction give the same result, only slower), so the kill is the unit test in the `#[cfg(test)]` module of `src/chromatic.rs`, which checks `is_complete` directly on complete, one-vertex, empty, path and cycle graphs.

## TIMEOUT

src/families.rs `gcd` (`a % b` to `a / b`): the loop `while b != 0` has no iteration limit. With the mutation, `gcd(1, 1)` gives t = 1, a = 1, b = 1 for ever, so the changed line can run with no limit. The code is not changed in this row. The mutant is caught by timeout wherever `gcd` is called with equal cycle lengths (`unlabeled_graph_count`).
