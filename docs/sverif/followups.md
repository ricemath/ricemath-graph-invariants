KEY_TAIL: SVERIF-FIX-1-DOCS
TITLE: Complete public documentation and provenance records
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F1 (D1.25, D6.1, D6.3, D6.4, D6.5). Reconcile scope prose with implemented extensions; document per-item citation, units and integer/type rules. Do not invent read locators or claim unread text was read. Review the Matching Theory citation without reading unapproved sources. May change PLAN.md, PROVENANCE.md, spec/matching_more.yaml, src/ public documentation, tests/fn_docs.rs and docs/sverif/report.md. No ignored tests to enable. Implementation behavior remains unchanged.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the extension specs, when PLAN.md is compared, then flow/reliability and connected counts have consistent scope (tests/fn_docs.rs, scope_consistency).
2. Given the public inventory, when documentation is checked, then every item states applicable units, range, errors, type rule and citation status (tests/fn_docs.rs, public_contract_fields).
3. Given spec citations, when provenance is checked, then every source is approved or explicitly unresolved without invented locators (tests/fn_docs.rs, provenance_consistency).

KEY_TAIL: SVERIF-FIX-2-ORACLE-TESTS
TITLE: Complete independent release boundary and fresh oracle evidence
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F2 and the Rust/oracle portions of F3. Extend the existing generator and replay to the 34 extension functions; preserve every passing test. Add fresh valid n points for unlabeled_tree_count. For integer enumerations whose domains are exhausted by fixtures, explicitly prove impossibility of unseen valid inputs and replay every existing boundary instead. Add the missing f32 sentinels, Float special values and paired-invalid boundaries. May change tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv and docs/sverif/report.md only. Limits: tests only. No ignored tests to enable; never modify core or protected fixtures. Use only approved independent routes, and mark unavailable X sources SKIPPED. Each test takes less than one minute; no board reads or Petri changes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 61 spec functions, when replay coverage is counted, then every function has independent generated evidence or an explicit exhausted-domain explanation (tests/sverif.rs, complete_function_inventory).
2. Given generated inputs, when canonical graph/argument tuples are compared, then fresh tuples are absent from all applicable fixtures and both precisions meet independent bounds (tests/sverif.rs, fresh_f32 and fresh_f64).
3. Given Float special values and invalid boundary pairs, when calls run, then documented bits, errors and argument ordering hold (tests/sverif.rs, float_and_boundary_contracts).

KEY_TAIL: SVERIF-FIX-3-BINDING-TESTS
TITLE: Finish present binding replay and error evidence
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the binding portions of F2/F3, particularly D5.1–D5.18 and D6.2/D6.6. First obtain task-id-specific completion evidence for additions, respecting open binding rows and exempt absent surfaces. For functions already present, extend independent fixture replay and boundary error checks without adding API functions. May change capi/tests/, wasm/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/ and docs/sverif/report.md. Limits: tests only. No ignored tests to enable. Preserve existing tests and distinguish core oracle checks from transport parity. Each new test takes less than one minute; use indexed task-id reads only, never whole-board reads, logs or Petri changes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given present completed binding inventories, when replay runs, then every required callable has exact or bounded oracle comparison in each applicable precision (capi/tests/replay.rs; wasm/tests/replay.mjs; go/cgo/graphinvariantscgo_test.go; python/tests/test_replay.py).
2. Given boundary kinds and core errors, when safely injected or triggered, then each binding preserves documented diagnostics and output ownership (capi/tests/replay.rs; wasm/tests/replay.mjs; go/cgo/graphinvariantscgo_test.go; python/tests/test_functions.py).
3. Given open additions or absent bindings, when the inventory is graded, then specific completion evidence is recorded and unfinished additions are exempt (tests/sverif.rs, binding_inventory_evidence).

KEY_TAIL: SVERIF-FIX-4-GATE-TEMP
TITLE: Isolate MATLAB package output from checkout-local gate temporaries
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F3/D7.7. With the required checkout-local TMPDIR, matlab/tests/test_pkg.m chooses checkout output and the package builder rejects it. Make the package test choose isolated output outside the checkout while preserving the builder's rejection of checkout output and the gate's local cache/temp policy. May change matlab/tests/test_pkg.m and docs/sverif/report.md only. Limits: tests only. No ignored Rust tests to enable; the existing Octave package test must stay enabled. No implementation, Petri or dependency change; each new test takes less than one minute.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given checkout-local TMPDIR, when test_pkg runs, then package creation, isolated installation and the diameter example succeed (matlab/tests/test_pkg.m).
2. Given checkout and normalized descendant output paths, when the builder is called, then both are rejected with the documented outside-checkout reason (matlab/tests/test_pkg.m).
