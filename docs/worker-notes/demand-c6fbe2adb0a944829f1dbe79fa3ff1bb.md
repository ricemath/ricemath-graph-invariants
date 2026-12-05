I will inspect the repository rules and existing CI prerequisite checks.
I will add the release metadata validation and regression tests before implementation.
I will preserve blank owner fields and pinned CI actions, then run focused tests and tools/gate.sh.
Only the requested release paths, gate step, and this required work record will change.
Confirmed missing CI files, existing prerequisite regression suite, blank CITATION owner fields, and MISS_HIT 0.9.44. Adding release-step regression tests first.
The first regression run failed as expected: all three release tests lacked .zenodo.json. Added blank metadata, pinned workflow, prerequisite installer, and standard-library gate validation; focused tests now run against implementation.
All 53 focused tests pass, including both DOI rejection cases. Full gate passed release metadata, fixture/spec checks, Rust formatting and clippy; C checks are running.
Added edge coverage for publication date, creator and citation ORCID, release date, title/license mismatch, CFF version, and explicitly empty fields. Added a workflow trigger/order/pinning regression test. CI setup also installs local TypeScript for the ESLint configuration.
Expanded focused suite passes all 62 tests. Formatting checks passed after normalizing the workflow. Full gate has passed Rust/no_std/C/WebAssembly checks and reached Python package tests; CI dependency installation is intentionally not run locally because it requires network and system changes.
Full gate stopped at Go staticcheck because its default cache is read-only in the sandbox. Restarting the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under /tmp. Scope comparison against the actual checkout base shows only six intended files and 179 added lines.
The rerun passes the complete 62-test prerequisite suite and release/pinning checks with writable caches. Final review confirms CITATION.cff is unchanged and no root validation report was introduced.
- 2026-12-05T00:48:50Z launcher: no commit for 60 s; 304 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .zenodo.json, docs/worker-notes/demand-c6fbe2adb0a944829f1dbe79fa3ff1bb.md, tools/gate.sh.
The unchanged gate rerun continues with writable sandbox caches. Release and workflow checks remain green; waiting for the remaining language and platform checks.
Writable caches resolved the Go lint failure: staticcheck and golangci-lint pass with zero issues. The gate is running Go race/benchmark and cross-platform checks next.
Go race tests, benchmarks, and all cross builds passed. Gate advanced through Perl checks; no further code changes are needed.
Perl syntax, perlcritic, and perltidy checks passed. Existing Perl fixture tests are still running without reported failures; waiting for the gate to finish.
All 6,566 Perl tests passed. MATLAB generation, style/lint/metrics, and MEX lint passed; Octave package tests are in progress.
The gate passed Octave and all 48 Excel tests, then failed in existing XLL clang-tidy checks: misc-include-cleaner rejects size_t despite a direct stddef.h include. XLL files are outside scope. Checking available compiler versions before concluding this is an environment limitation.
Final: release metadata, pinned CI workflow, setup script, gate validation, and 62 focused tests are complete. Full gate did not reach GATE GREEN: installed clang-tidy 18.1.3 fails existing XLL misc-include-cleaner diagnostics at excel-xll/src/xll.c:17 and excel-xll/tests/harness.c:25. Protected XLL code and lint rules remain unchanged. CI installation was syntax-checked but not executed locally; it requires network and system package changes.
