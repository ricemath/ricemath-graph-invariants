# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: the bitset `Graph` (at most 32 vertices) with its builders and edits, the exact result
  types `IntPoly` and `TuttePoly`, `Error`, the sealed `Float` trait (f32, f64, libm), the cyclic
  Jacobi method.
- `spectrum` (`adjacency_spectrum`, `laplacian_spectrum`, `signless_laplacian_spectrum`,
  `normalized_laplacian_spectrum`) and `trees` (`spanning_tree_count`, exact by modular determinants).
  Unit tests and the replay of every fixture row.
- Stub modules and specs for the other 22 functions; fixtures for all 27 functions (exact integers in
  `exact.tsv`, spectra in `values.tsv` and `values_f32.tsv`); fixture, spec and lint checks in the gate.
