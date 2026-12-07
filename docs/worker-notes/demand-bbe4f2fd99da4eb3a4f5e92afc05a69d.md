# Worker notes: GRAPHINV-SVERIF-FIX-R2-3-BOUNDARY-MATRIX

Plan: add three test groups to tests/sverif.rs: boundary_matrix (predecessor/boundary/successor of each
D3 limit), paired_invalid_order (two bad args give the documented first error), float_member_specials
(NaN, infinities, zeros, subnormals for f32 and every Float member). Tests only; run tools/gate.sh.

- start: read AGENTS.md, dod.md D3, tests/sverif.rs.
- read src limits (graph builders, families check_n, tutte 24, domination 24, line graph 32).
- wrote boundary_matrix, paired_invalid_order, float_member_specials; first run: from_usize saturates
  at u32::MAX (documented), not the `as` cast; fixed the test to the documented contract.
- 13/13 sverif tests pass in 4 s debug; next: tools/gate.sh.
