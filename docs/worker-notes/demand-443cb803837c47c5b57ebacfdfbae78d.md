I will inspect the named algorithms and existing test helpers, then add focused mutation regression tests.
I will keep production code unchanged and document equivalent mutations and timeout loop bounds.
I will use cargo-mutants if installed, otherwise validate representative mutations by temporary edits and restoration.
I will run focused tests and the repository gate before handing off.
cargo-mutants is installed; the full six-module run has started with two workers to obey the CPU rule. I am checking surviving operator sites and constructing small exact graph cases.
Added exhaustive five-vertex independent-domination checks, matching reconstruction, edge-limit and CRT tests, and a private impossible-state sentinel test. Focused tests are running; production code is unchanged.
Focused tests passed in 0.29 seconds and focused clippy passed. The full mutant run is progressing slowly; I will retain its results and prioritize the original survivor sites for a bounded rerun.
Interrupted the broad sweep after confirming colouring-order survivors; started the 93 survivor-site mutations with existing relevant tests plus the new tests. Drafted the complete 54-case timeout audit and equivalence proofs.
The survivor-site baseline passed. Started the full repository gate while mutations run; the audit explicitly records that progress-based termination has no separate watchdog.
Strengthened the unmatched-lowest-vertex case to use an actual isolated lowest vertex, ensuring the unmatched branch is necessary; the earlier connected case could still achieve the optimum by matching it.
The colouring survivors match the equivalence proofs (disjoint-class XOR and vertex-order heuristics). The targeted mutation run is continuing; no production defect has been found.
Added direct subset counts for domination polynomials on all 64 four-vertex graphs to cover overlapping closed neighbourhoods. The isolated-lowest matching case passes; the gate has passed Rust lint checks and reached binding checks.
Monitoring the gate and survivor-site mutation run; the completed equivalence arguments remain consistent with the reported survivors. Waiting for the remaining arithmetic and search sites before final counts.
Monitoring the gate and survivor-site mutation run; the completed equivalence arguments remain consistent with the reported survivors. Waiting for the remaining arithmetic and search sites before final counts.
Monitoring the gate and survivor-site mutation run; the completed equivalence arguments remain consistent with the reported survivors. Waiting for the remaining arithmetic and search sites before final counts.
Confirmed another equivalent survivor: in domination_terms, Rust precedence groups bit(v) XOR neighbours before union with covered; a vertex is not its own neighbour. The gate continues through C wrapper tests.
The focused test file passes in 0.24 seconds. Survivor-site mutations are still running, with classification based on checkable invariants rather than assuming every survivor is a defect.
The focused test file passes in 0.24 seconds. Survivor-site mutations are still running, with classification based on checkable invariants rather than assuming every survivor is a defect.
The focused test file passes in 0.24 seconds. Survivor-site mutations are still running, with classification based on checkable invariants rather than assuming every survivor is a defect.
The focused test file passes in 0.24 seconds. Survivor-site mutations are still running, with classification based on checkable invariants rather than assuming every survivor is a defect.
The gate passed workspace tests, no_std host tests, documentation, microcontroller builds, C smoke tests, WebAssembly fixture replay, and Python binding tests; it is now checking Go. Started a final two-mutant check against the strengthened unmatched-lowest test.
The first gate stopped at staticcheck because its default cache is read-only. Restarted the gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE in writable target/gate-cache; this changes no repository configuration.
Identified the non-equivalent CRT survivor: replacing the inner a1 % p2 with a1 + p2 underflows when a2 < a1. The new K27/K28 Cayley tests exercise that boundary; the original 34 classify as five regressions and 29 equivalents.
The final isolated-vertex matching test caught both skipped-unmatched-branch mutations. Monitoring the cache-adjusted gate and the remaining arithmetic/Tutte survivor-site checks.
The final isolated-vertex matching test caught both skipped-unmatched-branch mutations. Monitoring the cache-adjusted gate and the remaining arithmetic/Tutte survivor-site checks.
The final isolated-vertex matching test caught both skipped-unmatched-branch mutations. Monitoring the cache-adjusted gate and the remaining arithmetic/Tutte survivor-site checks.
The final isolated-vertex matching test caught both skipped-unmatched-branch mutations. Monitoring the cache-adjusted gate and the remaining arithmetic/Tutte survivor-site checks.
Correction: the inner CRT remainder-to-addition mutant survived. Rust left associativity preserves congruence for the tested cases; the possible subtraction-underflow residue combination is unproved reachable. Recorded four killed, 29 equivalents, and one unresolved, rather than claiming an unsupported kill.
The mutation audit now explicitly leaves one CRT survivor unresolved because integer-overflow reachability is not proved. The gate passed Go static analysis with the writable cache and continues binding checks.
The mutation audit now explicitly leaves one CRT survivor unresolved because integer-overflow reachability is not proved. The gate passed Go static analysis with the writable cache and continues binding checks.
The mutation audit now explicitly leaves one CRT survivor unresolved because integer-overflow reachability is not proved. The gate passed Go static analysis with the writable cache and continues binding checks.
The mutation audit now explicitly leaves one CRT survivor unresolved because integer-overflow reachability is not proved. The gate passed Go static analysis with the writable cache and continues binding checks.
The arithmetic and Tutte survivor checks match the audit, including the unresolved inner CRT remainder. The Go race tests passed; the gate is doing the cross-platform Go builds. The four regression mutations have been caught, with the final matching test separately verified.
The 93-site run finished: 58 caught, 29 missed, six timeouts; all survivors have audit entries. Restarted the requested six-file sweep after the test changes, but its full completion and the rare CRT residue reachability remain outstanding.
The gate completed Go cross-platform builds and reached Perl checks. The second full mutation sweep passed its baseline; its exhaustive completion remains separate from the finished 93-site check.
The gate completed Go cross-platform builds and reached Perl checks. The second full mutation sweep passed its baseline; its exhaustive completion remains separate from the finished 93-site check.
Stopped the second broad sweep after its passing baseline and confirmed colouring survivor to keep resources on the gate. Both broad sweeps are incomplete; the full 93-site audit and the two final matching mutations completed. Waiting for the remaining Perl/binding gate checks.
The gate is still running the existing Perl checks after passing the earlier Rust and binding checks. No further production or test changes are needed for the four demonstrated regressions; the unresolved CRT case is documented for continuation.
Perl completed all 6,566 checks, and MATLAB/Octave replayed 1,327 rows with zero differences. The gate has reached Excel checks; the earlier monitoring note about waiting on Perl is now superseded.
Excel passed all 44 Node tests and its build; the gate has reached the final XLL checks. Final task files remain below the 400-line limit, with no production code changes.
