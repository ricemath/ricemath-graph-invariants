# C library, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. Roads and towns, computers and cables, or people and friendships are all graphs. The library counts and measures things in a graph. Engineers, scientists and students use it. Most answers are exact whole numbers, with no rounding. Here is one example. Take 4 towns in a ring, joined by 4 roads. The library tells you that there are 4 ways to keep all towns joined with only 3 roads. It also tells you that the two farthest towns are 2 roads apart.

This library gives you these functions in C. It is a thin C layer over the Rust library. It has no formulas of its own: the results are the Rust results. The header is [`capi/include/ricemath_graphinv.h`](https://github.com/ricemath/ricemath-graph-invariants/blob/main/capi/include/ricemath_graphinv.h). The header also works in C++.

## Install

The library is in this repository and in no package registry. Build it from a checkout. You need a Rust toolchain and a C99 compiler. The steps below are for Linux.

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. Roads and towns, computers and cables, or people and friendships are all graphs. The library counts and measures things in a graph. Engineers, scientists and students use it. Most answers are exact whole numbers, with no rounding. Here is one example. Take 4 towns in a ring, joined by 4 roads. The library tells you that there are 4 ways to keep all towns joined with only 3 roads. It also tells you that the two farthest towns are 2 roads apart.

This library gives you these functions in C. It is a thin C layer over the Rust library. It has no formulas of its own: the results are the Rust results. The header is [`capi/include/ricemath_graphinv.h`](https://github.com/ricemath/ricemath-graph-invariants/blob/main/capi/include/ricemath_graphinv.h). The header also works in C++

In your program, include the header:

```c
#include "ricemath_graphinv.h"
```

## Quick start

, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. Roads and towns, computers and cables, or people and friendships are all graphs. The library counts and measures things in a graph. Engineers, scientists and students use it. Most answers are exact whole numbers, with no rounding. Here is one example. Take 4 towns in a ring, joined by 4 roads. The library tells you that there are 4 ways to keep all towns joined with only 3 roads. It also tells you that the two farthest towns are 2 roads apart.

This library gives you these functions in C. It is a thin C layer over the Rust library. It has no formulas of its own: the results are the Rust results. The header is [`capi/include/ricemath_graphinv.h`](https://github.com/ricemath/ricemath-graph-invariants/blob/main/capi/include/ricemath_graphinv.h). The header also works in C++.

This program gets a result and shows an error. The next program shows the error alone. A graph with no vertices has no diameter:

<!-- page-error -->
```c
rm_graphinv_graph empty;
rm_graphinv_error_detail detail;
size_t out;
rm_graphinv_graph_empty(0, &empty, NULL);
int32_t status = rm_graphinv_diameter(&empty, &out, &detail);
printf("%d %s %s\n", status, rm_graphinv_error_kind_name(status), detail.reason);
```

```text
2 no_value the graph has no vertices
```

## Functions

Every function returns an `int32_t` status. 0 is success. The examples below use this setup, in a function that returns `int`:

<!-- page-setup -->
```c
rm_graphinv_graph g;
if (rm_graphinv_graph_petersen(&g, NULL) != 0) return 1;
```

Index of the functions:

- [`graph_empty`](#graph_empty)
- [`graph_from_edges`](#graph_from_edges)
- [`adjacency_spectrum`](#adjacency_spectrum)
- [`laplacian_spectrum`](#laplacian_spectrum)
- [`signless_laplacian_spectrum`](#signless_laplacian_spectrum)
- [`normalized_laplacian_spectrum`](#normalized_laplacian_spectrum)
- [`spanning_tree_count`](#spanning_tree_count)
- [`characteristic_polynomial`](#characteristic_polynomial)
- [`laplacian_characteristic_polynomial`](#laplacian_characteristic_polynomial)
- [`chromatic_polynomial`](#chromatic_polynomial)
- [`chromatic_number`](#chromatic_number)
- [`tutte_polynomial`](#tutte_polynomial)
- [`matching_polynomial`](#matching_polynomial)
- [`perfect_matching_count`](#perfect_matching_count)
- [`independence_polynomial`](#independence_polynomial)
- [`clique_polynomial`](#clique_polynomial)
- [`independence_number`](#independence_number)
- [`clique_number`](#clique_number)
- [`labeled_graph_count`](#labeled_graph_count)
- [`connected_labeled_graph_count`](#connected_labeled_graph_count)
- [`labeled_tree_count`](#labeled_tree_count)
- [`unlabeled_graph_count`](#unlabeled_graph_count)
- [`unlabeled_tree_count`](#unlabeled_tree_count)
- [`component_count`](#component_count)
- [`diameter`](#diameter)
- [`radius`](#radius)
- [`wiener_index`](#wiener_index)
- [`girth`](#girth)
- [`triangle_count`](#triangle_count)

Other graph constructors have the same form as `rm_graphinv_graph_empty`: `graph_path`, `graph_cycle`, `graph_complete`, `graph_star`, `graph_wheel` and `graph_petersen` (no `n`), `graph_hypercube(d)`, `graph_complete_bipartite(a, b)` and `graph_grid(r, c)`. Each has the prefix `rm_graphinv_`.
The header has more functions than the sections below. Each spectrum function has an `_f32` twin: the same call, with a `float *out`. It is in the section of its double-precision function.

### `graph_empty`

- **In plain words:** Makes a graph with `n` vertices and no edge. Use it as a start, then add edges.

- **Call:**

  ```c
  int32_t rm_graphinv_graph_empty(size_t n, rm_graphinv_graph *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | vertices | The number of vertices. | 0 to 32. |
  | `out` | `rm_graphinv_graph *` | none | Gets the graph. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. | May be null. |

- **Result:** The status. The graph is in `*out`: `n` is the number of vertices, and bit `v` of `adjacency[u]` is 1 when `u` and `v` are joined.
- **Errors:** Returns a non-zero status of kind `invalid_input` when `n` is above 32. Correct the number or the pair that is out of range.
- **Example:**

<!-- page-example -->
```c
rm_graphinv_graph e;
int32_t status = rm_graphinv_graph_empty(3, &e, NULL);
if (status != 0) return 1;
printf("%u", e.n);
for (uint32_t i = 0; i < e.n; i++) printf(" %u", e.adjacency[i]);
printf("\n");
```

```text
3 0 0 0
```

- **Method:** Checks `n`, then fills a fixed table with no edge.

### `graph_from_edges`

- **In plain words:** Makes a graph from a list of pairs of vertices. Use it to enter your own network.

- **Call:**

  ```c
  int32_t rm_graphinv_graph_from_edges(size_t n, const size_t *edges, size_t edge_count, rm_graphinv_graph *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | vertices | The number of vertices. | 0 to 32. |
  | `edges` | `const size_t *` | vertex numbers | `2 * edge_count` numbers, in pairs. Borrowed for the call. | Not null. Each number is 0 to `n` minus 1. No loops, no repeated edges. |
  | `edge_count` | `size_t` | pairs | The number of pairs. | At most 496. |
  | `out` | `rm_graphinv_graph *` | none | Gets the graph. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. | May be null. |

- **Result:** The status. The graph is in `*out`: `n` is the number of vertices, and bit `v` of `adjacency[u]` is 1 when `u` and `v` are joined.
- **Errors:** Returns a non-zero status of kind `invalid_input` when `n` is above 32, a vertex number is `n` or more, or a pair joins a vertex to itself. Correct the number or the pair that is out of range.
- **Example:**

<!-- page-example -->
```c
const size_t edges[] = {0, 1, 1, 2, 2, 3};
rm_graphinv_graph p;
int32_t status = rm_graphinv_graph_from_edges(4, edges, 3, &p, NULL);
if (status != 0) return 1;
printf("%u", p.n);
for (uint32_t i = 0; i < p.n; i++) printf(" %u", p.adjacency[i]);
printf("\n");
```

```text
4 2 5 10 4
```

- **Method:** Checks each pair, then sets the edge in a fixed table.

### `adjacency_spectrum`

- **In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

- **Call:**

  ```c
  int32_t rm_graphinv_adjacency_spectrum(const rm_graphinv_graph *g, double *out, size_t out_len, size_t *count, rm_graphinv_error_detail *detail);
  int32_t rm_graphinv_adjacency_spectrum_f32(const rm_graphinv_graph *g, float *out, size_t out_len, size_t *count, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 1 to 32 vertices. Not null. |
  | `out` | `double *` (`float *` for `_f32`) | none | The array that gets the eigenvalues. The caller owns it. | Not null. Room for at least one value for each vertex. |
  | `out_len` | `size_t` | values | The room in `out`. | At least the number of vertices. |
  | `count` | `size_t *` | values | Gets the number of values written. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The values are in `out`, from low to high. `*count` is the number of values written (one for each vertex). The `_f32` function writes `float` values.
- **Errors:** Returns a non-zero status of kind `invalid_input` when `out` is too short, or the method does not settle after 64 sweeps. Give a larger `out` array. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
double out[32];
size_t count;
int32_t status = rm_graphinv_adjacency_spectrum(&g, out, 32, &count, NULL);
if (status != 0) return 1;
for (size_t i = 0; i < count; i++) printf(i ? " %.6f" : "%.6f", out[i]);
printf("\n");
float out32[32];
status = rm_graphinv_adjacency_spectrum_f32(&g, out32, 32, &count, NULL);
if (status != 0) return 1;
for (size_t i = 0; i < count; i++) printf(i ? " %.6f" : "%.6f", (double)out32[i]);
printf("\n");
```

```text
-2.000000 -2.000000 -2.000000 -2.000000 1.000000 1.000000 1.000000 1.000000 1.000000 3.000000
-2.000000 -2.000000 -2.000000 -2.000000 0.999999 1.000000 1.000000 1.000000 1.000000 3.000000
```

- **Method:** Cyclic Jacobi iteration.

### `laplacian_spectrum`

- **In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

- **Call:**

  ```c
  int32_t rm_graphinv_laplacian_spectrum(const rm_graphinv_graph *g, double *out, size_t out_len, size_t *count, rm_graphinv_error_detail *detail);
  int32_t rm_graphinv_laplacian_spectrum_f32(const rm_graphinv_graph *g, float *out, size_t out_len, size_t *count, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 1 to 32 vertices. Not null. |
  | `out` | `double *` (`float *` for `_f32`) | none | The array that gets the eigenvalues. The caller owns it. | Not null. Room for at least one value for each vertex. |
  | `out_len` | `size_t` | values | The room in `out`. | At least the number of vertices. |
  | `count` | `size_t *` | values | Gets the number of values written. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The values are in `out`, from low to high. `*count` is the number of values written (one for each vertex). The `_f32` function writes `float` values.
- **Errors:** Returns a non-zero status of kind `invalid_input` when `out` is too short, or the method does not settle after 64 sweeps. Give a larger `out` array. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
double out[32];
size_t count;
int32_t status = rm_graphinv_laplacian_spectrum(&g, out, 32, &count, NULL);
if (status != 0) return 1;
for (size_t i = 0; i < count; i++) printf(i ? " %.6f" : "%.6f", out[i]);
printf("\n");
float out32[32];
status = rm_graphinv_laplacian_spectrum_f32(&g, out32, 32, &count, NULL);
if (status != 0) return 1;
for (size_t i = 0; i < count; i++) printf(i ? " %.6f" : "%.6f", (double)out32[i]);
printf("\n");
```

```text
0.000000 2.000000 2.000000 2.000000 2.000000 2.000000 5.000000 5.000000 5.000000 5.000000
-0.000000 2.000000 2.000000 2.000000 2.000000 2.000000 5.000000 5.000000 5.000001 5.000001
```

- **Method:** Cyclic Jacobi iteration.

### `signless_laplacian_spectrum`

- **In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

- **Call:**

  ```c
  int32_t rm_graphinv_signless_laplacian_spectrum(const rm_graphinv_graph *g, double *out, size_t out_len, size_t *count, rm_graphinv_error_detail *detail);
  int32_t rm_graphinv_signless_laplacian_spectrum_f32(const rm_graphinv_graph *g, float *out, size_t out_len, size_t *count, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 1 to 32 vertices. Not null. |
  | `out` | `double *` (`float *` for `_f32`) | none | The array that gets the eigenvalues. The caller owns it. | Not null. Room for at least one value for each vertex. |
  | `out_len` | `size_t` | values | The room in `out`. | At least the number of vertices. |
  | `count` | `size_t *` | values | Gets the number of values written. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The values are in `out`, from low to high. `*count` is the number of values written (one for each vertex). The `_f32` function writes `float` values.
- **Errors:** Returns a non-zero status of kind `invalid_input` when `out` is too short, or the method does not settle after 64 sweeps. Give a larger `out` array. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
double out[32];
size_t count;
int32_t status = rm_graphinv_signless_laplacian_spectrum(&g, out, 32, &count, NULL);
if (status != 0) return 1;
for (size_t i = 0; i < count; i++) printf(i ? " %.6f" : "%.6f", out[i]);
printf("\n");
float out32[32];
status = rm_graphinv_signless_laplacian_spectrum_f32(&g, out32, 32, &count, NULL);
if (status != 0) return 1;
for (size_t i = 0; i < count; i++) printf(i ? " %.6f" : "%.6f", (double)out32[i]);
printf("\n");
```

```text
1.000000 1.000000 1.000000 1.000000 4.000000 4.000000 4.000000 4.000000 4.000000 6.000000
0.999999 1.000000 1.000000 1.000000 4.000000 4.000000 4.000000 4.000000 4.000000 6.000001
```

- **Method:** Cyclic Jacobi iteration.

### `normalized_laplacian_spectrum`

- **In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

- **Call:**

  ```c
  int32_t rm_graphinv_normalized_laplacian_spectrum(const rm_graphinv_graph *g, double *out, size_t out_len, size_t *count, rm_graphinv_error_detail *detail);
  int32_t rm_graphinv_normalized_laplacian_spectrum_f32(const rm_graphinv_graph *g, float *out, size_t out_len, size_t *count, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 1 to 32 vertices. Not null. |
  | `out` | `double *` (`float *` for `_f32`) | none | The array that gets the eigenvalues. The caller owns it. | Not null. Room for at least one value for each vertex. |
  | `out_len` | `size_t` | values | The room in `out`. | At least the number of vertices. |
  | `count` | `size_t *` | values | Gets the number of values written. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The values are in `out`, from low to high. `*count` is the number of values written (one for each vertex). The `_f32` function writes `float` values.
- **Errors:** Returns a non-zero status of kind `invalid_input` when `out` is too short, or the method does not settle after 64 sweeps. Give a larger `out` array. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
double out[32];
size_t count;
int32_t status = rm_graphinv_normalized_laplacian_spectrum(&g, out, 32, &count, NULL);
if (status != 0) return 1;
for (size_t i = 0; i < count; i++) printf(i ? " %.6f" : "%.6f", out[i]);
printf("\n");
float out32[32];
status = rm_graphinv_normalized_laplacian_spectrum_f32(&g, out32, 32, &count, NULL);
if (status != 0) return 1;
for (size_t i = 0; i < count; i++) printf(i ? " %.6f" : "%.6f", (double)out32[i]);
printf("\n");
```

```text
0.000000 0.666667 0.666667 0.666667 0.666667 0.666667 1.666667 1.666667 1.666667 1.666667
-0.000000 0.666667 0.666667 0.666667 0.666667 0.666667 1.666667 1.666667 1.666667 1.666667
```

- **Method:** Cyclic Jacobi iteration.

### `spanning_tree_count`

- **In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

- **Call:**

  ```c
  int32_t rm_graphinv_spanning_tree_count(const rm_graphinv_graph *g, rm_graphinv_u128 *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 0 to 32 vertices. Not null. |
  | `out` | `rm_graphinv_u128 *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The count is in `out`, as an `rm_graphinv_u128` (`hi * 2^64 + lo`, no unit).
- **Errors:** Returns a non-zero status of kind `no_value` when the count is above the largest 128-bit whole number (for example, the complete graph on 32 vertices). Use a graph with smaller numbers. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
rm_graphinv_u128 out;
int32_t status = rm_graphinv_spanning_tree_count(&g, &out, NULL);
if (status != 0) return 1;
printf("%llu\n", (unsigned long long)out.lo);
```

```text
2000
```

- **Method:** Determinant of a reduced Laplacian matrix, with three prime moduli (the matrix-tree theorem).

### `characteristic_polynomial`

- **In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

- **Call:**

  ```c
  int32_t rm_graphinv_characteristic_polynomial(const rm_graphinv_graph *g, rm_graphinv_poly *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 0 to 32 vertices. Not null. |
  | `out` | `rm_graphinv_poly *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. `out->degree` is the degree. `out->coefficients[k]` is the coefficient of `x^k`, as an `rm_graphinv_i128` (`hi * 2^64 + lo`). Entries above the degree are 0.
- **Errors:** Returns a non-zero status of kind `no_value` when a middle number is too big for a 128-bit whole number. Use a graph with smaller numbers. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
rm_graphinv_poly out;
int32_t status = rm_graphinv_characteristic_polynomial(&g, &out, NULL);
if (status != 0) return 1;
for (uint32_t i = 0; i <= out.degree; i++) printf(i ? " %lld" : "%lld", (long long)out.coefficients[i].lo);
printf("\n");
```

```text
48 -160 120 120 -165 -24 75 0 -15 0 1
```

- **Method:** Faddeev-LeVerrier recursion.

### `laplacian_characteristic_polynomial`

- **In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

- **Call:**

  ```c
  int32_t rm_graphinv_laplacian_characteristic_polynomial(const rm_graphinv_graph *g, rm_graphinv_poly *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 0 to 32 vertices. Not null. |
  | `out` | `rm_graphinv_poly *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. `out->degree` is the degree. `out->coefficients[k]` is the coefficient of `x^k`, as an `rm_graphinv_i128` (`hi * 2^64 + lo`). Entries above the degree are 0.
- **Errors:** Returns a non-zero status of kind `no_value` when a middle number is too big for a 128-bit whole number. Use a graph with smaller numbers. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
rm_graphinv_poly out;
int32_t status = rm_graphinv_laplacian_characteristic_polynomial(&g, &out, NULL);
if (status != 0) return 1;
for (uint32_t i = 0; i <= out.degree; i++) printf(i ? " %lld" : "%lld", (long long)out.coefficients[i].lo);
printf("\n");
```

```text
0 -20000 66000 -94800 77640 -39882 13305 -2880 390 -30 1
```

- **Method:** Faddeev-LeVerrier recursion.

### `chromatic_polynomial`

- **In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

- **Call:**

  ```c
  int32_t rm_graphinv_chromatic_polynomial(const rm_graphinv_graph *g, rm_graphinv_poly *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 0 to 32 vertices. Not null. |
  | `out` | `rm_graphinv_poly *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. `out->degree` is the degree. `out->coefficients[k]` is the coefficient of `x^k`, as an `rm_graphinv_i128` (`hi * 2^64 + lo`). Entries above the degree are 0.
- **Errors:** None for a valid graph. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
rm_graphinv_poly out;
int32_t status = rm_graphinv_chromatic_polynomial(&g, &out, NULL);
if (status != 0) return 1;
for (uint32_t i = 0; i <= out.degree; i++) printf(i ? " %lld" : "%lld", (long long)out.coefficients[i].lo);
printf("\n");
```

```text
0 -704 2606 -4305 4275 -2861 1353 -455 105 -15 1
```

- **Method:** Deletion and contraction of edges.

### `chromatic_number`

- **In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

- **Call:**

  ```c
  int32_t rm_graphinv_chromatic_number(const rm_graphinv_graph *g, size_t *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 0 to 32 vertices. Not null. |
  | `out` | `size_t *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The whole number is in `*out`, as a `size_t`.
- **Errors:** None for a valid graph. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
size_t out;
int32_t status = rm_graphinv_chromatic_number(&g, &out, NULL);
if (status != 0) return 1;
printf("%zu\n", out);
```

```text
3
```

- **Method:** Search for the smallest number of colours that works.

### `tutte_polynomial`

- **In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

- **Call:**

  ```c
  int32_t rm_graphinv_tutte_polynomial(const rm_graphinv_graph *g, rm_graphinv_tutte *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph with 0 to 24 edges and at most 32 vertices. Not null. |
  | `out` | `rm_graphinv_tutte *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. `out->x_degree` and `out->y_degree` are the degrees. The coefficient of `x^i y^j` is `out->coefficients[i * 25 + j]`, a `uint64_t`. The step 25 is always the same.
- **Errors:** Returns a non-zero status of kind `invalid_input` when the graph has more than 24 edges. Give a graph with at most 24 edges. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
rm_graphinv_tutte out;
int32_t status = rm_graphinv_tutte_polynomial(&g, &out, NULL);
if (status != 0) return 1;
uint64_t sum = 0;
for (uint32_t i = 0; i <= out.x_degree; i++)
    for (uint32_t j = 0; j <= out.y_degree; j++) sum += out.coefficients[i * 25 + j];
printf("%u %u %llu\n", out.x_degree, out.y_degree, (unsigned long long)sum);
```

```text
9 6 2000
```

- **Method:** Deletion and contraction of edges.

### `matching_polynomial`

- **In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

- **Call:**

  ```c
  int32_t rm_graphinv_matching_polynomial(const rm_graphinv_graph *g, rm_graphinv_poly *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 0 to 32 vertices. Not null. |
  | `out` | `rm_graphinv_poly *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. `out->degree` is the degree. `out->coefficients[k]` is the coefficient of `x^k`, as an `rm_graphinv_i128` (`hi * 2^64 + lo`). Entries above the degree are 0.
- **Errors:** None for a valid graph. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
rm_graphinv_poly out;
int32_t status = rm_graphinv_matching_polynomial(&g, &out, NULL);
if (status != 0) return 1;
for (uint32_t i = 0; i <= out.degree; i++) printf(i ? " %lld" : "%lld", (long long)out.coefficients[i].lo);
printf("\n");
```

```text
-6 0 90 0 -145 0 75 0 -15 0 1
```

- **Method:** Recursion on edges and vertices.

### `perfect_matching_count`

- **In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

- **Call:**

  ```c
  int32_t rm_graphinv_perfect_matching_count(const rm_graphinv_graph *g, rm_graphinv_u128 *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 0 to 32 vertices. Not null. |
  | `out` | `rm_graphinv_u128 *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The count is in `out`, as an `rm_graphinv_u128` (`hi * 2^64 + lo`, no unit).
- **Errors:** None for a valid graph. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
rm_graphinv_u128 out;
int32_t status = rm_graphinv_perfect_matching_count(&g, &out, NULL);
if (status != 0) return 1;
printf("%llu\n", (unsigned long long)out.lo);
```

```text
6
```

- **Method:** Recursion on sets of vertices.

### `independence_polynomial`

- **In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

- **Call:**

  ```c
  int32_t rm_graphinv_independence_polynomial(const rm_graphinv_graph *g, rm_graphinv_poly *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 0 to 32 vertices. Not null. |
  | `out` | `rm_graphinv_poly *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. `out->degree` is the degree. `out->coefficients[k]` is the coefficient of `x^k`, as an `rm_graphinv_i128` (`hi * 2^64 + lo`). Entries above the degree are 0.
- **Errors:** None for a valid graph. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
rm_graphinv_poly out;
int32_t status = rm_graphinv_independence_polynomial(&g, &out, NULL);
if (status != 0) return 1;
for (uint32_t i = 0; i <= out.degree; i++) printf(i ? " %lld" : "%lld", (long long)out.coefficients[i].lo);
printf("\n");
```

```text
1 10 30 30 5
```

- **Method:** Recursion on vertices.

### `clique_polynomial`

- **In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

- **Call:**

  ```c
  int32_t rm_graphinv_clique_polynomial(const rm_graphinv_graph *g, rm_graphinv_poly *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 0 to 32 vertices. Not null. |
  | `out` | `rm_graphinv_poly *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. `out->degree` is the degree. `out->coefficients[k]` is the coefficient of `x^k`, as an `rm_graphinv_i128` (`hi * 2^64 + lo`). Entries above the degree are 0.
- **Errors:** None for a valid graph. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
rm_graphinv_poly out;
int32_t status = rm_graphinv_clique_polynomial(&g, &out, NULL);
if (status != 0) return 1;
for (uint32_t i = 0; i <= out.degree; i++) printf(i ? " %lld" : "%lld", (long long)out.coefficients[i].lo);
printf("\n");
```

```text
1 10 15
```

- **Method:** Recursion on vertices.

### `independence_number`

- **In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

- **Call:**

  ```c
  int32_t rm_graphinv_independence_number(const rm_graphinv_graph *g, size_t *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 0 to 32 vertices. Not null. |
  | `out` | `size_t *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The whole number is in `*out`, as a `size_t`.
- **Errors:** None for a valid graph. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
size_t out;
int32_t status = rm_graphinv_independence_number(&g, &out, NULL);
if (status != 0) return 1;
printf("%zu\n", out);
```

```text
4
```

- **Method:** Search over sets of vertices.

### `clique_number`

- **In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

- **Call:**

  ```c
  int32_t rm_graphinv_clique_number(const rm_graphinv_graph *g, size_t *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 0 to 32 vertices. Not null. |
  | `out` | `size_t *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The whole number is in `*out`, as a `size_t`.
- **Errors:** None for a valid graph. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
size_t out;
int32_t status = rm_graphinv_clique_number(&g, &out, NULL);
if (status != 0) return 1;
printf("%zu\n", out);
```

```text
2
```

- **Method:** Search over sets of vertices.

### `labeled_graph_count`

- **In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

- **Call:**

  ```c
  int32_t rm_graphinv_labeled_graph_count(size_t n, rm_graphinv_u128 *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | vertices | The number of vertices. | a count of vertices, from 0 to 16. Not null (not a pointer). |
  | `out` | `rm_graphinv_u128 *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The count is in `out`, as an `rm_graphinv_u128` (`hi * 2^64 + lo`, no unit).
- **Errors:** Returns a non-zero status of kind `invalid_input` when `n` is above 16. Give `n` in the range above. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
rm_graphinv_u128 out;
int32_t status = rm_graphinv_labeled_graph_count(10, &out, NULL);
if (status != 0) return 1;
printf("%llu\n", (unsigned long long)out.lo);
```

```text
35184372088832
```

- **Method:** The formula 2 to the power of n(n-1)/2.

### `connected_labeled_graph_count`

- **In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

- **Call:**

  ```c
  int32_t rm_graphinv_connected_labeled_graph_count(size_t n, rm_graphinv_u128 *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | vertices | The number of vertices. | a count of vertices, from 0 to 16. Not null (not a pointer). |
  | `out` | `rm_graphinv_u128 *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The count is in `out`, as an `rm_graphinv_u128` (`hi * 2^64 + lo`, no unit).
- **Errors:** Returns a non-zero status of kind `invalid_input` when `n` is above 16. Give `n` in the range above. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
rm_graphinv_u128 out;
int32_t status = rm_graphinv_connected_labeled_graph_count(10, &out, NULL);
if (status != 0) return 1;
printf("%llu\n", (unsigned long long)out.lo);
```

```text
34496488594816
```

- **Method:** A recurrence over the sizes of the pieces.

### `labeled_tree_count`

- **In plain words:** Tells you how many trees you can build on `n` named vertices.

- **Call:**

  ```c
  int32_t rm_graphinv_labeled_tree_count(size_t n, rm_graphinv_u128 *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | vertices | The number of vertices. | a count of vertices, from 0 to 28. Not null (not a pointer). |
  | `out` | `rm_graphinv_u128 *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The count is in `out`, as an `rm_graphinv_u128` (`hi * 2^64 + lo`, no unit).
- **Errors:** Returns a non-zero status of kind `invalid_input` when `n` is above 28. Give `n` in the range above. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
rm_graphinv_u128 out;
int32_t status = rm_graphinv_labeled_tree_count(10, &out, NULL);
if (status != 0) return 1;
printf("%llu\n", (unsigned long long)out.lo);
```

```text
100000000
```

- **Method:** Cayley's formula: n to the power of n-2.

### `unlabeled_graph_count`

- **In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

- **Call:**

  ```c
  int32_t rm_graphinv_unlabeled_graph_count(size_t n, rm_graphinv_u128 *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | vertices | The number of vertices. | a count of vertices, from 0 to 16. Not null (not a pointer). |
  | `out` | `rm_graphinv_u128 *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The count is in `out`, as an `rm_graphinv_u128` (`hi * 2^64 + lo`, no unit).
- **Errors:** Returns a non-zero status of kind `invalid_input` when `n` is above 16. Give `n` in the range above. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
rm_graphinv_u128 out;
int32_t status = rm_graphinv_unlabeled_graph_count(10, &out, NULL);
if (status != 0) return 1;
printf("%llu\n", (unsigned long long)out.lo);
```

```text
12005168
```

- **Method:** Counting by the cycle types of the renamings of vertices.

### `unlabeled_tree_count`

- **In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

- **Call:**

  ```c
  int32_t rm_graphinv_unlabeled_tree_count(size_t n, rm_graphinv_u128 *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | vertices | The number of vertices. | a count of vertices, from 0 to 84. Not null (not a pointer). |
  | `out` | `rm_graphinv_u128 *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The count is in `out`, as an `rm_graphinv_u128` (`hi * 2^64 + lo`, no unit).
- **Errors:** Returns a non-zero status of kind `invalid_input` when `n` is above 84. Give `n` in the range above. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
rm_graphinv_u128 out;
int32_t status = rm_graphinv_unlabeled_tree_count(10, &out, NULL);
if (status != 0) return 1;
printf("%llu\n", (unsigned long long)out.lo);
```

```text
106
```

- **Method:** Counting of rooted trees, then a correction for the root.

### `component_count`

- **In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

- **Call:**

  ```c
  int32_t rm_graphinv_component_count(const rm_graphinv_graph *g, size_t *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 0 to 32 vertices. Not null. |
  | `out` | `size_t *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The whole number is in `*out`, as a `size_t`.
- **Errors:** None for a valid graph. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
size_t out;
int32_t status = rm_graphinv_component_count(&g, &out, NULL);
if (status != 0) return 1;
printf("%zu\n", out);
```

```text
1
```

- **Method:** Search from each vertex that is not yet reached.

### `diameter`

- **In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

- **Call:**

  ```c
  int32_t rm_graphinv_diameter(const rm_graphinv_graph *g, size_t *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a connected graph, 1 to 32 vertices. Not null. |
  | `out` | `size_t *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The whole number is in `*out`, as a `size_t`.
- **Errors:** Returns a non-zero status of kind `no_value` when the graph has no vertices, or the graph is not connected. Give a connected graph with at least one vertex. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
size_t out;
int32_t status = rm_graphinv_diameter(&g, &out, NULL);
if (status != 0) return 1;
printf("%zu\n", out);
```

```text
2
```

- **Method:** Breadth-first search from each vertex.

### `radius`

- **In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

- **Call:**

  ```c
  int32_t rm_graphinv_radius(const rm_graphinv_graph *g, size_t *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a connected graph, 1 to 32 vertices. Not null. |
  | `out` | `size_t *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The whole number is in `*out`, as a `size_t`.
- **Errors:** Returns a non-zero status of kind `no_value` when the graph has no vertices, or the graph is not connected. Give a connected graph with at least one vertex. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
size_t out;
int32_t status = rm_graphinv_radius(&g, &out, NULL);
if (status != 0) return 1;
printf("%zu\n", out);
```

```text
2
```

- **Method:** Breadth-first search from each vertex.

### `wiener_index`

- **In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

- **Call:**

  ```c
  int32_t rm_graphinv_wiener_index(const rm_graphinv_graph *g, uint64_t *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a connected graph, 1 to 32 vertices. Not null. |
  | `out` | `uint64_t *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The whole number is in `*out`, as a `uint64_t`.
- **Errors:** Returns a non-zero status of kind `no_value` when the graph has no vertices, or the graph is not connected. Give a connected graph with at least one vertex. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
uint64_t out;
int32_t status = rm_graphinv_wiener_index(&g, &out, NULL);
if (status != 0) return 1;
printf("%llu\n", (unsigned long long)out);
```

```text
75
```

- **Method:** Breadth-first search from each vertex.

### `girth`

- **In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

- **Call:**

  ```c
  int32_t rm_graphinv_girth(const rm_graphinv_graph *g, size_t *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 0 to 32 vertices. Not null. |
  | `out` | `size_t *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The whole number is in `*out`, as a `size_t`.
- **Errors:** Returns a non-zero status of kind `no_value` when the graph has no cycle. Give a graph that has a cycle. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
size_t out;
int32_t status = rm_graphinv_girth(&g, &out, NULL);
if (status != 0) return 1;
printf("%zu\n", out);
```

```text
5
```

- **Method:** Breadth-first search from each vertex.

### `triangle_count`

- **In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

- **Call:**

  ```c
  int32_t rm_graphinv_triangle_count(const rm_graphinv_graph *g, uint64_t *out, rm_graphinv_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `const rm_graphinv_graph *` | vertices | The graph. Borrowed for the call. | a graph, 0 to 32 vertices. Not null. |
  | `out` | `uint64_t *` | none | Gets the result. The caller owns it. | Not null. |
  | `detail` | `rm_graphinv_error_detail *` | none | Gets the error detail. The caller owns it. | May be null. Else it is separate from all other arguments. |

- **Result:** The status. The whole number is in `*out`, as a `uint64_t`.
- **Errors:** None for a valid graph. A null pointer gives kind `null_pointer`.
- **Example:**

<!-- page-example -->
```c
uint64_t out;
int32_t status = rm_graphinv_triangle_count(&g, &out, NULL);
if (status != 0) return 1;
printf("%llu\n", (unsigned long long)out);
```

```text
0
```

- **Method:** Count of shared neighbours on each edge.

## Errors

](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. Roads and towns, computers and cables, or people and friendships are all graphs. The library counts and measures things in a graph. Engineers, scientists and students use it. Most answers are exact whole numbers, with no rounding. Here is one example. Take 4 towns in a ring, joined by 4 roads. The library tells you that there are 4 ways to keep all towns joined with only 3 roads. It also tells you that the two farthest towns are 2 roads apart.

This library gives you these functions in C. It is a thin C layer over the Rust library. It has no formulas of its own: the results are the Rust results. The header is [`capi/include/ricemath_graphinv.h`](https://github.com/ricemath/ricemath-graph-invariants/blob/main/capi/include/ricemath_graphinv.h). The header also works in C++.

## Number types

- `size_t` for counts and lengths, `uint64_t` for the larger whole numbers, `double` and `float` for spectra.
- `rm_graphinv_u128` and `rm_graphinv_i128` hold `hi * 2^64 + lo`. The signed type uses two's complement. Read a small value from `lo` when `hi` is 0.
- `rm_graphinv_poly` has `degree` and 33 coefficients. `rm_graphinv_tutte` has two degrees and 625 coefficients. `rm_graphinv_graph` has `n` and 32 adjacency rows.
- Pointers: all pointers must be non-null, even at length 0. Only `detail` may be null. The caller owns every output and every detail struct. The library allocates nothing and keeps nothing. Returned strings are static: never free them.

## Accuracy

Exact results have no error. They are whole numbers, and a result that is too big for 128 bits is an error.
Spectra are decimal numbers. The checks compare each spectrum with an independent reference calculation.
The allowed error is k × epsilon × max(1, the largest absolute reference eigenvalue), where epsilon is the rounding step of the type. The largest k is 64.
The `double` and `float` spectra have the same bits at each precision. These are measurements on test graphs, not a promise for every graph.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-graph-invariants/blob/main/CHANGELOG.md).

### Unreleased

These changes are in the repository. No package registry has them yet.

- C library in `capi/`: static and shared library, a header file, every function, and spectra in `f64` and `f32`. Build it from a checkout.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-graph-invariants/issues).

## Ownership and concurrency per member

The first row whose names or `prefix*` pattern match a public member states its rule.
`tests/sverif.rs` (`example_census`) checks that every public member matches a row.

| Members | Ownership | Concurrency |
|---|---|---|
| `RM_GRAPHINV_*` | Compile-time macros; nothing to own or free. | Constants; usable from any thread. |
| `rm_graphinv_version`, `rm_graphinv_error_kind`, `rm_graphinv_error_kind_name` | Returned strings are static and owned by the library; never free them. `rm_graphinv_error_kind` returns a plain integer. | Pure; any thread at any time. |
| `rm_graphinv_graph`, `rm_graphinv_i128`, `rm_graphinv_u128`, `rm_graphinv_poly`, `rm_graphinv_tutte`, `rm_graphinv_error_detail` | Plain caller-owned structs; the library keeps no pointer to them after a call returns. | Many threads may read one struct; a struct written as an output or detail belongs to one call in progress. |
| `rm_graphinv_*` (graph constructors and invariant functions) | Inputs are borrowed for the call only; outputs and the detail struct are caller-owned and written before return; nothing is allocated or kept. | Reentrant with no shared state; concurrent calls are safe when each call has its own outputs and detail. |

## Technical notes

.

### Names and layouts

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

### Constructors and functions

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
constructor size limits, see the [Rust graph API](https://github.com/ricemath/ricemath-graph-invariants/blob/main/src/graph.rs).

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
through C; see the [Rust function table](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### Constructors and functions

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
constructor size limits, see the [Rust graph API](https://github.com/ricemath/ricemath-graph-invariants/blob/main/src/graph.rs).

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
through C; see the [Rust function table](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md).

### Constructors and functions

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
constructor size limits, see the [Rust graph API](https://github.com/ricemath/ricemath-graph-invariants/blob/main/src/graph.rs).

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
through C; see the [Rust function table](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
