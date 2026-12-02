# WebAssembly module and JavaScript wrapper

`wasm/` provides a plain C ABI over the C library for all graph constructors and 27 functions.
The module has no imports and needs no wasm-bindgen, wasm-pack or npm package.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports for the graph constructors and all 27 functions | done |
| 2 | JavaScript wrapper wasm/js/ with types | planned |
| 3 | Gate step: build, types check, fixture replay under Node with equal words | planned |
| 4 | Document, Node example, README | planned |

## Module ABI

Exports below use the prefix `rm_graphinv_wasm_`; addresses and lengths are u32, and status codes are i32.
One instance has one argument buffer, result buffer and last-call detail per thread; a panic is a trap.

| Export | Arguments | Returns |
|---|---|---|
| `args` | `count: u32` | Address of count zeroed u32 words |
| `call` | `function: u32` | C status, using f64 spectra |
| `call_f32` | `function: u32` | C status, using f32 spectra |
| `result_ptr`, `result_len` | none | Result address, length in u64 words |
| `detail_ptr` | none | Address of the 208-byte last-call detail |
| `function_count` | none | 38 |
| `function_name` | `function: u32` | Static nul-terminated name; zero above 37 |
| `kind_name` | `code: i32` | Static nul-terminated error-kind name |
| `version` | none | Static nul-terminated core version |

Call `args(count)`, write the u32 argument words into exported `memory`, then call `call(number)` or `call_f32(number)`.
On success read `result_len()` u64 words at `result_ptr()`; on error results are empty and `detail_ptr()` describes the fault.
Resizing arguments can invalidate their address; another call can invalidate results. Recreate JavaScript memory views after memory growth.
All words are little-endian; use BigInt for exact u64 words. Strings are static and must never be freed.

Arguments: 0–6 take one size (6 takes the hypercube dimension), 7–8 two sizes, 9 none, 10 takes `n, edge_count` then `2 * edge_count` endpoints (at most 496 pairs).
A graph is 33 u32 words: `n, adjacency[0..32]`; it is passed unchanged to C for validation.
Calls 11–14 take a graph followed by `out_len`; 15–32 take a graph; 33–37 take `n`.
Results: graphs are the same 33 words widened to u64; spectra contain count f64 bit patterns (f32 results first convert exactly to f64).
Polynomials contain `degree`, then `lo, hi` for coefficients 0 through degree; hi contains the signed i64 two's-complement bits.
Tutte results contain `x_degree, y_degree`, then coefficients of x^i y^j with i outer and j inner, through both degrees; C's stride of 25 is removed.
Sizes and u64 counts return one word; u128 counts return `lo, hi`. Exact integers never pass through f64.

C codes and details pass through unchanged: status is kind + 256 * (position + 1) for a named C argument, or kind alone.
Kinds are 0 success, 1 invalid_input, 2 no_value, 3 null_pointer, 4 panic, 5 unknown_error.
Malformed calls return 100 (`bad_call`): unknown number, wrong word count, f32 outside 11–14, or over 496 pairs; detail has code 100, empty field, and fault text in reason.
The [C detail layout](c-api.md#status-and-caller-owned-error-detail) is 208 bytes: code i32 at 0, set u32 at 4, expected/found/index u64 at 8/16/24, expected_value/found_value f64 at 32/40, field char[32] at 48, reason char[128] at 80.
Detail is completely zero after success; strings are nul-terminated UTF-8, and numeric fields are valid only under their set bits (1, 2, 4, 8, 16 respectively).

| Number | Function | Number | Function |
|---:|---|---:|---|
| 0 | `graph_empty` | 19 | `independence_polynomial` |
| 1 | `graph_path` | 20 | `clique_polynomial` |
| 2 | `graph_cycle` | 21 | `tutte_polynomial` |
| 3 | `graph_complete` | 22 | `chromatic_number` |
| 4 | `graph_star` | 23 | `independence_number` |
| 5 | `graph_wheel` | 24 | `clique_number` |
| 6 | `graph_hypercube` | 25 | `component_count` |
| 7 | `graph_complete_bipartite` | 26 | `diameter` |
| 8 | `graph_grid` | 27 | `radius` |
| 9 | `graph_petersen` | 28 | `girth` |
| 10 | `graph_from_edges` | 29 | `triangle_count` |
| 11 | `adjacency_spectrum` | 30 | `wiener_index` |
| 12 | `laplacian_spectrum` | 31 | `perfect_matching_count` |
| 13 | `signless_laplacian_spectrum` | 32 | `spanning_tree_count` |
| 14 | `normalized_laplacian_spectrum` | 33 | `labeled_graph_count` |
| 15 | `characteristic_polynomial` | 34 | `connected_labeled_graph_count` |
| 16 | `laplacian_characteristic_polynomial` | 35 | `labeled_tree_count` |
| 17 | `chromatic_polynomial` | 36 | `unlabeled_graph_count` |
| 18 | `matching_polynomial` | 37 | `unlabeled_tree_count` |
