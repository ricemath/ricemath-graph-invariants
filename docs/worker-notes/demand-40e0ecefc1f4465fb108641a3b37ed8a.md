Port the independence and matching APIs into the four authorized Go files.
Read the plan, Rust definitions, Go helpers, and existing test patterns first.
Write failing fixture/property tests, implement the Rust algorithms, then run focused tests and the gate.
Keep the plan and shared code unchanged; record validation and any omitted test ports here.
- 2026-12-03T04:34:40Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-40e0ecefc1f4465fb108641a3b37ed8a.md.
Wrote fixture replays and the Rust property-test ports first; checking the expected missing-symbol failure before implementing the two modules.
Confirmed the new tests fail on missing APIs. Implemented all 14 functions with Rust recursion, checked domination arithmetic, and matching output preservation; formatted total is 672 lines.
Focused tests found only stale expected replay counts: actual supplemental tables have 33 domination and 58 matching rows (packet says 32/57). Corrected assertions to cover all existing rows; race tests and lint are running.
All focused value checks pass. Lint identified one overly complex family test; splitting its boundary/error checks into a separate test before the full gate.
Focused race tests passed all 325 fixture rows and property ports; slowest new test was 4.46 seconds. Split domination limit checks to satisfy complexity, and started the full declared gate with lint cache in writable temporary storage.
Go lint now reports zero issues. Scope review shows only the four Go files plus this required worker note; all requested Rust property ports fit in 684 Go lines, with no omissions. Gate Rust workspace tests have passed.
Gate validation report matches the committed report; no_std tests are in progress. No code changes remain pending unless a gate check exposes a failure.
Full gate passed Rust/no_std/docs, C, WASM, and Python, then stopped because staticcheck's default cache is read-only. Rerunning the unchanged gate with XDG and lint caches under /tmp; no repository configuration edits.
Second gate run uses writable caches and has restarted cleanly. The implementation and all Go property ports remain complete; waiting for the final gate result.
Writable-cache gate rerun passed staticcheck and golangci-lint (zero issues). Full Go race tests, benchmarks, and cross builds are the remaining gate stages.
Full Go race suite passed in 11.3 seconds; benchmark stage passed. Cross builds are running; no test or implementation changes were needed after the earlier complexity split.
COMPLETE: tools/gate.sh exited 0 with final line GATE GREEN using writable /tmp caches. All 14 APIs, 234 exact rows, 33 domination rows, 58 matching rows, and all requested property ports are complete; no ports omitted. Only the four authorized Go files and required worker notes changed.
