Continue the validation-report lint cleanup and resolve the retained function-budget finding.
Read PLAN.md and AGENTS.md, inspect the current diff, and preserve the report output and public API.
Reduce unnecessary added functions, run focused checks, then run the declared project gate.
The retained implementation passes both example tests; removed the table-selection, epsilon, and polynomial-copy wrappers to reduce added functions by three without changing arithmetic.
Focused tests pass and report JSON is byte-identical; also folded report_entries into write_report and inlined bound predicates to keep the function count below budget under simpler counters. Gate is running.
