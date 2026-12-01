# GRAPHINV-CHROMATIC-POLYNOMIAL

Implement `chromatic_polynomial` and `chromatic_number` in `src/chromatic.rs` by deletion-contraction on `Graph` (empty graph `k^n`, complete graph the falling factorial, otherwise `P(G-e) - P(G/e)` on the first edge). Coefficients stay in `IntPoly` with checked `i128` arithmetic. Prove the fixtures and the closed forms in `tests/chromatic.rs`, then set `status: implemented` in `spec/chromatic.yaml`.

- Read the stub, spec, `IntPoly`, `Graph` edits, and the metric replay tests. Next: write the tests and the functions.
- Wrote `src/chromatic.rs`, `tests/chromatic.rs`, and set the spec status to implemented. Next: clippy, then `cargo test --test chromatic`.
