Implement the three additional family counts with checked integer recurrences.
Read the plan and existing family module/spec/tests before writing failing tests.
Generate independent exact data, then implement and run the focused tests and full gate.
Keep changes within the task file set plus this required worker note.
Initial focused test fails on the three missing APIs; oracle interpreter and system mpmath are absent, so use exact standard-library routes with explicit unavailable version metadata.
Wrote the checked APIs, exact generator, generated data and spec; O/S agree and the independent census agrees through n=6. Running focused tests, then lint and the full gate.
Focused tests pass (145 generated rows plus identities/boundaries, 0.04s); fixed forbidden function-pointer casts and generator string formatting. Full gate underway.
Ruff, clippy, spec checks and lint baseline checks pass; generator replay is byte-identical. Gate is running the existing suite before no_std and documentation checks.
Default-feature suite, all documentation examples and validation-report comparison pass. Waiting for the no_std test build and final documentation checks; no further implementation edits planned.
Complete: focused tests and full tools/gate.sh pass, ending GATE GREEN, including no_std host tests and thumbv7em-none-eabihf build. Generator is deterministic; only task files and this required note were edited.
