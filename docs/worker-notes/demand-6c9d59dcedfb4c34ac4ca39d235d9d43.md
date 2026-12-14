I will preserve the complete Go function page and update its installation guidance.
I will add package documentation, install, release, and contribution files from repository facts.
I will add Go documentation checks, prove they fail first, then run focused tests and the project gate.
Read the existing page and module test conventions; added docs checks for the preserved headings, marked example, output diagnostics, links, version, install advice, and package comment.
The new tests failed on the old example, missing files, old install advice and package comment as expected. Added the package files and proxy install text; refining link checks to ignore Go signatures in code.
Added all requested package documents, retained the long function page and its existing headings, and added a table for the remaining exported API. Focused tests and the full project gate are running offline.
The page checker rejects the example's required fixture comment outside Technical notes. Moved the added exact example into that existing section; the page checker now passes, and the full Go suite, standalone module copy and gate are running.
Full Go tests passed in the checkout and in an independent module copy; go doc shows the new package comment. Corrected the standalone lint command after its unsupported -C flag; gate continues through repository checks.
A changed output in a temporary README correctly fails with “README output line 1”. Standalone lint found a path traversal warning in the install-advice scanner; changed it to filesystem-relative reads and reran checks with a writable cache.
The updated scanner passes focused tests and golangci-lint reports zero issues. The full gate is still compiling/testing Rust and bindings; the Go installation check program and page checks are being verified separately.
Verified the ten-line INSTALL program prints 0.1.1 and the page checker remains green. No further document edits are needed; waiting for the required full gate to finish.
The gate has passed page checks, formatting, lint-standard checks, C lint and script checks. It remains active in cargo test; no further source changes are being made.
The gate is still active in the Rust test build and has returned no new failures. All requested edits and focused Go checks are complete.
Rust test compilation finished in about four minutes and the reported suites pass. The gate continues; no task edits remain.
Rust workspace tests and the validation report passed. The full gate is building the no_std test variant; all focused Go documentation checks already pass.
No new gate failures; no_std compilation remains active. The documentation and test changes remain unchanged while verification runs.
Still waiting on the full gate's no_std test build, with no reported errors. No additional scope or code changes are needed.
The no_std tests, Rust documentation, microcontroller build and C smoke test passed. The gate has advanced into binding and language-package verification.
The gate reached the npm package checks, where npm reported that its default cache/log directory is not writable in this sandbox. Checking the failure output before retrying with temporary writable tool caches.
Confirmed npm failed with EROFS in its default cache. Restarted the unmodified gate with npm_config_cache and GOLANGCI_LINT_CACHE under /tmp; completed builds can be reused.
The cache-adjusted gate is active. All task edits remain complete and the independent Go checks remain green.
The rerun reused prior builds and continues through the standard gate. Temporary caches avoid writes to protected home directories; repository gate code is unchanged.
The npm package checks now pass, including offline installation, with the temporary cache. Gate verification has advanced to Python packaging before the Go checks.
All 103 Python ctypes tests passed. The gate is building and checking the pyo3 package; the task files need no further edits.
The pyo3 checks passed and its wheel built successfully. Waiting for the installed-wheel checks and subsequent Go steps of the gate.
Installed-wheel checks passed. The gate's Go build, vet and formatting checks passed, and static analysis is running.
Staticcheck stopped on its default read-only cache. Restarted the unmodified gate with temporary STATICCHECK_CACHE and XDG_CACHE_HOME as well, preserving the existing Go build cache.
The third gate run is active with writable caches for npm, staticcheck and golangci-lint. No repository configuration or gate code was changed.
The cache-adjusted gate has passed repository checks and Rust tests again. Waiting for Go and the remaining language-package checks.
The gate reached Go static analysis again after passing the binding checks. Writable tool caches are configured for this run.
Gate Go static analysis passed with zero issues. Race-detector tests and benchmarks are now running before cross-build and standalone-module checks.
Go race-detector tests and benchmarks passed, including cgo tests. The gate is running cross builds before its standalone-module test.
Go cross builds passed. The gate stopped at its git-archive standalone copy because the archive stream was not a tar archive; investigating the read-only git wrapper without changing gate code.
The launcher Git wrapper returns only 12 KB of a 737 KB archive. Restarted the unchanged gate with a shell function that uses /usr/bin/git only for the read-only archive command; all other Git commands still use the wrapper.
The final gate retry is active with writable caches and a complete read-only Git archive stream. Source and documentation changes remain unchanged.
The current gate run continues through cached repository and binding checks. No new failures or requested edits have appeared.
C, WebAssembly, npm and Python checks passed again. The gate is moving back through Go toward the archive check with the corrected read-only command.
Go build, vet, formatting and static analysis passed again. Race tests, cross builds and the complete module archive are the next checks.
All Go gate checks passed, including races, cgo, cross builds and the standalone module archive. The gate has advanced to Perl and the remaining integration checks.
The Perl suite remains active with no new reported failures. All requested Go documentation checks have passed both independently and within the gate.
Perl polynomial, chromatic, independence and metric tests passed. The remaining Perl tests are still running; no task files need changes.
The repository Perl suite passed. Its standalone tarball is now running the same tests outside the repository as required by the gate.
About five minutes remain in the session. All requested work and Go checks are complete; the gate is finishing standalone Perl tests before MATLAB, Excel and XLL verification.
Standalone Perl passed. MATLAB generation and lint checks passed, and Octave tests are running as the gate approaches Excel and XLL checks.
MATLAB/Octave and all 48 Excel tests passed. The gate is running its final XLL build, lint and Wine harness checks.
XLL cross-build and lint checks passed. Waiting on the final Wine harness before recording the gate result.
The full gate passed every stage before Wine, then Wine failed because /run/user/1000/wine is read-only. Running the identical final harness with XDG_RUNTIME_DIR in a writable /tmp directory; no GATE GREEN result is claimed yet.
Final result: all requested documentation and Go tests are written. Go tests, standalone archive tests, race tests, cross builds, lint and output-mutation diagnostics passed. The full gate passed all checks before its last Wine harness; that harness is blocked by the sandbox's read-only /run/user/1000/wine, even with a temporary XDG_RUNTIME_DIR. GATE GREEN was not reached. No repository gate, fixture, dependency or plan files were changed.
