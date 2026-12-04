Implement the 29 Excel wrappers and fixture replay within the named Excel files.
Write the replay tests first and verify that the base fails.
Replay f64 results bit for bit, then run formatting, lint, and the project gate.
Wrote replay tests first; native stream covers original functions, so supplemental tables also exercise all new bindings.
Replay passes: 441 native R rows and 992 exact/supplemental rows; strict lint identified template formatting and redundant conditionals, now corrected.
All seven Excel tests, strict TypeScript, eslint, and prettier pass; the full project gate is running.
Gate has passed core, C, and wasm checks so far; replay now reads all 12 fixture tables, including the spectrum tables.
Full gate stopped at staticcheck because its default cache is read-only; rerunning with XDG_CACHE_HOME in /tmp.
- 2026-12-04T12:08:34Z launcher: no commit for 60 s; 395 s elapsed. Files changed so far: docs/worker-notes/demand-288c166ca4f041e3abe0f93f10efd40e.md, excel/src/functions.ts, excel/tests/lib/fixtures.ts, excel/tests/replay.test.ts.
Go lint, race tests, benchmarks, and cross-builds passed with the temporary cache; gate is checking Perl and remaining bindings.
Completed: full gate exited 0 with GATE GREEN; seven Excel tests pass, replaying 441 native R rows and 992 exact/supplemental rows; only named Excel files and required notes changed.
