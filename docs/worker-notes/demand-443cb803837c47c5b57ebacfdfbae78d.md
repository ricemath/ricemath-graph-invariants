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
