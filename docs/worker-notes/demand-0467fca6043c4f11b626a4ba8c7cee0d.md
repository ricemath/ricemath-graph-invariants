Port the characteristic polynomial module to Ada within ada/.
Read the Rust definition, Go port, and existing Ada replay support.
Write failing Ada tests first, then implement the exact recurrence and error checks.
Run the focused Ada tests and the configured project gate.
Read all seven Rust public functions and existing Ada replay APIs; writing exact replay tests first, including extension fixtures and walk error order.
The first Ada build failed because the new package did not exist, as expected. Added the integer package and checked recurrences; next compile and replay.
Replaced side-effecting functions with Ada procedures and added support for both fixture header formats; resolving strict compiler style checks before replay.
The package now compiles; focused AUnit replay and SPARK proof are running. Next add independent family identities and check the complete gate.
All 239 generated rows pass in Ada, including overflow and invalid walk lengths. Added complement, distance, edge and triangle identities; checking proofs and the full gate next.
Full gate started. Tightened the tests with K4 factorization, path Kirchhoff coefficients, regular walk powers, parity, and overflow text.
The expanded AUnit suite is built. The full gate is progressing through Rust and binding checks; SPARK is checking the new body with explicit SPARK_Mode On.
SPARK found missing bounds on BFS depth and degree accumulation; bounded BFS to the 32 possible layers and added the degree invariant. All arithmetic remains checked in Rust order.
SPARK silver now proves all 118 checks. The 12 AUnit tests pass; remaining work is the full gate and final scope review.
Added independent Kirchhoff checks against generated spanning-tree rows and tested Petersen, wheel and grid coefficient identities. No fixture or shared helper was changed.
Final review confirms seven documented public subprograms, fixed-size integer storage, checked overflow, and subprograms within 80 lines. Waiting for the full gate; focused tests are green.
Measured the complete AUnit suite at 1.82 seconds. Formatting and whitespace checks pass. The full gate is still active.
Rust default and no_std tests passed. C smoke checks passed; the gate has reached WebAssembly and the remaining bindings.
Gate stopped at npm pack because its default cache is read-only. Rerunning the unchanged gate with npm_config_cache under target/.
- 2026-12-15T06:40:53Z launcher: no commit for 60 s; 727 s elapsed. Files changed so far: ada/src/ricemath_graph_invariants-charpoly.adb, ada/src/ricemath_graph_invariants-charpoly.ads, ada/tests/charpoly_tests.adb, ada/tests/charpoly_tests.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-0467fca6043c4f11b626a4ba8c7cee0d.md.
The cache override fixed npm packaging. The rerun passes Rust, C, WebAssembly and npm checks and is testing the Python binding.
The gate passed Python source checks and is building and replaying the Python wheels. No source changes are pending.
Python wheel tests passed. Go staticcheck hit its read-only default cache; rerun with XDG_CACHE_HOME and lint caches under target/.
The third gate run uses writable caches for npm, pip, Go and Go linters. Rust and WebAssembly checks pass again; waiting for the remaining stages.
Go staticcheck and golangci-lint now pass with writable caches. The gate is running Go race tests before its Ada checks.
Go race tests are still active. The Ada suite remains green at 1.82 seconds; no code change is needed.
Go race tests passed. Gate stopped in its isolated Go-module tar copy; investigating this environment failure before continuing.
