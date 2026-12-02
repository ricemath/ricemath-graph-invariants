# Changelog

## Unreleased

- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_graphinv.h`, every function, spectra in f64 and f32, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/graph-invariants`, private, not published); exact integers as BigInt; every fixture row replays under Node with the words of the native build.
- Python package `python/ricemath_graph_invariants` (ctypes over the C library, standard library only, not published); every fixture row replays with the words of the Rust core.

## 0.1.0

Prepared for the owner's first publish; publication remains disabled.

- Shared API: `Graph` (at most 32 vertices), builders and edits, `IntPoly`, `TuttePoly`,
  `Error`, sealed `Float` for f32 and f64, and `VERSION`.
- `spectrum`: `adjacency_spectrum`, `laplacian_spectrum`, `signless_laplacian_spectrum`,
  `normalized_laplacian_spectrum`, using cyclic Jacobi iteration and libm square roots.
- `trees`: `spanning_tree_count`, exact by modular determinants.
- `charpoly`: `characteristic_polynomial`, `laplacian_characteristic_polynomial`.
- `chromatic`: `chromatic_polynomial`, `chromatic_number`.
- `tutte`: `tutte_polynomial`, for at most 24 edges.
- `matching`: `matching_polynomial`, `perfect_matching_count`.
- `independence`: `independence_polynomial`, `clique_polynomial`, `independence_number`,
  `clique_number`.
- `families`: `labeled_graph_count`, `connected_labeled_graph_count`, `labeled_tree_count`,
  `unlabeled_graph_count`, `unlabeled_tree_count`.
- `metric`: `component_count`, `diameter`, `radius`, `wiener_index`, `girth`, `triangle_count`.
- All 27 invariant functions re-exported at the crate root; no allocation or unsafe code;
  no_std support and checked integer arithmetic.
- Independent generated fixtures, specs, property tests and a reproducible validation report
  (`examples/validation_report.rs`, `docs/validation-report.json`). README records agreement.
- Offline gate checks fixtures, specs, lint standard v1, formatting, tests in both feature modes,
  report reproducibility and documentation; microcontroller build when its target is installed.
- Dual MIT OR Apache-2.0 licence, provenance and citation metadata.
