KEY_TAIL: SVERIF-FIX-R3-1-CORE-ERROR-CHARPOLY-SPECTRA
TITLE: Prove the core error, charpoly and spectrum limit statements
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F3 parts of D3.4, D3.8 and D3.20. Add sverif tests for 32-vertex, repeated-eigenvalue, empty, isolated, disconnected and bipartite spectra against C8; empty characteristic polynomials equal one, disconnected distance charpoly gives NoValue, recurrence intermediate overflow gives NoValue; Error Display, core::error::Error and both kinds reachable from public calls. No ignored tests to turn on.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the spectrum cases of D3.4, when tests/sverif.rs spectra_c8_cases runs, then every eigenvalue is finite, multiplicities are kept and the C8 bound holds.
2. Given the charpoly cases of D3.8, when tests/sverif.rs charpoly_limits runs, then empty graphs give [1] and disconnected distance charpoly and intermediate overflow give NoValue.
3. Given InvalidInput and NoValue from public calls, when tests/sverif.rs error_contract runs, then Display gives the documented text and the value is a core::error::Error.

KEY_TAIL: SVERIF-FIX-R3-2-CGO-EXTENSION-REPLAY
TITLE: Replay the extension functions through cgo against the oracle
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F2 part of D5.9 to D5.14 and D5.16. Replay every row of tests/data/*.tsv for the 34 extension functions through go/cgo and compare with the oracle column `o` and the error column. For ctypes, record in the report that no extension function is exposed (exempt, not inferred). No ignored tests to turn on.
Files it may change: go/cgo/*_test.go, go/*_test.go, python/tests/, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the extension fixture rows, when go/cgo/graphinvariantscgo_test.go TestExtensionReplay runs, then each cgo extension call equals the oracle column `o` or the error column.
2. Given the ctypes package inventory, when python/tests/test_replay.py runs, then each exposed function is replayed and the report names the extension functions as not exposed.

KEY_TAIL: SVERIF-FIX-R3-3-BINDING-INJECTION-KINDS
TITLE: Check panic and unknown diagnostics in each binding
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F3 parts of D5.6, D5.15, D5.17 and D5.18. Trigger or inject the boundary kinds 4, 5 and 100 in C, wasm, cgo and ctypes through a test-only hook, and check the documented diagnostic. Add no public API function. No ignored tests to turn on.
Files it may change: capi/tests/, wasm/tests/, go/cgo/*_test.go, python/tests/, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding, when its kinds test injects kinds 4, 5 and 100, then the documented code and detail are returned.
2. Given the head, when the public API inventory is compared with the base, then no public function is added.

KEY_TAIL: SVERIF-FIX-R3-4-BINDING-EXAMPLE-CENSUS
TITLE: Run one example for every public member of each binding
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F3 parts of D6.2 and D6.6. Add a census that lists every public member of the Rust crate, C header, wasm module, Go packages and ctypes package and checks that each one has a run example and a stated ownership and concurrency rule. No ignored tests to turn on.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding inventory, when tests/sverif.rs example_census runs, then every public member has an example that runs in the gate.
2. Given docs/c-api.md, docs/wasm.md, docs/go.md and docs/python.md, when the census runs, then each public member states ownership and concurrency.

KEY_TAIL: SVERIF-FIX-R3-5-SEALING-MUTATION-GATE
TITLE: Prove trait sealing, route mutation sensitivity and the local gate
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F3 parts of D1.2, D7.4 and D7.7, and record D1.24 as not checkable without an approved upstream documentation source. Add a compile_fail doctest or test that shows an outside type cannot implement Float; mutate each O/S/X/P route in a test and show that the replay rejects it; run the gate with the checkout-local TMPDIR and XDG_CACHE_HOME. No ignored tests to turn on.
Files it may change: tests/sverif.rs, tests/replay_guard.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given an outside type, when tests/sverif.rs float_is_sealed runs, then the implementation of Float does not compile.
2. Given a mutated route O, S, X or P value, when tests/replay_guard.rs runs, then each mutation is rejected.
3. Given the checkout-local TMPDIR and XDG_CACHE_HOME, when `tools/gate.sh` runs, then it exits 0 and its last line is `GATE GREEN`.
