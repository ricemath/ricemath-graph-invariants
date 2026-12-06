# MATLAB and Octave

## Status

The functions in `matlab/` wrap every current C export through one MEX gateway.
They are not published as an Octave package or on MATLAB File Exchange. The
package is a local binary distribution for the Octave ABI and platform used to
build its MEX file; rebuild it for another platform or Octave ABI.

## Build with Octave

From the repository root, with Rust, Octave 8 or newer and `mkoctfile` installed,
use the same native build commands as the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-graph-invariants-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_graph_invariants_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_graphinvariants_mex
```

In Octave, from that same directory:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
g = ricemath.graphinvariants.graph_path(4);
ricemath.graphinvariants.diameter(g)
addpath('matlab/pkg');
archive = build_pkg(tempname(), which('ricemath_graphinvariants_mex'));
pkg('install', '-local', archive);
rmpath('matlab/src', 'matlab/generated', 'target/matlab');
pkg('load', 'ricemath-graphinvariants');
```

`build_pkg(out_dir, mex_file)` returns the absolute path to
`ricemath-graphinvariants-0.1.0.tar.gz`. Its output directory must be outside the
checkout. It stages the source helpers, generated `+ricemath` namespace, prebuilt
MEX, DESCRIPTION, INDEX and both licence files under that directory, removes its
staging directory, and retains the archive. The INDEX lists the exports reported
by `python3 -I tools/matlab/gen_mex.py --list`; Python 3 is needed to build the
archive, but not to install or use it. Installation does not compile the gateway.
Remove the package with `pkg('uninstall', '-local', 'ricemath-graphinvariants')`.

## Build with MATLAB

Build the C static library with the cargo command above. On Linux, run this in
MATLAB from the repository root, then add the helper and generated paths:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_graph_invariants_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_graphinvariants_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

The gate does not run MATLAB: no MATLAB licence is available. MATLAB compilation
and `checkcode` are owner steps (D54). Adjust native library paths and system link
libraries for other platforms. `build_pkg` is an Octave packaging helper; MATLAB
uses the helper, generated namespace and its own MEX directly.

## API

Use the full namespace `ricemath.graphinvariants`. Table arguments are MATLAB
arguments, in order; C output buffers, lengths and detail pointers are managed by
the gateway. `g` is a graph struct; `n`, `a`, `b`, `r`, `c`, `d` and `k` are
nonnegative integral sizes or counts. The vertex argument `v` and edge
endpoints are zero-based.

Numeric inputs may be `double` or `single`; wrappers convert them to double for
C input validation. Inputs must be real and full. Ordinary functions broadcast
numeric and graph arrays by singleton expansion and preserve the resulting
shape. `graph_from_edges(n, edges)` takes scalar `n` and a row or column endpoint
vector `[u0 v0 u1 v1 ...]`, including `[]`. Spectra take one scalar graph and
return an ascending `n`-by-1 column, including a 0-by-1 column for an empty graph.
The optional spectrum `out_len` defaults to 32 and must be at least `g.n`.

Result layouts used below:

- **Graph**: `n` (`uint32`) and `adjacency` (1-by-32 `uint32`). Bit v of row u
  denotes edge {u,v}. At most 32 vertices; no loops or repeated edges. C validates
  symmetry, vertex range and zero unused rows on each graph-taking call.
- **U128**: `lo`, `hi`, both `uint64`. **I128**: `lo` (`uint64`), `hi` (`int64`).
  Both represent `hi * 2^64 + lo`. Keep the words to retain all bits; converting
  the value to double can lose integer precision above 2^53.
- **Poly**: `degree` (`uint32`), `coefficients` (1-by-33 I128 structs).
  `coefficients(k+1)` multiplies x^k; entries above the degree are zero.
- **Tutte**: `x_degree`, `y_degree` (`uint32`), `coefficients` (1-by-625 `uint64`).
  `coefficients(i*25+j+1)` multiplies x^i y^j, with fixed stride 25 and zeros
  outside the degrees. At most 24 edges.
- **Size/count**: `uint64`. **Spectrum**: `double`, or `single` for `_f32`.
  Exact `_f32` twins retain the same graph/integer result fields and bits.

All table calls support `out = call(...)` and `[out, err] = call(...)`.
The first form throws `ricemath:graphinvariants:<kind>` on a native failure,
including `invalid_input`, `no_value`, `null_pointer`, `panic`, and
`unknown_error`. The second returns `out = []` and the error struct; success has
`err = []`. An array call discards all partial results on failure. Shape, type,
and gateway argument validation can still throw `ricemath:graphinvariants:invalid_input`
in the two-output form.

