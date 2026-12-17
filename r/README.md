# graphinv for R

This folder holds an R package. It lets you compute invariants of small graphs (up to 32 vertices)
from R: polynomials, spectra, counts, distances and more. The work is done by the C library in
`capi/` of this repository. The package is not published.

## Build and test

1. Build the C library: `cargo build --release -p ricemath-graph-invariants-capi`.
2. Run `bash r/run_tests.sh` from the repository root. It needs R and the package `testthat`
   (in `$HOME/.local/rlang/bin` or on your `PATH`).

The script installs the package into `target/r-lib`. To install it by hand, set
`RICEMATH_CAPI_INCLUDE` to the folder `capi/include` and `RICEMATH_CAPI_LIB` to the file
`libricemath_graph_invariants_capi.a`, then run `R CMD INSTALL r`.

## Use

```r
library(graphinv)
g <- graph_petersen()
chromatic_number(g)          # 3
spanning_tree_count(g)       # "2000"
adjacency_spectrum(g)        # eigenvalues, smallest first
tutte_polynomial(graph_cycle(4))
```

A graph is a plain numeric vector that the `graph_*` functions make. Build one with
`graph_path(n)`, `graph_cycle(n)`, `graph_complete(n)`, `graph_star(n)`, `graph_wheel(n)`,
`graph_hypercube(d)`, `graph_grid(r, c)`, `graph_complete_bipartite(a, b)`, `graph_petersen()`,
`graph_empty(n)` or `graph_from_edges(n, edges)`. Vertices count from 0.

Large whole numbers do not fit an R number, so they come back as text in decimal digits
(for example `"2000"`). A polynomial comes back as a text vector of coefficients, from the
constant term up. The Tutte polynomial comes back as the two degrees, then the coefficients in rows.

## Errors

When the C library rejects the input (for example a graph with more than 32 vertices, or an edge
that names a vertex that does not exist), the function raises an R error of class `graphinv_error`.
The error holds `kind`, `kind_name`, `field` and `reason`. The R session goes on.
`graphinv_try(name, graph, args)` returns the status and the error as a list and never raises.

## Tests

The tests replay the repository fixtures (`tests/fixtures/exact.tsv`, `values.tsv` and
`values_f32.tsv`), check error kinds, and run every function of the C library.

Licence: MIT or Apache-2.0, as the rest of the repository.
