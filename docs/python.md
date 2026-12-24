# Python

## Install

```sh
pip install pyrmathgraphinvariants
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The wheel is a maturin platform wheel (`cp311-abi3-<platform>`).
`.github/workflows/wheels.yml` builds wheels for Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64).
A wheel has no runtime dependency. An installed package needs neither Rust nor `RICEMATH_GRAPH_INVARIANTS_LIB`.

```python
import pyrmathgraphinvariants
```

`import pyrmathgraphinvariants` uses the compiled pyo3 module
`pyrmathgraphinvariants._native_pyo3` when it imports. Else it uses the ctypes layer
over the shared C library in `pyrmathgraphinvariants/_lib/`. The wheel holds both.
The public names, the signatures and the error classes are the same in both cases;
`pyrmathgraphinvariants.BACKEND` is `"pyo3"` or `"ctypes"`.

### Build from source

`python/pyproject.toml` builds the wheel with maturin (`bindings = "pyo3"`,
`module-name = "pyrmathgraphinvariants._native_pyo3"`, abi3 for CPython 3.11+) from
`python/pyo3`. The build copies the C library into `pyrmathgraphinvariants/_lib/`
first (`tools/gate.sh` wheel step, `.github/workflows/wheels.yml`).
Build the C library from the repository root, then run maturin in `python`:

```sh
cargo build --release -p ricemath-graph-invariants-capi
cp target/release/libricemath_graph_invariants_capi.so python/pyrmathgraphinvariants/_lib/
cd python && maturin build --release --locked --out ../wheelhouse
```

The library file is a `.dylib` on macOS and a `.dll` on Windows.
The gate wheel step installs the wheel in a fresh virtual environment,
checks that `pyrmathgraphinvariants._native_pyo3` is in use, and runs the fixture
replay and `python/tests/wheel/`.

## Status

The ctypes package, the public functions and stubs, the fixture replay, the thread
tests, this checked example and the pyo3 route are done.

## Why ctypes

`python/pyrmathgraphinvariants` is pure Python over the C library. It uses only
the standard library and contains no formulas. Users need the shared C library,
but need no compiler when that library is supplied for their platform. Building
that library from this checkout requires Rust and Cargo.

## Setup

From the repository root, build the shared library:

```sh
cargo build --release -p ricemath-graph-invariants-capi
PYTHONPATH=python python3 python/examples/example.py
```

The loader tries, in order, `RICEMATH_GRAPH_INVARIANTS_LIB=<path>`, then
`_lib/<library>` next to `_native.py` (an installed wheel), then the library in
`target/release/`: a `.so` on Linux, `.dylib` on macOS, or `.dll` on Windows.
The not-found error names all three.
`PYTHONPATH=python` makes the local package importable; the library override
selects the native library and does not replace the Python import path.

## API

Import `pyrmathgraphinvariants` (abbreviated `gi` in the example). The table
names every public export. C names below include the `rm_graphinv_` prefix.
Functions taking `g` accept a `Graph`; counts and constructor dimensions are
nonnegative integers that fit the platform C `size_t`.

| Python name | C function or representation | Result or purpose |
|---|---|---|
| `Graph` | `rm_graphinv_graph` | Frozen value: `n`, 32-word `adjacency` tuple |
| `Tutte` | `rm_graphinv_tutte` | Frozen `x_degree`, `y_degree`, `coefficients` |
| `__version__` | `rm_graphinv_version` | Core version string |
| `empty` | `rm_graphinv_graph_empty` | `Graph` on n vertices |
| `path` | `rm_graphinv_graph_path` | `Graph` on n vertices |
| `cycle` | `rm_graphinv_graph_cycle` | `Graph` on n vertices |
| `complete` | `rm_graphinv_graph_complete` | `Graph` on n vertices |
| `star` | `rm_graphinv_graph_star` | `Graph` on n vertices |
| `wheel` | `rm_graphinv_graph_wheel` | `Graph` on n vertices |
| `hypercube` | `rm_graphinv_graph_hypercube` | `Graph` of dimension d |
| `complete_bipartite` | `rm_graphinv_graph_complete_bipartite` | `Graph` with parts a, b |
| `grid` | `rm_graphinv_graph_grid` | `Graph` with r rows, c columns |
| `petersen` | `rm_graphinv_graph_petersen` | Petersen `Graph` |
| `from_edges` | `rm_graphinv_graph_from_edges` | `Graph` from n and endpoint pairs |
| `adjacency_spectrum` | `rm_graphinv_adjacency_spectrum` | Ascending f64 tuple |
| `adjacency_spectrum_f32` | `rm_graphinv_adjacency_spectrum_f32` | Ascending f32 tuple |
| `laplacian_spectrum` | `rm_graphinv_laplacian_spectrum` | Ascending f64 tuple |
| `laplacian_spectrum_f32` | `rm_graphinv_laplacian_spectrum_f32` | Ascending f32 tuple |
| `signless_laplacian_spectrum` | `rm_graphinv_signless_laplacian_spectrum` | Ascending f64 tuple |
| `signless_laplacian_spectrum_f32` | `rm_graphinv_signless_laplacian_spectrum_f32` | Ascending f32 tuple |
| `normalized_laplacian_spectrum` | `rm_graphinv_normalized_laplacian_spectrum` | Ascending f64 tuple |
| `normalized_laplacian_spectrum_f32` | `rm_graphinv_normalized_laplacian_spectrum_f32` | Ascending f32 tuple |
| `spanning_tree_count` | `rm_graphinv_spanning_tree_count` | Exact `int` |
| `characteristic_polynomial` | `rm_graphinv_characteristic_polynomial` | Coefficient tuple |
| `laplacian_characteristic_polynomial` | `rm_graphinv_laplacian_characteristic_polynomial` | Coefficient tuple |
| `chromatic_polynomial` | `rm_graphinv_chromatic_polynomial` | Coefficient tuple |
| `chromatic_number` | `rm_graphinv_chromatic_number` | Exact `int` |
| `tutte_polynomial` | `rm_graphinv_tutte_polynomial` | `Tutte` |
| `matching_polynomial` | `rm_graphinv_matching_polynomial` | Coefficient tuple |
| `perfect_matching_count` | `rm_graphinv_perfect_matching_count` | Exact `int` |
| `independence_polynomial` | `rm_graphinv_independence_polynomial` | Coefficient tuple |
| `clique_polynomial` | `rm_graphinv_clique_polynomial` | Coefficient tuple |
| `independence_number` | `rm_graphinv_independence_number` | Exact `int` |
| `clique_number` | `rm_graphinv_clique_number` | Exact `int` |
| `labeled_graph_count` | `rm_graphinv_labeled_graph_count` | Exact `int` |
| `connected_labeled_graph_count` | `rm_graphinv_connected_labeled_graph_count` | Exact `int` |
| `labeled_tree_count` | `rm_graphinv_labeled_tree_count` | Exact `int` |
| `unlabeled_graph_count` | `rm_graphinv_unlabeled_graph_count` | Exact `int` |
| `unlabeled_tree_count` | `rm_graphinv_unlabeled_tree_count` | Exact `int` |
| `component_count` | `rm_graphinv_component_count` | Exact `int` |
| `diameter` | `rm_graphinv_diameter` | Exact `int` |
| `radius` | `rm_graphinv_radius` | Exact `int` |
| `wiener_index` | `rm_graphinv_wiener_index` | Exact `int` |
| `girth` | `rm_graphinv_girth` | Exact `int` |
| `triangle_count` | `rm_graphinv_triangle_count` | Exact `int` |
| `acyclic_orientation_count` | `rm_graphinv_acyclic_orientation_count` | Exact `int` |
| `center` | `rm_graphinv_center` | Tuple of vertex indices |
| `chromatic_index` | `rm_graphinv_chromatic_index` | Exact `int` |
| `closed_walk_count` | `rm_graphinv_closed_walk_count` | Exact `int` |
| `degree_distance` | `rm_graphinv_degree_distance` | Exact `int` |
| `distance_characteristic_polynomial` | `rm_graphinv_distance_characteristic_polynomial` | Coefficient tuple |
| `domination_number` | `rm_graphinv_domination_number` | Exact `int` |
| `domination_polynomial` | `rm_graphinv_domination_polynomial` | Coefficient tuple |
| `eccentricity` | `rm_graphinv_eccentricity` | Tuple of ints, one per vertex |
| `edge_cover_number` | `rm_graphinv_edge_cover_number` | Exact `int` |
| `flow_polynomial` | `rm_graphinv_flow_polynomial` | Coefficient tuple |
| `gutman_index` | `rm_graphinv_gutman_index` | Exact `int` |
| `hosoya_index` | `rm_graphinv_hosoya_index` | Exact `int` |
| `hyper_wiener_index` | `rm_graphinv_hyper_wiener_index` | Exact `int` |
| `independent_domination_number` | `rm_graphinv_independent_domination_number` | Exact `int` |
| `is_bipartite` | `rm_graphinv_is_bipartite` | `bool` |
| `labeled_bicoloured_graph_count` | `rm_graphinv_labeled_bicoloured_graph_count` | Exact `int` |
| `labeled_even_graph_count` | `rm_graphinv_labeled_even_graph_count` | Exact `int` |
| `labeled_forest_count` | `rm_graphinv_labeled_forest_count` | Exact `int` |
| `labeled_rooted_tree_count` | `rm_graphinv_labeled_rooted_tree_count` | Exact `int` |
| `line_graph` | `rm_graphinv_line_graph` | `Graph` of the edges |
| `matching_number` | `rm_graphinv_matching_number` | Exact `int` |
| `maximum_matching` | `rm_graphinv_maximum_matching` | Tuple of (u, v) pairs |
| `odd_girth` | `rm_graphinv_odd_girth` | Exact `int` |
| `periphery` | `rm_graphinv_periphery` | Tuple of vertex indices |
| `proper_colouring_count` | `rm_graphinv_proper_colouring_count` | Exact `int` |
| `reliability_polynomial` | `rm_graphinv_reliability_polynomial` | Coefficient tuple |
| `seidel_characteristic_polynomial` | `rm_graphinv_seidel_characteristic_polynomial` | Coefficient tuple |
| `signless_laplacian_characteristic_polynomial` | `rm_graphinv_signless_laplacian_characteristic_polynomial` | Coefficient tuple |
| `unlabeled_connected_graph_count` | `rm_graphinv_unlabeled_connected_graph_count` | Exact `int` |
| `unlabeled_forest_count` | `rm_graphinv_unlabeled_forest_count` | Exact `int` |
| `unlabeled_rooted_tree_count` | `rm_graphinv_unlabeled_rooted_tree_count` | Exact `int` |
| `vertex_cover_number` | `rm_graphinv_vertex_cover_number` | Exact `int` |
| `walk_count` | `rm_graphinv_walk_count` | Exact `int` |
| `GraphInvariantsError` | Status and `rm_graphinv_error_detail` | Base exception; other native kinds |
| `InvalidInputError` | Kind 1, `invalid_input` | Also a `ValueError` |
| `NoValueError` | Kind 2, `no_value` | Also an `ArithmeticError` |
| `NullPointerError` | Kind 3, `null_pointer` | Required C pointer is null |
| `LibraryNotFoundError` | Library loader | `OSError` with selected and default paths |

Graphs have at most 32 vertices, numbered from zero. Bit v of `adjacency[u]`
means the undirected edge {u,v}. Adjacency must be symmetric, without loops,
without bits at or above n, and with zero rows at or above n. Constructors
validate sizes, endpoints and repeated edges. A directly constructed `Graph`
is validated when passed to a native function. Tutte accepts at most 24 edges.
Core limits, overflow checks and exponential costs still apply; see the
[Rust function table](../README.md#find-a-function).

All exact values, including 128-bit results and signed polynomial coefficients,
are Python `int`. Polynomial tuples run from the constant term upward. For
`Tutte`, `coefficients[i][j]` multiplies x^i y^j; its nested tuples include only
the declared degrees. Spectra return Python floats; `_f32` values are rounded
by the native f32 computation, then widened exactly to Python floats.

Native exceptions copy `code`, `kind`, `kind_name`, `position`, `field`, and
`reason`. The code is kind + 256 * (k + 1) for a named input at zero-based C
argument position k; otherwise it is kind alone. `position` is k or `None`;
`field` names the core input. Kind/name come from `rm_graphinv_error_kind` and
`rm_graphinv_error_kind_name`. Detail fields `expected`, `found`, `index`,
`expected_value`, and `found_value` are numbers only when their `set` mask bits
are present, otherwise `None`. No current native error sets those numeric bits.
The loader exception has no native detail fields. Python argument validation
can also raise `TypeError`, `ValueError`, or `OverflowError` before calling C.

## Threads

As [the C contract](c-api.md#status-and-caller-owned-error-detail) specifies,
there is no stored error data or other state between calls. Each Python call
makes its own output buffers and detail struct. `ctypes.CDLL` releases the
Python lock during the C call, so native calls can run concurrently.

The return code identifies the kind and C argument position even if detail is
null. It can be decoded on another thread after a different failure. The reason
and core field require the original detail struct; decoding a code cannot
recover them. `python/tests/test_threads.py` checks both rules and runs every
fixture call four times with eight workers against serial results, including
float bits and exception class, code and field, in under 20 seconds.

## Equal bits

Part 3 replays all 1327 fixture rows: 903 exact rows and 212 spectrum rows at
each precision, across all 27 invariant functions. The reference stream comes
from the Rust fixture runner. Python compares integer words, signed polynomial
words, Tutte degrees and coefficients, spectrum bits, and error codes and
fields. f32 results widen to f64 before comparing bits, matching the runner.
This proves binding agreement on those rows; independent mathematical oracle
validation remains in the Rust fixture tests.

## Example

[`python/examples/example.py`](../python/examples/example.py) constructs the
Petersen graph from the same 15 edges as the C example. It sums the Tutte
coefficients to evaluate at (1, 1), formats f64 with 15 significant digits and
f32 with six, and displays the empty-graph diameter error. The pytest gate
runs it and compares its output with this block and the C document block.

<!-- expected output of python/examples/example.py -->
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
| `__version__` | Module string constant. | Any thread. |
| `Graph`, `Tutte` | Immutable values owned by the caller. | Safe to share between threads. |
| `GraphInvariantsError`, `InvalidInputError`, `NoValueError`, `NullPointerError`, `LibraryNotFoundError` | Each raised error is a new object owned by the caller. | Belongs to the thread that caught it. |
| `*` (graph constructors and invariant functions) | Each call makes its own output buffers and detail struct and returns new Python objects. | The Python lock is released during the C call; concurrent calls are safe (`python/tests/test_threads.py`). |
