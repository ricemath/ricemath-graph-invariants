# Release verification report

Grade **B**: no numerical defect was reproduced. Documentation and verification gaps prevent A; SKIPPED never means yes. This is a bounded audit, not a proof of all inputs.

Base: `b384a8264a583b1e6f1760b35b6c3f91a401281a`; date: 2026-12-06. Scope: all 118 numbered statements in dod.md, including the expanded 61-function API. Implementation and protected paths are unchanged. No board read, service access, network, publication or Petri change occurred.

Evidence: `python3 -I tools/check_specs.py` reports 18 specs, 61 functions, 61 implemented; `python3 -I tools/lint/check_fn_docs.py` reports public function rustdoc sections: ok. Section presence alone does not establish documentation completeness. cargo public-api is not installed: fallback is src/lib.rs pub use inventory plus public module signatures/spec comparison.

Fresh generation used cached mpmath 1.4.1 (60 digits), with system numpy recorded in the TSV header. This differs from the seed mpmath 1.3.0 pin; exact routes use Python integers/fractions. No upstream source code was read. Optional imports unavailable to route X are omitted when loading the unchanged oracle definitions; no expected values come from the crate. The generator excludes existing fixture graph/argument pairs, including tests/data. Graph labels and integer arguments are exactly representable in both floats. All 174 rows are committed in tests/sverif/generated/fresh_points.tsv; their complete input tuples and O/X values are the numerical evidence. Each precision has a mirror-derived power-of-two k (32 minimum, 64 maximum), independent of Rust results.

Focused commands: `cargo test --offline --locked -j 2 --test sverif` initially reported `4 passed; 0 failed; 0 ignored`, 0.29 s. `cargo test --offline --test sverif -- --ignored` reported `0 passed; 0 failed; 0 ignored`, 4 filtered out. There are no C/D/F findings and thus no ignored defect tests; no fabricated failing test is included. Final rerun outcomes follow below.

