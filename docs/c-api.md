# C library

`capi/` is a thin C layer over the Rust crate. It has no formulas of its own:
results are the Rust results, and spectra have the same bits at each precision.
The library is not published. Its generated header is
[`capi/include/ricemath_graphinv.h`](../capi/include/ricemath_graphinv.h).

## Build and link

Build the static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-graph-invariants-capi
```

On Linux, compile and link a C99 program with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_graph_invariants_capi.a -ldl -lpthread -lm
./a.out
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_graph_invariants_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

With the Rust target installed, build a `no_std` static library for firmware:

```sh
cargo rustc --release -p ricemath-graph-invariants-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The C library supplies a panic handler on this target. Link the resulting archive
from `target/thumbv7em-none-eabihf/release/` with the firmware's startup code and
linker script. Without `std`, a panic does not return; the handler spins.

Generate the header with `python3 -I tools/gen_capi.py`. The gate checks that it
matches the exports; do not edit the header by hand. The core Rust crate forbids
unsafe code; the C layer uses it at the C boundary.

## Names and layouts

Exports use `rm_graphinv_<function>`. The four spectra have `_f32` variants;
unsuffixed spectra use `double`. The ten chromatic/family exports below also
have `_f32` twins with identical exact result types. Arguments start with the graph or `n`,
then outputs, then the optional error-detail pointer. Counts and lengths use
`size_t`, matching Rust `usize` on the target. The header defines fixed-width
integer fields with `<stdint.h>`.

The five model structs are plain C structs, with these layouts on the supported
ABI (sizes and offsets in bytes, checked by the C smoke test):

| Struct | Size | Fields and offsets |
|---|---:|---|
| `rm_graphinv_graph` | 132 | `uint32_t n` at 0, `uint32_t adjacency[32]` at 4 |
| `rm_graphinv_i128` | 16 | `uint64_t lo` at 0, `int64_t hi` at 8 |
| `rm_graphinv_u128` | 16 | `uint64_t lo` at 0, `uint64_t hi` at 8 |
| `rm_graphinv_poly` | 536 | `uint32_t degree` at 0, `rm_graphinv_i128 coefficients[33]` at 8 |
| `rm_graphinv_tutte` | 5008 | `uint32_t x_degree` at 0, `uint32_t y_degree` at 4, `uint64_t coefficients[625]` at 8 |

A graph has at most 32 vertices numbered `0..n-1`. Bit `v` of `adjacency[u]`
denotes edge `{u,v}`. Every graph-taking call uses `build` to validate and rebuild
it: adjacency must be symmetric, with no loops, no bits at or above `n`, and all
rows at or above `n` zero. Invalid graph data returns 257. Constructors produce
this representation; there are no handles to release.

Both split integer types mean `hi * 2^64 + lo`; signed values use two's complement.
A polynomial stores the coefficient of `x^k` at index `k`, from `x^0` upward,
with zeros above `degree` (at most 32). A Tutte polynomial stores the coefficient
of `x^i y^j` at `i * 25 + j`, with zeros outside its degrees (at most 24 each).
The stride is always 25, independent of `y_degree`.

## Constructors and functions

Names below omit the `rm_graphinv_` prefix. Every row returns `int32_t` status.
All constructor rows end with `rm_graphinv_graph *out,
rm_graphinv_error_detail *detail`; earlier arguments are listed in order.

| Constructor | Earlier arguments | Output |
|---|---|---|
| `graph_empty` | `size_t n` | Empty graph on n vertices |
| `graph_path` | `size_t n` | Path |
| `graph_cycle` | `size_t n` | Cycle |
| `graph_complete` | `size_t n` | Complete graph |
| `graph_star` | `size_t n` | Star |
| `graph_wheel` | `size_t n` | Wheel |
| `graph_hypercube` | `size_t d` | d-dimensional hypercube |
| `graph_complete_bipartite` | `size_t a, size_t b` | Complete bipartite graph |
| `graph_grid` | `size_t r, size_t c` | Rectangular grid |
| `graph_petersen` | none | Petersen graph |
| `graph_from_edges` | `size_t n, const size_t *edges, size_t edge_count` | Graph from consecutive endpoint pairs |

