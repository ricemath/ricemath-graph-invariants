KEY_TAIL: SVERIF-FIX-R2-1-RUSTDOC-CITATIONS
TITLE: Add citation and number-type lines to public rustdoc
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the open part of F1 (D6.1, D6.3). Every public function rustdoc states its citation (or the citation status of its spec) and its number-type rule; the characteristic polynomial functions in src/charpoly.rs state the exact-integer exemption. Copy citation text and locators from spec/*.yaml only; do not invent a locator or mark unread text as read. No ignored tests to turn on. No behavior change.
Files it may change: src/ (rustdoc comments only), tests/fn_docs.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public function of src/, when tests/fn_docs.rs rustdoc_citation_status runs, then each rustdoc names a citation or an explicit unresolved status that matches its spec.
2. Given the integer-result functions of src/charpoly.rs, when tests/fn_docs.rs rustdoc_number_type_rule runs, then each rustdoc states the exact-integer type rule.
3. Given the head, when src/ is compared with the base, then only `///` and `//!` lines changed.

KEY_TAIL: SVERIF-FIX-R2-2-FRESH-ROUTES-S-X
TITLE: Rerun fresh subset and upstream routes for module statements
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F2/F3 parts of D2.1 to D2.19. Add the separate subset/edge-subset route S and the numpy route X to the fresh rows for every module of D2, with 3 to 6 inputs per function and the endpoint regimes of dod.md. Keep route O as is (recheck 1 reproduced it exactly). No ignored tests to turn on.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh TSV, when tests/sverif.rs fresh_route_s_agrees runs, then each D2 module has route S values equal to route O.
2. Given the fresh TSV, when tests/sverif.rs fresh_f64 and fresh_f32 run, then every row with an x value meets its k bound.
3. Given the generator, when it runs twice, then the TSV is byte-identical.

KEY_TAIL: SVERIF-FIX-R2-3-BOUNDARY-MATRIX
TITLE: Complete paired-invalid and special-value boundary matrix
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F3 parts of D3.1 to D3.20 (except D3.3 and D3.7) and D2.19. For each function, test predecessor, boundary and successor of each limit, paired-invalid argument order, the full f32 sentinel matrix and every Float member special value. No ignored tests to turn on.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each limit of dod.md D3, when tests/sverif.rs boundary_matrix runs, then predecessor and boundary succeed and successor gives the documented error.
2. Given two invalid arguments, when tests/sverif.rs paired_invalid_order runs, then the documented first error is returned.
3. Given f32 and every Float member, when tests/sverif.rs float_member_specials runs, then the documented bits hold for NaN, infinities, zeros and subnormals.

KEY_TAIL: SVERIF-FIX-R2-4-PROPERTY-ROUTES
TITLE: Run route P identities on fresh graphs
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F3 parts of D4.1 to D4.20 (except D4.13 and D4.15). Apply every conjunct of each D4 identity to the fresh graphs of tests/sverif/generated/fresh_points.tsv. No ignored tests to turn on.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh graphs, when tests/sverif.rs fresh_property_identities runs, then every conjunct of D4.1 to D4.20 holds for each graph.
2. Given the test, when it runs, then it finishes in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R2-5-BINDING-EXT-REPLAY
TITLE: Replay extension functions in wasm, cgo and ctypes
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F2/F3 parts of D5.1 to D5.18 and D6.2/D6.6. Extend the replay of the present bindings to the 34 extension functions listed in docs/sverif/report.md (C: the five characteristic/walk functions), compare with oracle columns, and add injected panic/unknown error checks where a test hook exists. Add no API function. No ignored tests to turn on.
Files it may change: capi/tests/, wasm/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the extension fixture rows, when capi/tests/replay.rs, wasm/tests/replay.mjs, go/cgo/graphinvariantscgo_test.go and python/tests/test_replay.py run, then every extension function present in the binding matches the oracle columns.
2. Given the boundary kinds 3, 4, 5 and 100, when each binding triggers or injects them, then the documented diagnostic is returned.
3. Given each binding inventory, when the example census runs, then every public member has a run example.