| ID | Result | Evidence / limitation |
|---|---|---|
| D1.1 | yes | src/lib.rs exports; tests/fixtures.rs and Rust consumers compile Graph, Edges, Float, Error, both polynomials and constants. |
| D1.2 | SKIPPED | F3: src/float.rs seals f32/f64 and defines every member; no external compile-fail consumer was executed. |
| D1.3 | yes | src/graph.rs builders; graph unit tests and tests/mutants_1_trees_graph.rs exercise named families. |
| D1.4 | yes | src/graph.rs Graph/Edges implementations and graph unit tests cover edits and edge enumeration. |
| D1.5 | yes | src/poly.rs checked evaluations and coefficient methods; its unit tests exercise overflow/layout. |
| D1.6 | yes | spec/charpoly.yaml signatures checked by tools/check_specs.py; tests/charpoly.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.7 | yes | spec/charpoly_more.yaml signatures checked by tools/check_specs.py; tests/charpoly_more.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.8 | yes | spec/charpoly_seidel.yaml signatures checked by tools/check_specs.py; tests/charpoly_seidel.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.9 | yes | spec/chromatic.yaml signatures checked by tools/check_specs.py; tests/chromatic.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.10 | yes | spec/chromatic_more.yaml signatures checked by tools/check_specs.py; tests/chromatic_more.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.11 | yes | spec/domination.yaml signatures checked by tools/check_specs.py; tests/domination.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.12 | yes | spec/families.yaml signatures checked by tools/check_specs.py; tests/families.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.13 | yes | spec/families_euler.yaml signatures checked by tools/check_specs.py; tests/families_euler.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.14 | yes | spec/families_more.yaml signatures checked by tools/check_specs.py; tests/families_more.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.15 | yes | spec/independence.yaml signatures checked by tools/check_specs.py; tests/independence.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.16 | yes | spec/matching.yaml signatures checked by tools/check_specs.py; tests/matching.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.17 | yes | spec/matching_more.yaml signatures checked by tools/check_specs.py; tests/matching_more.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.18 | yes | spec/metric.yaml signatures checked by tools/check_specs.py; tests/metric.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.19 | yes | spec/metric_more.yaml signatures checked by tools/check_specs.py; tests/metric_more.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.20 | yes | spec/spectrum.yaml signatures checked by tools/check_specs.py; tests/spectrum.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.21 | yes | spec/trees.yaml signatures checked by tools/check_specs.py; tests/trees.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.22 | yes | spec/tutte.yaml signatures checked by tools/check_specs.py; tests/tutte.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.23 | yes | spec/tutte_more.yaml signatures checked by tools/check_specs.py; tests/tutte_more.rs compiles typed calls and replay assertions (module exports, not necessarily root re-exports). |
| D1.24 | SKIPPED | F3: approved upstream documentation census unavailable; NetworkX not used or read; its current installation was not established. |
| D1.25 | yes | Recheck 1, closed: PLAN.md DISC-9 item 3 and the later-work list now name unlabeled connected graphs/forests and the flow/reliability polynomials as extensions; tests/fn_docs.rs scope_consistency passes. Old text: PLAN.md still defers flow, reliability and unlabeled connected graphs; implemented extension specs contradict that prose. |
| D1.26 | yes | Stub scan for todo!, unimplemented! and panic! found no matches (exit 1); check_specs: 61 implemented. |
| D1.27 | yes | Cargo.toml: libm only, no dev-dependencies; src/lib.rs forbids unsafe; gate checks std and no_std; fixed arrays in core. |
| D2.1 | SKIPPED | F3: fresh_f32/fresh_f64 compare all four matrices on eight fresh graphs, including normalized isolates; independent eighe route S was not rerun. No wrong result observed. |
| D2.2 | SKIPPED | F2/F3: tests/trees.rs checks existing independent fixtures; the full fresh O/S/X input campaign required by this statement is incomplete. No wrong result observed. |
| D2.3 | SKIPPED | F2/F3: tests/charpoly.rs checks existing independent fixtures; the full fresh O/S/X input campaign required by this statement is incomplete. No wrong result observed. |
| D2.4 | SKIPPED | F2/F3: tests/charpoly_more.rs checks existing independent fixtures; the full fresh O/S/X input campaign required by this statement is incomplete. No wrong result observed. |
| D2.5 | SKIPPED | F2/F3: tests/charpoly_seidel.rs checks existing independent fixtures; the full fresh O/S/X input campaign required by this statement is incomplete. No wrong result observed. |
| D2.6 | SKIPPED | F2/F3: tests/chromatic.rs checks existing independent fixtures; the full fresh O/S/X input campaign required by this statement is incomplete. No wrong result observed. |
| D2.7 | SKIPPED | F2/F3: tests/chromatic_more.rs checks existing independent fixtures; the full fresh O/S/X input campaign required by this statement is incomplete. No wrong result observed. |
| D2.8 | SKIPPED | F2/F3: tests/tutte.rs checks existing independent fixtures; the full fresh O/S/X input campaign required by this statement is incomplete. No wrong result observed. |
| D2.9 | SKIPPED | F2/F3: tests/tutte_more.rs checks existing independent fixtures; the full fresh O/S/X input campaign required by this statement is incomplete. No wrong result observed. |
| D2.10 | SKIPPED | F3: fresh matching recursion is replayed on eight graphs; tests/matching.rs checks existing O/X rows. Fresh independent edge-subset route S was not rerun. |
| D2.11 | SKIPPED | F2/F3: tests/matching_more.rs checks existing independent fixtures; the full fresh O/S/X input campaign required by this statement is incomplete. No wrong result observed. |
| D2.12 | SKIPPED | F3: fresh independence/clique recursions are replayed on eight graphs; fresh separate subset-census route S was not rerun. |
| D2.13 | SKIPPED | F2/F3: tests/domination.rs checks existing independent fixtures; the full fresh O/S/X input campaign required by this statement is incomplete. No wrong result observed. |
| D2.14 | SKIPPED | F2/F3: tests/families.rs checks existing independent fixtures; the full fresh O/S/X input campaign required by this statement is incomplete. No wrong result observed. |
| D2.15 | SKIPPED | F2/F3: tests/families_more.rs checks existing independent fixtures; the full fresh O/S/X input campaign required by this statement is incomplete. No wrong result observed. |
| D2.16 | SKIPPED | F2/F3: tests/families_euler.rs checks existing independent fixtures; the full fresh O/S/X input campaign required by this statement is incomplete. No wrong result observed. |
| D2.17 | SKIPPED | F2/F3: tests/metric.rs checks existing independent fixtures; the full fresh O/S/X input campaign required by this statement is incomplete. No wrong result observed. |
| D2.18 | SKIPPED | F2/F3: tests/metric_more.rs checks existing independent fixtures; the full fresh O/S/X input campaign required by this statement is incomplete. No wrong result observed. |
| D2.19 | SKIPPED | F3: checked arithmetic inspected and existing overflow rows replayed; new exhaustive intermediate-overflow campaign unavailable. |
| D2.20 | yes | src/eigen.rs MAX_SWEEPS=64, T norm/off sums and eps-squared criterion; src/trees.rs modular determinant/CRT; tests/trees.rs. |
| D3.1 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D3.2 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D3.3 | yes | tests/spectrum.rs types_and_slices and sverif sentinels_and_short_outputs; empty rows in spectral fixtures. |
| D3.4 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D3.5 | SKIPPED | F3: sverif sentinels_and_short_outputs passes all listed f64 sentinels and tail-bit checks; full f32 sentinel matrix absent. |
| D3.6 | SKIPPED | F3: src/float.rs inspected; a complete special-value matrix for every trait member is not present. |
| D3.7 | yes | tests/spectrum.rs replay_f32/replay_f64 and fresh_f32/fresh_f64 use separate epsilons and independently measured bounds. |
| D3.8 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D3.9 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D3.10 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D3.11 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D3.12 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D3.13 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D3.14 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D3.15 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D3.16 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D3.17 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D3.18 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D3.19 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D3.20 | SKIPPED | F3: existing module replay includes limits/errors; the complete paired-invalid and predecessor/boundary/successor matrix in dod.md has not been demonstrated independently. |
| D4.1 | SKIPPED | F3: tests/independence.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.2 | SKIPPED | F3: tests/spectrum.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.3 | SKIPPED | F3: tests/spectrum.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.4 | SKIPPED | F3: tests/trees.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.5 | SKIPPED | F3: tests/charpoly.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.6 | SKIPPED | F3: tests/charpoly_more.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.7 | SKIPPED | F3: tests/charpoly_seidel.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.8 | SKIPPED | F3: tests/chromatic.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.9 | SKIPPED | F3: tests/chromatic_more.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.10 | SKIPPED | F3: tests/tutte.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.11 | SKIPPED | F3: tests/tutte_more.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.12 | SKIPPED | F3: tests/matching.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.13 | yes | tests/matching_more.rs identities and check_matching validate disjoint returned edges, perfect-matching equivalence, Hosoya recurrence and edge-cover identity on paths, complete graphs and stars; gate reruns these. |
| D4.14 | SKIPPED | F3: tests/independence.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.15 | yes | tests/domination.rs family_identities checks gamma<=i<=alpha, tau+alpha=n, odd D(G,1), complete/edgeless/path/cycle formulas for n=0..10. |
| D4.16 | SKIPPED | F3: tests/families_more.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.17 | SKIPPED | F3: tests/families_euler.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.18 | SKIPPED | F3: tests/metric.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.19 | SKIPPED | F3: tests/metric_more.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D4.20 | SKIPPED | F3: tests/metric_more.rs contains route P identities; the additional fresh graphs and every conjunct requested by dod.md were not all exercised. |
| D5.1 | SKIPPED | F2/F3: capi/tests/replay.rs (27 base plus 29 extension functions compared with core); complete fresh cross-binding replay required by this statement is absent; existing fixture replay remains enabled. |
| D5.2 | SKIPPED | F2/F3: capi/tests/replay.rs (27 base plus 29 extension functions compared with core); complete fresh cross-binding replay required by this statement is absent; existing fixture replay remains enabled. |
| D5.3 | SKIPPED | F2/F3: capi/tests/replay.rs (27 base plus 29 extension functions compared with core); complete fresh cross-binding replay required by this statement is absent; existing fixture replay remains enabled. |
| D5.4 | SKIPPED | F2/F3: capi/tests/replay.rs (27 base plus 29 extension functions compared with core); complete fresh cross-binding replay required by this statement is absent; existing fixture replay remains enabled. |
| D5.5 | SKIPPED | F2/F3: capi/tests/replay.rs (27 base plus 29 extension functions compared with core); complete fresh cross-binding replay required by this statement is absent; existing fixture replay remains enabled. |
| D5.6 | SKIPPED | F3: capi/tests/mutants_1_build.rs through mutants_7_build.rs and threads.rs cover graph validation/detail isolation; public panic/unknown injection not demonstrated. |
| D5.7 | SKIPPED | F2/F3: wasm/tests/replay.mjs (27 base functions); complete fresh cross-binding replay required by this statement is absent; existing fixture replay remains enabled. |
| D5.8 | SKIPPED | F2/F3: wasm/tests/replay.mjs limits fixture indices to 11..37; extension generic entries and kinds 3/4/5/100 lack complete replay. |
| D5.9 | SKIPPED | F2/F3: go/replay_test.go, go/cgo/graphinvariantscgo_test.go (61 callable ports); complete fresh cross-binding replay required by this statement is absent; existing fixture replay remains enabled. |
| D5.10 | SKIPPED | F2/F3: go/replay_test.go, go/cgo/graphinvariantscgo_test.go (61 callable ports); complete fresh cross-binding replay required by this statement is absent; existing fixture replay remains enabled. |
| D5.11 | SKIPPED | F2/F3: go/replay_test.go, go/cgo/graphinvariantscgo_test.go (61 callable ports); complete fresh cross-binding replay required by this statement is absent; existing fixture replay remains enabled. |
| D5.12 | SKIPPED | F2/F3: go/replay_test.go, go/cgo/graphinvariantscgo_test.go (61 callable ports); complete fresh cross-binding replay required by this statement is absent; existing fixture replay remains enabled. |
| D5.13 | SKIPPED | F2/F3: go/cgo/graphinvariantscgo_test.go (27 base functions); complete fresh cross-binding replay required by this statement is absent; existing fixture replay remains enabled. |
| D5.14 | SKIPPED | F2/F3: go/cgo/graphinvariantscgo_test.go (27 base functions); complete fresh cross-binding replay required by this statement is absent; existing fixture replay remains enabled. |
| D5.15 | SKIPPED | F3: go/cgo/graphinvariantscgo_test.go: Go TestErrors and cgo checkErrors cover invalid input/NoValue; cgo null/panic/unknown mappings lack injected checks. |
| D5.16 | SKIPPED | F2/F3: python/tests/test_replay.py (27 base functions); complete fresh cross-binding replay required by this statement is absent; existing fixture replay remains enabled. |
| D5.17 | SKIPPED | F3: Python test_errors and test_missing_library exercise core kinds and library absence; test_boundary_kinds in python/tests/test_functions.py now triggers kind 3 (null g, code 259) and injects kinds 4/5 through check; ctypes core-oracle parity stays in test_replay.py. Row stays SKIPPED: no public panic injection. |
| D5.18 | SKIPPED | F3: capi/tests/replay.rs, wasm/tests/replay.mjs: present C, wasm, Go, cgo and ctypes inventoried; absent pyo3/SIMD exempt. Open-row evidence cannot be obtained without prohibited service access; do not infer a C defect. |
| D6.1 | no | F1 open (recheck 1): no src/ line changed since the first check; the seidel_characteristic_polynomial rustdoc in src/charpoly.rs (Usage, Errors, Examples, See also) still has no citation. Old text: e.g. src/charpoly.rs characteristic_polynomial rustdoc has range/errors/example but no citation; extension docs often omit the exact-integer type exemption. |
| D6.2 | SKIPPED | F3: Rust doctests and binding examples run in gate; no per-item example census for every binding member. |
| D6.3 | no | F1 open (recheck 1): the seidel_characteristic_polynomial rustdoc still states no exact-integer type rule. Old text: src/spectrum.rs module documents T arithmetic; src/charpoly.rs seidel_characteristic_polynomial does not explicitly state the exact-integer exemption from D45. |
| D6.4 | yes | Recheck 1, closed: the PLAN.md later-work contradiction is removed (see D1.25); tests/fn_docs.rs scope_consistency and public_contract_fields pass. Old text: public method caps and isolated normalized convention are documented, but PLAN.md later-work prose contradicts implemented extensions. |
| D6.5 | yes | Recheck 1, closed: spec/matching_more.yaml now marks Matching Theory as unresolved (not listed in PROVENANCE.md, not read), locator missing, read none; tests/fn_docs.rs provenance_consistency passes. Old text: spec/matching_more.yaml cites Matching Theory, which is absent from PROVENANCE.md; read:none/missing retained, no text consulted. |
| D6.6 | SKIPPED | F3: docs/c-api.md, docs/wasm.md, docs/go.md and docs/python.md describe bindings; exhaustive per-item ownership/concurrency census unavailable. |
| D7.1 | yes | tools/oracle/formulas.py uses independent Python integer/fraction arithmetic and mpmath; fresh_points loads those definitions and never calls Rust. |
| D7.2 | yes | python3 -I tools/check_fixtures.py: 6 files match MANIFEST; protected fixture paths unchanged. |
| D7.3 | yes | tests/common/mod.rs replay_exact compares O and X; replay_float applies row k*eps*scale; extension replay tests compare both columns. |
| D7.4 | SKIPPED | F3: tests/replay_guard.rs rejects incorrect results; individual mutation sensitivity of every extended O/S/X/P route has not been established. |
| D7.5 | yes | Recheck 1, closed: 562 generated rows; tests/sverif.rs complete_function_inventory (61 spec functions, 61 names) and fresh_tuples_absent_from_fixtures pass. `python3 -I tools/sverif/fresh_points.py` (mpmath 1.3.0, no upstream) reproduced the function, case, graph, ints, error and o columns of all 562 rows exactly; only the x and k columns need the numpy route. Old text: 174 generated rows cover 22 graph functions; 39 spec functions lack fresh replay. Spectral mirror bounds measured independently; some enumeration domains already exhausted by fixtures; free unlabeled trees still need fresh n points. |
| D7.6 | yes | sverif focused run: four initial tests passed in 0.29 s; no ignored tests. Freshness is checked independently by the generator and a tuple census. |
| D7.7 | SKIPPED | Recheck 1: `bash tools/gate.sh` with the default TMPDIR exited 0, last line `GATE GREEN`; MATLAB test_pkg.m passed (only a doc_cache_create warning) and Excel/XLL steps ran. The checkout-local TMPDIR form needed an approval that this session did not get, so it was not run. Old text: F3: required checkout-local TMPDIR gate exited 1 at MATLAB test_pkg.m; package output is rejected inside the checkout. See final command evidence below. |

