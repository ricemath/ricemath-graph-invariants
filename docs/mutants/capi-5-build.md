Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:62`, `build` | `u < v` to `u <= v` | Set diagonal bits return an error before insertion, so `set` implies `u != v` at this comparison and both predicates select the same edges. |
| `capi/src/lib.rs:62`, `build` | `u < v` to `u > v` | Validation requires symmetric adjacency and `Graph::with_edge` joins both endpoints, so either triangle inserts exactly the same undirected edges. |

Neither survivor can be killed by an observable-behavior test. The new tests in
`capi/tests/mutants_5_build.rs` provide additional boundary evidence:

- Given every simple graph of orders zero through five, when rebuilt and passed
  through the exported characteristic-polynomial function, then its full topology
  and all output coefficients agree with the core graph and polynomial.
- Given a loop at every vertex of every order one through 32, when passed through
  that export, then status is exactly 257, kind is 1, name is `invalid_input`,
  output stays unchanged, and all detail fields, set bits and string padding agree.

## Timeout analysis

At `capi/src/lib.rs:177`, `copy_text`, changing `end -= 1` to `end /= 1`
leaves `end` unchanged. When truncation falls inside a UTF-8 character, its
`while !text.is_char_boundary(end)` loop has no iteration limit and never exits.
For example, copying `"aé"` into three bytes sets `end` to 2, inside `é`.
The real decrement reaches a character boundary in at most the initial `end`
iterations. Existing private-helper tests already exercise UTF-8 truncation,
zero capacity and the final nul. No production change is needed or made here.

## Validation

Validation results will be recorded after the mutation runs and project gate.
