Continue the validation-report lint cleanup and resolve the retained function-budget finding.
Read PLAN.md and AGENTS.md, inspect the current diff, and preserve the report output and public API.
Reduce unnecessary added functions, run focused checks, then run the declared project gate.
The retained implementation passes both example tests; removed the table-selection, epsilon, and polynomial-copy wrappers to reduce added functions by three without changing arithmetic.
Focused tests pass and report JSON is byte-identical; also folded report_entries into write_report and inlined bound predicates to keep the function count below budget under simpler counters. Gate is running.
Removed the single-number parser wrapper as well; non-generic function additions now total 12 against the authorized base. Public API files and fixtures remain unchanged; gate has passed lint checks and is replaying bindings.