F1 — **B**, D1.25, D6.1/D6.3/D6.4/D6.5: documentation gaps. Proof: PLAN.md “Later, not in 0.1” includes flow/reliability/unlabeled connected counts, while matching implemented spec files and tests exist. `src/charpoly.rs` public docs lack per-function citations; `seidel_characteristic_polynomial` lacks a number-type rule. `spec/matching_more.yaml` names Matching Theory absent from the approved source table. The section checker passes despite these omissions. No source text or locator is invented.

F2 — **B**, D2.1–D2.19, D5 replay groups, D7.5: verification gaps. Proof: generated function census has 22 names versus check_specs' 61. Five original family functions and all 34 extension functions lack fresh generated rows. The current sampler also emits 7–9 inputs for some functions instead of the requested 3–6; systematic endpoint/regime coverage remains incomplete. Some enumeration fixtures exhaust their valid integer domains, so three unseen valid n values cannot always be selected; unlabeled_tree_count is not exhausted (23 rows) and still needs fresh valid n points. This is a verification limitation, not incorrect enumeration. The original binding fixture streams count 27 functions. C additionally replays 29 extension exports against core, giving 56 functions in its replay suite; Go pure covers all 61. Keep their passing tests enabled.

F3 — **B**, D7.7 and all SKIPPED table rows: grouped validation blockers and unavailable or uncompleted checks. Missing: cargo public-api; approved upstream documentation and a verified NetworkX environment; locally usable sympy; exact pinned oracle environment; complete fresh extension O/S/X campaigns, per-item binding example census and special-value matrices. No download attempted because network is prohibited. No external sealing compile-fail test was executed. Runtime panic/unknown injection is not demonstrated. Coverage outcome is recorded below; coverage is not correctness evidence.

