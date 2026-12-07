Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:62`, `build` | `u < v` to `u <= v` | A set diagonal bit (`u == v`) returns `InvalidInput` from the check on line 57 before line 62 runs, so the added equality case never inserts an edge. |
| `capi/src/lib.rs:62`, `build` | `u < v` to `u > v` | Line 57 accepts a set bit only when the reverse bit is also set, and `Graph::with_edge` calls `join`, which sets both `adj[u]` and `adj[v]` (`src/graph.rs`), so the lower triangle inserts the same undirected edges as the upper triangle. |

Neither comparison change has an effect that a C caller or a Rust caller of
`build` can see. For malformed adjacency, validation visits the cells in the same
order and returns the same error; the partly built graph is local and dropped.

The tests in `capi/tests/mutants_8_build.rs` give boundary evidence for both
readings of the comparison:

- `every_graph_on_five_vertices_round_trips_through_build`: Given all 1024
  simple graphs on five vertices, when `build` runs, then its result equals the
  core graph built with `Graph::with_edge`, `graph_of` gives back the same
  adjacency, and the edge count is the input count.
- `edges_at_the_top_vertex_of_order_32_round_trip`: Given order 32 with every
  edge to vertex 31 and the edge {29, 30}, when `build` runs, then the result
  equals the core graph and has 32 edges.
- `one_sided_and_diagonal_bits_are_rejected_in_both_triangles`: Given one bit
  without its reverse in the upper or lower triangle, or a diagonal bit, when
  `build` runs, then it returns `InvalidInput` named `g`.

## Timeout analysis

At `capi/src/lib.rs:177`, `copy_text`, the change of `end -= 1` to `end /= 1`
keeps the index unchanged. When the truncation point is inside a UTF-8
character, `while !text.is_char_boundary(end)` then has no limit and does not
stop. For example, a copy of `"aé"` into three bytes starts at byte 2, inside
`é`. The real loop decreases `end` by one each time, so it stops after at most
`end` iterations, because index 0 is always a character boundary. This row
does not change production code.

## Validation

Command (with `nice -n 10` and `--jobserver-tasks 2` to share the machine):

```sh
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-graph-invariants-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-8
```

The run tested 69 mutants in 13 minutes: 55 caught, 8 unviable, 2 missed and
4 timeouts. The only MISSED entries were `capi/src/lib.rs:62:25`, `<` to `>`
and `<` to `<=`, both listed above. The timeouts were `capi/src/lib.rs:177:13`
(`-=` to `/=` in `copy_text`, analysed above) and three replacements of the
`finish` return value with 0, 1 and -1 at `capi/src/lib.rs:191:5`. Those three
had the automatic 20 second test limit and printed no test output, because the
machine was under load. A second run with `--re finish --timeout 120` reported
all of them as caught, so they are not loops with no limit. The new tests run in
less than 0.01 seconds. No production source or existing test changed.
