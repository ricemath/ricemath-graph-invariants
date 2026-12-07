# Worker notes: GRAPHINV-SVERIF-FIX-R2-3-BOUNDARY-MATRIX

Plan: add three test groups to tests/sverif.rs: boundary_matrix (predecessor/boundary/successor of each
D3 limit), paired_invalid_order (two bad args give the documented first error), float_member_specials
(NaN, infinities, zeros, subnormals for f32 and every Float member). Tests only; run tools/gate.sh.

- start: read AGENTS.md, dod.md D3, tests/sverif.rs.