Binding inventory and test read: C mutants_1_build through mutants_7_build validate rebuilding, asymmetry, diagonal/outside bits, last-vertex boundaries and independent details; replay.rs compares base fixture calls and 29 extension exports with core, not directly with oracle values; threads.rs checks independent calls. Its Row parser discards O/X columns, so these are transport checks, supported separately by core oracle tests. Five characteristic/walk extension functions are absent from that replay dispatch. wasm replay checks exact result words and core kinds 1/2, with wrapper samples; it does not replay all generic extension entries or every boundary error. Go pure has all 61 ports and per-module O/X replay plus properties; cgo Agreement and SpectrumAgreement cover only the original 27, comparing both oracle columns. Python replay similarly checks 1327 base rows and f32 aliases; test_functions checks core errors and test_package missing-library behavior, not all boundary exceptions. These comparisons against core validate transport only; core correctness evidence comes from independent oracle routes.

Unreplayed extension inventory for wasm Node, cgo and ctypes base-only replay suites (C omits only the first five here, with 29 others covered against core; wasm native every_number_matches_direct_c additionally checks transport dispatch): signless_laplacian_characteristic_polynomial, distance_characteristic_polynomial, seidel_characteristic_polynomial, walk_count, closed_walk_count; line_graph, chromatic_index, acyclic_orientation_count, proper_colouring_count; domination_polynomial, domination_number, independent_domination_number, vertex_cover_number; labeled_rooted_tree_count, labeled_forest_count, unlabeled_rooted_tree_count, unlabeled_connected_graph_count, unlabeled_forest_count, labeled_even_graph_count, labeled_bicoloured_graph_count; matching_number, maximum_matching, hosoya_index, edge_cover_number; eccentricity, center, periphery, is_bipartite, odd_girth, hyper_wiener_index, degree_distance, gutman_index; flow_polynomial, reliability_polynomial. Presence and replay coverage are distinct. No task-service evidence for open additions is available, so missing additions remain SKIPPED rather than C findings. Wholly absent pyo3 and SIMD are exempt under owner D5.

