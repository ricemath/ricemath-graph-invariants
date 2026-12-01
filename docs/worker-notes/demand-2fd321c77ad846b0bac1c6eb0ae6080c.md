# GRAPHINV-TUTTE-POLYNOMIAL

Implement `tutte_polynomial` by deletion-contraction on a stack multigraph of at most 24 edges, as `src/tutte.rs` specifies. Write `tests/tutte.rs` (fixture replay 35/2 plus route P) and set `spec/tutte.yaml` to implemented. No other files.

Checked the recurrence against `exact.tsv` in a scratch Python copy of the same reductions (loops factor `y`, bridges factor `x`, otherwise delete plus contract) before writing Rust.