`graph_from_edges` reads `2 * edge_count` entries, with at most 496 pairs.
Endpoints must be in range, with no loops or repeated undirected edges. For
constructor size limits, see the [Rust graph API](../src/graph.rs).

The 52 invariant functions follow. Except for `maximum_matching`, for every nonspectrum row the full argument
list is the listed input, then `OUTPUT_TYPE *out`, then
`rm_graphinv_error_detail *detail`. Here `g` means `const rm_graphinv_graph *g`
and `n` means `size_t n`. Spectrum argument lists are
`g, double *out, size_t out_len, size_t *count, rm_graphinv_error_detail *detail`;
use `float *out` for `_f32`.

| Module | Function | Input | Output type |
|---|---|---|---|
| spectrum | `adjacency_spectrum` (also `_f32`) | g | `double` / `float` array, `size_t` count |
| spectrum | `laplacian_spectrum` (also `_f32`) | g | `double` / `float` array, `size_t` count |
| spectrum | `signless_laplacian_spectrum` (also `_f32`) | g | `double` / `float` array, `size_t` count |
| spectrum | `normalized_laplacian_spectrum` (also `_f32`) | g | `double` / `float` array, `size_t` count |
| trees | `spanning_tree_count` | g | `rm_graphinv_u128` |
| charpoly | `characteristic_polynomial` | g | `rm_graphinv_poly` |
| charpoly | `laplacian_characteristic_polynomial` | g | `rm_graphinv_poly` |
| chromatic | `chromatic_polynomial` | g | `rm_graphinv_poly` |
| chromatic | `chromatic_number` | g | `size_t` |
| tutte | `tutte_polynomial` | g | `rm_graphinv_tutte` |
| matching | `matching_polynomial` | g | `rm_graphinv_poly` |
| matching | `perfect_matching_count` | g | `rm_graphinv_u128` |
| independence | `independence_polynomial` | g | `rm_graphinv_poly` |
| independence | `clique_polynomial` | g | `rm_graphinv_poly` |
| independence | `independence_number` | g | `size_t` |
| independence | `clique_number` | g | `size_t` |
| families | `labeled_graph_count` | n | `rm_graphinv_u128` |
| families | `connected_labeled_graph_count` | n | `rm_graphinv_u128` |
| families | `labeled_tree_count` | n | `rm_graphinv_u128` |
| families | `unlabeled_graph_count` | n | `rm_graphinv_u128` |
| families | `unlabeled_tree_count` | n | `rm_graphinv_u128` |
| metric | `component_count` | g | `size_t` |
| metric | `diameter` | g | `size_t` |
| metric | `radius` | g | `size_t` |
| metric | `wiener_index` | g | `uint64_t` |
| metric | `girth` | g | `size_t` |
| metric | `triangle_count` | g | `uint64_t` |
| charpoly | `signless_laplacian_characteristic_polynomial` | g | `rm_graphinv_poly` |
| charpoly | `distance_characteristic_polynomial` | g | `rm_graphinv_poly` |
| charpoly | `seidel_characteristic_polynomial` | g | `rm_graphinv_poly` |
| charpoly | `walk_count` | g, `uint32_t k` | `rm_graphinv_u128` |
| charpoly | `closed_walk_count` | g, `uint32_t k` | `rm_graphinv_u128` |
| chromatic | `line_graph` (also `_f32`) | g | `rm_graphinv_graph` |
| chromatic | `chromatic_index` (also `_f32`) | g | `size_t` |
| chromatic | `acyclic_orientation_count` (also `_f32`) | g | `rm_graphinv_u128` |
| chromatic | `proper_colouring_count` (also `_f32`) | g, `uint32_t k` | `rm_graphinv_u128` |
| families | `labeled_rooted_tree_count` (also `_f32`) | n | `rm_graphinv_u128` |
| families | `labeled_forest_count` (also `_f32`) | n | `rm_graphinv_u128` |
| families | `unlabeled_rooted_tree_count` (also `_f32`) | n | `rm_graphinv_u128` |
| families | `unlabeled_connected_graph_count` (also `_f32`) | n | `rm_graphinv_u128` |
| families | `unlabeled_forest_count` (also `_f32`) | n | `rm_graphinv_u128` |
| families | `labeled_even_graph_count` (also `_f32`) | n | `rm_graphinv_u128` |
| families | `labeled_bicoloured_graph_count` (also `_f32`) | n | `rm_graphinv_u128` |
| independence | `domination_polynomial` (also `_f32`) | g | `rm_graphinv_poly` |
| independence | `domination_number` (also `_f32`) | g | `size_t` |
| independence | `independent_domination_number` (also `_f32`) | g | `size_t` |
| independence | `vertex_cover_number` (also `_f32`) | g | `size_t` |
| matching | `matching_number` (also `_f32`) | g | `size_t` |
| matching | `maximum_matching` (also `_f32`) | g, buffer capacity | `size_t endpoint pairs and count` |
| matching | `hosoya_index` (also `_f32`) | g | `rm_graphinv_u128` |
| matching | `edge_cover_number` (also `_f32`) | g | `size_t` |
| metric | `eccentricity` (also `_f32`) | g, `size_t v` | `size_t` |