An error has `status` and `code` (`int32`, equal), `kind_name`, `set`, `field`,
`reason` and `message`. `message` matches Rust Display text, such as
`no value: the graph has no vertices`. Optional `expected`, `found`, `index`,
`expected_value`, and `found_value` exist only when the corresponding `set` bit
is present; no current native error sets these bits. Codes encode the C input
position; see [C error details](c-api.md#status-and-caller-owned-error-detail).
Checked exact overflow gives `no_value`; core size and exponential cost limits
apply through this binding too. See the [function limits](../README.md#find-a-function).

| C export | MATLAB call | Arguments | Result fields/type |
|---|---|---|---|
| `rm_graphinv_version` | `ricemath.graphinvariants.version()` | none | character vector |
| `rm_graphinv_error_kind` | `ricemath.graphinvariants.error_kind(code)` | code | int32 kind |
| `rm_graphinv_error_kind_name` | `ricemath.graphinvariants.error_kind_name(code)` | code | character vector |
| `rm_graphinv_graph_empty` | `ricemath.graphinvariants.graph_empty(n)` | n | Graph: n, adjacency |
| `rm_graphinv_graph_path` | `ricemath.graphinvariants.graph_path(n)` | n | Graph: n, adjacency |
| `rm_graphinv_graph_cycle` | `ricemath.graphinvariants.graph_cycle(n)` | n | Graph: n, adjacency |
| `rm_graphinv_graph_complete` | `ricemath.graphinvariants.graph_complete(n)` | n | Graph: n, adjacency |
| `rm_graphinv_graph_star` | `ricemath.graphinvariants.graph_star(n)` | n | Graph: n, adjacency |
| `rm_graphinv_graph_wheel` | `ricemath.graphinvariants.graph_wheel(n)` | n | Graph: n, adjacency |
| `rm_graphinv_graph_hypercube` | `ricemath.graphinvariants.graph_hypercube(d)` | d | Graph: n, adjacency |
| `rm_graphinv_graph_complete_bipartite` | `ricemath.graphinvariants.graph_complete_bipartite(a, b)` | a, b | Graph: n, adjacency |
| `rm_graphinv_graph_grid` | `ricemath.graphinvariants.graph_grid(r, c)` | r, c | Graph: n, adjacency |
| `rm_graphinv_graph_petersen` | `ricemath.graphinvariants.graph_petersen()` | none | Graph: n, adjacency |
| `rm_graphinv_graph_from_edges` | `ricemath.graphinvariants.graph_from_edges(n, edges)` | n, edges | Graph: n, adjacency |
| `rm_graphinv_adjacency_spectrum` | `ricemath.graphinvariants.adjacency_spectrum(g, out_len)` | g, [out_len] | double column |
| `rm_graphinv_adjacency_spectrum_f32` | `ricemath.graphinvariants.adjacency_spectrum_f32(g, out_len)` | g, [out_len] | single column |
| `rm_graphinv_laplacian_spectrum` | `ricemath.graphinvariants.laplacian_spectrum(g, out_len)` | g, [out_len] | double column |
| `rm_graphinv_laplacian_spectrum_f32` | `ricemath.graphinvariants.laplacian_spectrum_f32(g, out_len)` | g, [out_len] | single column |
| `rm_graphinv_signless_laplacian_spectrum` | `ricemath.graphinvariants.signless_laplacian_spectrum(g, out_len)` | g, [out_len] | double column |
| `rm_graphinv_signless_laplacian_spectrum_f32` | `ricemath.graphinvariants.signless_laplacian_spectrum_f32(g, out_len)` | g, [out_len] | single column |
| `rm_graphinv_normalized_laplacian_spectrum` | `ricemath.graphinvariants.normalized_laplacian_spectrum(g, out_len)` | g, [out_len] | double column |
| `rm_graphinv_normalized_laplacian_spectrum_f32` | `ricemath.graphinvariants.normalized_laplacian_spectrum_f32(g, out_len)` | g, [out_len] | single column |
| `rm_graphinv_characteristic_polynomial` | `ricemath.graphinvariants.characteristic_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_laplacian_characteristic_polynomial` | `ricemath.graphinvariants.laplacian_characteristic_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_chromatic_polynomial` | `ricemath.graphinvariants.chromatic_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_matching_polynomial` | `ricemath.graphinvariants.matching_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_independence_polynomial` | `ricemath.graphinvariants.independence_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_clique_polynomial` | `ricemath.graphinvariants.clique_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_tutte_polynomial` | `ricemath.graphinvariants.tutte_polynomial(g)` | g | Tutte: x_degree, y_degree, coefficients |
| `rm_graphinv_chromatic_number` | `ricemath.graphinvariants.chromatic_number(g)` | g | uint64 |
| `rm_graphinv_independence_number` | `ricemath.graphinvariants.independence_number(g)` | g | uint64 |
| `rm_graphinv_clique_number` | `ricemath.graphinvariants.clique_number(g)` | g | uint64 |
| `rm_graphinv_component_count` | `ricemath.graphinvariants.component_count(g)` | g | uint64 |
| `rm_graphinv_diameter` | `ricemath.graphinvariants.diameter(g)` | g | uint64 |
| `rm_graphinv_radius` | `ricemath.graphinvariants.radius(g)` | g | uint64 |
| `rm_graphinv_girth` | `ricemath.graphinvariants.girth(g)` | g | uint64 |
| `rm_graphinv_triangle_count` | `ricemath.graphinvariants.triangle_count(g)` | g | uint64 |
| `rm_graphinv_wiener_index` | `ricemath.graphinvariants.wiener_index(g)` | g | uint64 |
| `rm_graphinv_perfect_matching_count` | `ricemath.graphinvariants.perfect_matching_count(g)` | g | U128: lo, hi |
| `rm_graphinv_spanning_tree_count` | `ricemath.graphinvariants.spanning_tree_count(g)` | g | U128: lo, hi |
| `rm_graphinv_labeled_graph_count` | `ricemath.graphinvariants.labeled_graph_count(n)` | n | U128: lo, hi |
| `rm_graphinv_connected_labeled_graph_count` | `ricemath.graphinvariants.connected_labeled_graph_count(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_tree_count` | `ricemath.graphinvariants.labeled_tree_count(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_graph_count` | `ricemath.graphinvariants.unlabeled_graph_count(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_tree_count` | `ricemath.graphinvariants.unlabeled_tree_count(n)` | n | U128: lo, hi |
| `rm_graphinv_signless_laplacian_characteristic_polynomial` | `ricemath.graphinvariants.signless_laplacian_characteristic_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_distance_characteristic_polynomial` | `ricemath.graphinvariants.distance_characteristic_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_seidel_characteristic_polynomial` | `ricemath.graphinvariants.seidel_characteristic_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_line_graph` | `ricemath.graphinvariants.line_graph(g)` | g | Graph: n, adjacency |
| `rm_graphinv_line_graph_f32` | `ricemath.graphinvariants.line_graph_f32(g)` | g | Graph: n, adjacency |
| `rm_graphinv_chromatic_index` | `ricemath.graphinvariants.chromatic_index(g)` | g | uint64 |
| `rm_graphinv_chromatic_index_f32` | `ricemath.graphinvariants.chromatic_index_f32(g)` | g | uint64 |
| `rm_graphinv_acyclic_orientation_count` | `ricemath.graphinvariants.acyclic_orientation_count(g)` | g | U128: lo, hi |
| `rm_graphinv_acyclic_orientation_count_f32` | `ricemath.graphinvariants.acyclic_orientation_count_f32(g)` | g | U128: lo, hi |
| `rm_graphinv_labeled_rooted_tree_count` | `ricemath.graphinvariants.labeled_rooted_tree_count(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_rooted_tree_count_f32` | `ricemath.graphinvariants.labeled_rooted_tree_count_f32(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_forest_count` | `ricemath.graphinvariants.labeled_forest_count(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_forest_count_f32` | `ricemath.graphinvariants.labeled_forest_count_f32(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_rooted_tree_count` | `ricemath.graphinvariants.unlabeled_rooted_tree_count(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_rooted_tree_count_f32` | `ricemath.graphinvariants.unlabeled_rooted_tree_count_f32(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_connected_graph_count` | `ricemath.graphinvariants.unlabeled_connected_graph_count(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_connected_graph_count_f32` | `ricemath.graphinvariants.unlabeled_connected_graph_count_f32(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_forest_count` | `ricemath.graphinvariants.unlabeled_forest_count(n)` | n | U128: lo, hi |
| `rm_graphinv_unlabeled_forest_count_f32` | `ricemath.graphinvariants.unlabeled_forest_count_f32(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_even_graph_count` | `ricemath.graphinvariants.labeled_even_graph_count(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_even_graph_count_f32` | `ricemath.graphinvariants.labeled_even_graph_count_f32(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_bicoloured_graph_count` | `ricemath.graphinvariants.labeled_bicoloured_graph_count(n)` | n | U128: lo, hi |
| `rm_graphinv_labeled_bicoloured_graph_count_f32` | `ricemath.graphinvariants.labeled_bicoloured_graph_count_f32(n)` | n | U128: lo, hi |
| `rm_graphinv_domination_polynomial` | `ricemath.graphinvariants.domination_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_domination_polynomial_f32` | `ricemath.graphinvariants.domination_polynomial_f32(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_domination_number` | `ricemath.graphinvariants.domination_number(g)` | g | uint64 |
| `rm_graphinv_domination_number_f32` | `ricemath.graphinvariants.domination_number_f32(g)` | g | uint64 |
| `rm_graphinv_independent_domination_number` | `ricemath.graphinvariants.independent_domination_number(g)` | g | uint64 |
| `rm_graphinv_independent_domination_number_f32` | `ricemath.graphinvariants.independent_domination_number_f32(g)` | g | uint64 |
| `rm_graphinv_vertex_cover_number` | `ricemath.graphinvariants.vertex_cover_number(g)` | g | uint64 |
| `rm_graphinv_vertex_cover_number_f32` | `ricemath.graphinvariants.vertex_cover_number_f32(g)` | g | uint64 |
| `rm_graphinv_matching_number` | `ricemath.graphinvariants.matching_number(g)` | g | uint64 |
| `rm_graphinv_matching_number_f32` | `ricemath.graphinvariants.matching_number_f32(g)` | g | uint64 |
| `rm_graphinv_hosoya_index` | `ricemath.graphinvariants.hosoya_index(g)` | g | U128: lo, hi |
| `rm_graphinv_hosoya_index_f32` | `ricemath.graphinvariants.hosoya_index_f32(g)` | g | U128: lo, hi |
| `rm_graphinv_edge_cover_number` | `ricemath.graphinvariants.edge_cover_number(g)` | g | uint64 |
| `rm_graphinv_edge_cover_number_f32` | `ricemath.graphinvariants.edge_cover_number_f32(g)` | g | uint64 |
| `rm_graphinv_eccentricity` | `ricemath.graphinvariants.eccentricity(g, v)` | g, v | uint64 |
| `rm_graphinv_eccentricity_f32` | `ricemath.graphinvariants.eccentricity_f32(g, v)` | g, v | uint64 |
| `rm_graphinv_proper_colouring_count` | `ricemath.graphinvariants.proper_colouring_count(g, k)` | g, k | U128: lo, hi |
| `rm_graphinv_proper_colouring_count_f32` | `ricemath.graphinvariants.proper_colouring_count_f32(g, k)` | g, k | U128: lo, hi |
| `rm_graphinv_walk_count` | `ricemath.graphinvariants.walk_count(g, k)` | g, k | U128: lo, hi |
| `rm_graphinv_closed_walk_count` | `ricemath.graphinvariants.closed_walk_count(g, k)` | g, k | U128: lo, hi |

| `rm_graphinv_center` | `ricemath.graphinvariants.center(g)` | g | uint32 vertex bitset |
| `rm_graphinv_center_f32` | `ricemath.graphinvariants.center_f32(g)` | g | uint32 vertex bitset |
| `rm_graphinv_periphery` | `ricemath.graphinvariants.periphery(g)` | g | uint32 vertex bitset |
| `rm_graphinv_periphery_f32` | `ricemath.graphinvariants.periphery_f32(g)` | g | uint32 vertex bitset |
| `rm_graphinv_is_bipartite` | `ricemath.graphinvariants.is_bipartite(g)` | g | int32 (0 or 1) |
| `rm_graphinv_is_bipartite_f32` | `ricemath.graphinvariants.is_bipartite_f32(g)` | g | int32 (0 or 1) |
| `rm_graphinv_odd_girth` | `ricemath.graphinvariants.odd_girth(g)` | g | uint64 |
| `rm_graphinv_odd_girth_f32` | `ricemath.graphinvariants.odd_girth_f32(g)` | g | uint64 |
| `rm_graphinv_hyper_wiener_index` | `ricemath.graphinvariants.hyper_wiener_index(g)` | g | uint64 |
| `rm_graphinv_hyper_wiener_index_f32` | `ricemath.graphinvariants.hyper_wiener_index_f32(g)` | g | uint64 |
| `rm_graphinv_degree_distance` | `ricemath.graphinvariants.degree_distance(g)` | g | uint64 |
| `rm_graphinv_degree_distance_f32` | `ricemath.graphinvariants.degree_distance_f32(g)` | g | uint64 |
| `rm_graphinv_gutman_index` | `ricemath.graphinvariants.gutman_index(g)` | g | uint64 |
| `rm_graphinv_gutman_index_f32` | `ricemath.graphinvariants.gutman_index_f32(g)` | g | uint64 |
| `rm_graphinv_flow_polynomial` | `ricemath.graphinvariants.flow_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_flow_polynomial_f32` | `ricemath.graphinvariants.flow_polynomial_f32(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_reliability_polynomial` | `ricemath.graphinvariants.reliability_polynomial(g)` | g | Poly: degree, coefficients |
| `rm_graphinv_reliability_polynomial_f32` | `ricemath.graphinvariants.reliability_polynomial_f32(g)` | g | Poly: degree, coefficients |

The C exports `rm_graphinv_maximum_matching` and
`rm_graphinv_maximum_matching_f32` have no MATLAB wrappers yet; the gateway
generator skips their matching-pair output buffers.

## Bits

The gateway calls the same C functions as the other bindings. Unsuffixed spectra
compute in f64 and return double; `_f32` spectra compute in f32 and return single.
Input class does not select spectrum precision: select the function name.
Square roots go through the core's libm path. Tests compare spectrum bit patterns
with the Rust fixture runner (single values widen exactly to double for the
reference stream), and compare exact integer words, polynomial layouts, error
codes and fields. Binding replay establishes agreement with the core; the Rust
fixture tests supply independent mathematical validation.

## Lint and tests

Run `tools/gate.sh` from the repository root. Its last line must be `GATE GREEN`.
The MATLAB steps check generated wrappers with
`python3 -I tools/matlab/gen_mex.py --check`, run miss_hit `mh_style`, `mh_lint`
and `mh_metric` over `matlab/`, lint the gateway with GCC, clang-tidy and cppcheck
when installed, build the MEX, generate native fixture results and run every
`matlab/tests/test_*.m` through `matlab/tests/run_tests.m`. The fixture replay
checks every native reference row. The metric and Tutte exports added after the
native reference stream are listed in its explicit coverage exclusions. Their
C API unit tests and replay cover both ABI names. MATLAB tests finish in under
one minute.

Lint exceptions must use `%| pragma Justify(mh_metric, "<metric>", "<reason>");`
or `% mh:ignore_style -- <reason>`. The generated wrappers have their own
configuration; regenerate them rather than editing them.

To run just the Octave tests after building the MEX:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-graph-invariants-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_GRAPH_INVARIANTS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` checks the script and output below and names the first differing
output line. It also verifies that this document lists every export.
`test_pkg.m` builds the tarball outside the checkout, installs with a temporary
prefix and package list in a fresh Octave process, loads the package, verifies
that the MEX and wrapper resolve inside that prefix, makes a call and uninstalls.
`onCleanup` removes temporary folders even if a check fails.

## Example

The script [example.m](../matlab/examples/example.m) uses graph constructors,
trees, chromatic, distance and family functions. The displayed counts fit exactly
in double; general U128 values should retain both words.

```matlab
% Typical graph invariants and the two-output error form.
% Copyright (c) 2026 Kevin J. Rice
g = ricemath.graphinvariants.graph_cycle(4);
trees = ricemath.graphinvariants.spanning_tree_count(g);
fprintf('spanning_tree_count: %.12g\n', double(trees.lo));
fprintf('chromatic_number: %.12g\n', double(ricemath.graphinvariants.chromatic_number(g)));
fprintf('diameter: %.12g\n', double(ricemath.graphinvariants.diameter(g)));
count = ricemath.graphinvariants.labeled_tree_count(10);
fprintf('labeled_tree_count(10): %.12g\n', double(count.lo));
[result, detail] = ricemath.graphinvariants.diameter(ricemath.graphinvariants.graph_empty(0));
fprintf('diameter(empty): %.12g %s %s\n', double(detail.code), ...
        detail.kind_name, detail.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
spanning_tree_count: 4
chromatic_number: 2
diameter: 2
labeled_tree_count(10): 100000000
diameter(empty): 2 no_value the graph has no vertices
```