Coverage command `cargo llvm-cov --offline --locked -j 2 --summary-only` exited 0: 93.87% regions, 91.69% functions, 96.98% lines. This was the earlier four-test replay revision; coverage is not a correctness proof. Canonical tuple census: no overlap with any fixture/data TSV; all integer inputs remain exact in f32 and f64. Final focused suite: 4 passed, 0 failed, 0 ignored in 0.34 s; ignored-only run: 0 tests, exit 0. Workspace std/no_std tests, C replay and native wasm tests, and 96 Rust doctests passed. Python: 85 passed; Go/cgo race tests and cross builds passed; Perl: 6566 tests passed. Full gate exited 1 at the MATLAB package test. Excel/XLL steps were not reached and are SKIPPED under F3.

Gate evidence: `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh` exited **1**. Last output: `MATLAB replay: 1327 rows (int 903, f64 212, f32 212), 0 differences`, followed by `error: ignoring const execution_exception& while preparing to exit`. An exact Octave rerun also exited 1. Per-file diagnostic: `test_docs.m 1/1`, `test_errors.m 1/1`, `test_part1.m 6/6`, **`test_pkg.m 0/1`**, `test_replay.m 2/2`, `test_shapes.m 5/5`; verbose failure: **`Package output must be outside the checkout`**. `matlab/tests/test_pkg.m` creates its output with `tempname()` under TMPDIR, whereas the package builder rejects checkout output. This conflicts with the mandated checkout-local TMPDIR. No numerical disagreement was observed. Protected MATLAB/gate files were not changed. GATE GREEN was not reached; the audit remains partial.