| metric | `center` (also `_f32`) | g | `uint32_t vertex bitset` |
| metric | `periphery` (also `_f32`) | g | `uint32_t vertex bitset` |
| metric | `is_bipartite` (also `_f32`) | g | `int32_t (0 or 1)` |
| metric | `odd_girth` (also `_f32`) | g | `size_t` |
| metric | `hyper_wiener_index` (also `_f32`) | g | `uint64_t` |
| metric | `degree_distance` (also `_f32`) | g | `uint64_t` |
| metric | `gutman_index` (also `_f32`) | g | `uint64_t` |
| tutte | `flow_polynomial` (also `_f32`) | g | `rm_graphinv_poly` |
| tutte | `reliability_polynomial` (also `_f32`) | g | `rm_graphinv_poly` |

The nine metric/Tutte functions use exact integer layouts in both ABI names.
`is_bipartite` writes 1 for true and 0 for false, including disconnected graphs.
`center` and `periphery` write vertex bitsets. Empty or disconnected graphs give
`no_value` for these bitsets and the three weighted distance sums. `odd_girth`
gives `no_value` for bipartite graphs. The polynomial exports retain the core
limit of 24 edges (`invalid_input` named `g`) and checked arithmetic errors.

The ten chromatic/family `_f32` twins use the same exact integer and graph layouts
as their unsuffixed exports. They do not convert through floating-point values.

The ten functions above also return exact integer results in both ABI names.
`maximum_matching` takes `g, size_t *out, size_t out_len, size_t *count, detail`.
The capacity `out_len` counts pairs and must be at least `order / 2`; the buffer
holds `2 * out_len` endpoints. Success writes `*count` pairs consecutively and
leaves the remaining buffer untouched. All outputs stay unchanged on error.

Walk lengths above 128 give `invalid_input` named `k`; disconnected distance
polynomials give `no_value`. These five exact exports use the same integer
records in both floating-point modes.

Spectra write the first n entries in ascending order and set `*count = n`.
`out_len` must be at least n; entries after n are untouched. Exact arithmetic
is checked: overflow is `no_value`. Core limits and exponential costs also apply
through C; see the [Rust function table](../README.md).

## Status and caller-owned error detail

Success is 0. Otherwise the code is `kind + 256 * (k + 1)`, where `k` is the
zero-based C argument position of a named input. Without a named argument it is
just `kind`. For example, an invalid graph is 257 and a short spectrum output
is 513: the named input is `out`, not `out_len`.

| Kind | Macro | Name |
|---:|---|---|
| 0 | `RM_GRAPHINV_OK` | `ok` |
| 1 | `RM_GRAPHINV_INVALID_INPUT` | `invalid_input` |
| 2 | `RM_GRAPHINV_NO_VALUE` | `no_value` |
| 3 | `RM_GRAPHINV_NULL_POINTER` | `null_pointer` |
| 4 | `RM_GRAPHINV_PANIC` | `panic` |
| 5 | `RM_GRAPHINV_UNKNOWN_ERROR` | `unknown_error` |

