# ricemath-graph-invariants C library

Stateless C99 interface (`capi/include/ricemath_graphinv.h`) to `ricemath-graph-invariants` for simple undirected graphs of at most 32 vertices. It allocates nothing and supports `no_std` static builds.

Build from the repository root with:

```sh
cargo build --release -p ricemath-graph-invariants-capi
```

Read the full user documentation and function reference in [`docs/c-api.md`](../docs/c-api.md).

## Number types

- `size_t` for counts and lengths, `uint64_t` for 64-bit whole numbers, `double` and `float` for spectra, and `rm_ratio { int64_t num; int64_t den; }` for exact signed ratios.
- `rm_graphinv_u128` and `rm_graphinv_i128` hold `hi * 2^64 + lo` (`hi` uses two's complement when signed).
- `rm_graphinv_graph`, `rm_graphinv_poly`, `rm_graphinv_tutte`, and `rm_graphinv_error_detail` are plain caller-owned structs; every pointer except `detail` must be non-null.

For numeric functions that have number forms in [`docs/number-forms.tsv`](../docs/number-forms.tsv), the C library follows four forms:

- Plain `rm_graphinv_NAME` uses `double`: for example, `rm_graphinv_adjacency_spectrum(&g, out_f64, 2, &count, NULL)` on a 2-vertex path writes `-1.0, 1.0` and `count = 2` (and for a scalar numeric function, `rm_graphinv_name(0.5, &out_f64, NULL)` writes `0.5`).
- `rm_graphinv_NAME_f32` takes and gives `float`: for example, `rm_graphinv_adjacency_spectrum_f32(&g, out_f32, 2, &count, NULL)` on a 2-vertex path writes `-1.0f, 1.0f` and `count = 2`. When rounded from `double` (`rm_graphinv_name_f32(0.5f, &out_f32, NULL)` -> `0.5f`), a finite result above the range of `float` returns `no_value`.
- `rm_graphinv_NAME_ratio` takes `rm_ratio { int64_t num; int64_t den; }` for each real parameter. An exact formula writes an `rm_ratio` (`rm_graphinv_name_ratio((rm_ratio){1, 2}, &out_ratio, NULL)` -> `{1, 2}`) and returns `no_value` when the reduced numerator or denominator does not fit in `int64_t`. A rounded ratio form rounds `num / den` once to `double` (`0.5`), returns `invalid_input` for a denominator of `0`, and returns `invalid_input` for an integer above `2^53` that `double` cannot hold.
- `rm_graphinv_NAME_i64` takes `int64_t` for each real parameter and gives the same output type as `_ratio` (`rm_graphinv_name_i64(3, &out_ratio, NULL)` -> `{3, 1}` when exact, or `3.0` when rounded). It is necessary because C converts an `int64_t` argument to `double` with no warning, losing precision above `2^53` (`9007199254740993` silently becomes `9007199254740992.0`); `_i64` keeps exact values or returns `invalid_input` instead of rounding silently. An `int32_t` goes into `_i64` with no loss.

Functions without these forms: in this library, the four spectrum functions take a discrete graph (`rm_graphinv_graph`, no real-number parameter) and already provide native `double` and `_f32` (`float`) output forms, so they have no `_ratio` or `_i64` form. All other graph constructors, polynomials, counts and distance functions take only discrete graphs and integer counts with no real-number parameter, so they have no `_ratio`, `_i64` or rounded `_f32` form (some exact functions also provide `_f32` ABI twins with identical exact integer or graph layouts). Any function whose input is a list, array or structure keeps only the forms that need no allocation by the library.

Copyright (c) 2026 Kevin J. Rice. Licensed under `MIT OR Apache-2.0`.