First check grade line (history): `SVERIF: B 2026-12-06 b384a8264a583b1e6f1760b35b6c3f91a401281a`.

## F3/D7.7 package test output location

With the gate's checkout-local TMPDIR, `matlab/tests/test_pkg.m` now falls back to an output folder under `/tmp` when `tempname` lands inside the checkout. The builder still rejects checkout output, including normalized descendant paths.

## Fix row R2-5: extension replay in the bindings (GRAPHINV-SVERIF-FIX-R2-5-BINDING-EXT-REPLAY)

Tests only; no API function added, no test ignored.

- C: `capi/tests/replay_oracle.rs` replays every row of tests/data/charpoly_more.tsv and charpoly_seidel.tsv for the five characteristic/walk exports (signless Laplacian, distance and Seidel characteristic polynomials, walk_count, closed_walk_count) and compares the C output directly with the oracle column `o` and the error column (code, untouched output, detail code, null-detail call). It also triggers kind 3 (null g: 259; null out: 515 or 771) on the five exports. With replay.rs, all 34 extension exports are replayed in C.
- wasm: `wasm/tests/replay_oracle.mjs` (run by tools/gate.sh after replay.mjs) replays all 1104 rows of tests/data/*.tsv through the generic f64 entry of each of the 34 extension functions and compares with the oracle column `o` (maximum_matching: the size) and the error column (NoValue code 2; InvalidInput kind 1 with its field). 136 error rows.
- Still open: cgo (go/cgo/graphinvariantscgo_test.go) extension replay against `o`; the ctypes package exposes no extension function, so test_replay.py has nothing to add. Kinds 4, 5 and 100 have no public injection hook in C, wasm or cgo, so no injected check was added. D6.2/D6.6 per-member example census not done. D5.1 to D5.18 stay SKIPPED until the cgo part and the injection hooks exist.

## Recheck 1 (GRAPHINV-SVERIF-4-RECHECK-1)

Base: `33aa09af5d1b4417a6650ad9082d8a1c54051987`, after the fix rows FIX-1-DOCS, FIX-2-ORACLE-TESTS, FIX-3-BINDING-TESTS and FIX-4-GATE-TEMP. No line of src/ or of the other protected folders was changed by any fix row or by this row.

Tests: `cargo test --offline --test sverif` gave 10 passed, 0 failed, 0 ignored (about 1 s); `cargo test --offline --test fn_docs` gave 10 passed, 0 failed, 0 ignored. tests/sverif.rs has no `#[ignore]`, because no finding is graded C or lower and no defect test exists.

Tools: system `python3 -I` has mpmath 1.3.0 but no sympy; cargo public-api is still not installed; the venv with numpy/scipy for route X needed an approval that this session did not get. So statements that need sympy, numpy route X or cargo public-api stay SKIPPED. Regenerating tools/sverif/fresh_points.py without upstream reproduced route O for all 562 rows exactly (x and k columns become `-`), so the committed TSV was kept.

F1 — **B**, still open for D6.1 and D6.3 only: public rustdoc in src/ still has no per-function citation and no exact-integer type rule (example: seidel_characteristic_polynomial in src/charpoly.rs). Closed: D1.25, D6.4 and D6.5 (tests/fn_docs.rs scope_consistency, public_contract_fields and provenance_consistency pass).

Fix row FIX-R2-1-RUSTDOC-CITATIONS (for the next recheck; this row does not change a grade): every public function rustdoc in src/ now has a `# Citation` section. For the 61 functions named in a spec `functions:` list it names the spec and copies each source, locator and `read` value of the spec (all `read: none`; no locator was added). For the 33 shared-API functions of src/graph.rs and src/poly.rs, which no spec covers, it states `citation status: none`. Each spec function also has a `# Number type` section: the 7 functions of src/charpoly.rs state the exact-integer exemption (checked integer arithmetic in the spec types, no floating point, overflow is `Error::NoValue`); the other integer modules state the exact-integer exemption with their spec types; the 4 spectra state the caller float type `T` rule. Only `///` lines of src/ changed. Proof: tests/fn_docs.rs rustdoc_citation_status and rustdoc_number_type_rule pass.

F2 — **B**, still open for D2.1 to D2.19 and the D5 replay groups. Closed: D7.5 (complete_function_inventory: 61 of 61 functions have fresh or exhausted-domain rows; 562 rows).

F3 — **B**, still open for every SKIPPED row. D7.7 is no longer a failure: the default-TMPDIR gate exited 0 with `GATE GREEN` and test_pkg.m passed; the checkout-local TMPDIR run was not done in this session.

No check showed that the code is wrong. Grade stays **B**: the open findings are F1, F2 and F3, all B. Follow-up rows: docs/sverif/followups.md.

SVERIF: B 2026-12-07 33aa09af5d1b4417a6650ad9082d8a1c54051987