`rm_graphinv_error_kind(int32_t code)` returns the low byte;
`rm_graphinv_error_kind_name(int32_t code)` returns its static nul-terminated
name (`unknown` for an unrecognized kind). `rm_graphinv_version(void)` returns
the core version as a static nul-terminated string. Never free these strings.
These three functions have no detail argument. Codes and struct layouts are
stable for bindings of .NET, Java, Perl and Ada.

Every fallible export ends with `rm_graphinv_error_detail *detail`. Null is
allowed. Otherwise it must point to a separate aligned writable struct,
overlapping no other argument or output. Use one struct for each call in
progress, including concurrent calls. The library checks no overlap.

`rm_graphinv_error_detail` has size 208 with the following layout:

| Field | C type | Offset |
|---|---|---:|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

The struct is written completely after each outcome, all zero on success.
`code` equals the return value. `field` is the core input name; the code gives
the C argument position. `reason` contains the core text or a fixed C error
text. Both strings are nul-terminated UTF-8, truncated at a character boundary
if necessary. The library stores no error record or other state between calls.

`set` is a bit mask: `RM_GRAPHINV_DETAIL_EXPECTED` (1),
`RM_GRAPHINV_DETAIL_FOUND` (2), `RM_GRAPHINV_DETAIL_INDEX` (4),
`RM_GRAPHINV_DETAIL_EXPECTED_VALUE` (8), and
`RM_GRAPHINV_DETAIL_FOUND_VALUE` (16) mark the corresponding numeric fields
as valid. No present error sets any of these bits; unset numeric fields are zero.

All other pointer arguments must be nonnull, even at length zero. The caller
provides aligned readable inputs and writable outputs of the declared capacity,
with separate output regions. Null checks precede graph validation and core
calls. Success writes outputs once; an error leaves outputs untouched and
writes only detail if provided. With `std`, caught Rust panics return kind 4;
invalid pointers and other C contract violations cannot be caught this way.
Concurrent calls are supported; callers must keep their buffers and detail
structs separate for each call in progress. There is no shared error state.

## Example

[`capi/examples/example.c`](../capi/examples/example.c) builds the Petersen graph
from its 15 edges, evaluates the Tutte polynomial at (1, 1) in C, and shows an
empty-graph diameter error with its reason. The gate builds it with both static
and shared libraries and compares each output with this block.

<!-- expected output of capi/examples/example.c -->
```text
spanning_tree_count: 2000
chromatic_number: 3
chromatic_polynomial: 0 -704 2606 -4305 4275 -2861 1353 -455 105 -15 1
tutte_polynomial(1,1): 2000
adjacency_spectrum: -2 -2 -2 -2 0.999999999999999 1 1 1 1 3
adjacency_spectrum_f32: -2 -2 -2 -2 0.999999 1 1 1 1 3
labeled_tree_count(10): 100000000
diameter(empty): 2 2 no_value the graph has no vertices
```

## Ownership and concurrency per member

The first row whose names or `prefix*` pattern match a public member states its rule.
`tests/sverif.rs` (`example_census`) checks that every public member matches a row.

| Members | Ownership | Concurrency |
|---|---|---|
| `RM_GRAPHINV_*` | Compile-time macros; nothing to own or free. | Constants; usable from any thread. |
| `rm_graphinv_version`, `rm_graphinv_error_kind`, `rm_graphinv_error_kind_name` | Returned strings are static and owned by the library; never free them. `rm_graphinv_error_kind` returns a plain integer. | Pure; any thread at any time. |
| `rm_graphinv_graph`, `rm_graphinv_i128`, `rm_graphinv_u128`, `rm_graphinv_poly`, `rm_graphinv_tutte`, `rm_graphinv_error_detail` | Plain caller-owned structs; the library keeps no pointer to them after a call returns. | Many threads may read one struct; a struct written as an output or detail belongs to one call in progress. |
| `rm_graphinv_*` (graph constructors and invariant functions) | Inputs are borrowed for the call only; outputs and the detail struct are caller-owned and written before return; nothing is allocated or kept. | Reentrant with no shared state; concurrent calls are safe when each call has its own outputs and detail. |
