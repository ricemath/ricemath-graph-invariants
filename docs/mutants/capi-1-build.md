Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2 (the copy_text TIMEOUT mutant is covered apart, see below).

| Location | Mutation | Why equal |
| --- | --- | --- |
| capi/src/lib.rs `build`, `if set && u < v` | `<` to `<=` | A set bit with `u == v` already returns an error in the line above, so `u == v` never reaches the test. |
| capi/src/lib.rs `build`, `if set && u < v` | `<` to `>` | `Graph::with_edge` and `join` set both bits of the edge, and a valid input is symmetric, so adding the edge from the pair (v, u) gives the same graph. |

## TIMEOUT

`copy_text`, `end -= 1` to `/= 1`: the loop `while !text.is_char_boundary(end)` has no limit once the line stops lowering `end`. With the real code `end` falls by one each pass and stops at 0, which is always a boundary. With `/=` the value never changes, so the loop runs for ever when the cut falls inside a multibyte character. No code change is made in this row. The test `copy_text_cuts_at_a_char_boundary_with_final_nul` in `capi/src/lib.rs` cuts inside a multibyte character, so the mutant hangs and is reported as a timeout (caught).
