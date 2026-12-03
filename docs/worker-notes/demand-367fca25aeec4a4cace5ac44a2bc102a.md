Implement the 14 Perl independence and matching functions within the named file set.
Read the Rust methods and existing Perl conventions, then write the failing replay test first.
Preserve exact integer and error behavior and validate all relevant fixture rows.
Run focused Perl checks and the declared gate; leave git writes to the launcher.
Existing implementation and replay test are already present from the merged attempt; focused prove passes 325 rows / 748 assertions in one second. Reviewing exactness and running the full gate to identify remaining defects.
The current replay covers 234 main exact rows and 91 supplementary rows; the float tables contain no functions in this task. Existing code totals 507 lines, above the packet limit; reduce layout and duplication while preserving contracts and adding output-tail/error checks.
Fixed all discovered Perlcritic issues and made domination binomial updates explicitly integer. Replay now validates matching edges and unused output slots, with 765 assertions passing; compacting the implementation to satisfy the 400-line bound.
Confirmed the test fails against the pre-port root module (325 failed fixture checks) and passes the port (765 assertions). Changed files pass Perlcritic; full gate has passed Rust tests and is continuing through the remaining language checks.
Full gate passed Rust/C/Wasm/Python checks, then Go lint failed on an unwritable default staticcheck cache and a full temporary filesystem. Checking writable cache locations and available task-owned build artifacts before rerunning the gate.
Scope blocker: perl/t/00-dist.t:58 hardcodes 25 exports, but the requested 14 additions correctly give 39. That file is outside the packet's exact allowed paths; recorded the required owner exception in NEEDS_OWNER.json without editing the protected test.
Stopped for owner scope decision. All 14 functions are present; 325 fixture rows / 765 assertions pass and changed files pass Perlcritic, perltidy and POD checks. Final Perl change set adds exactly 400 lines versus the pre-port base; the protected export-count assertion prevents GATE GREEN.
