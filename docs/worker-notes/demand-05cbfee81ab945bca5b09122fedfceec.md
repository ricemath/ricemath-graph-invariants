I will add a standard-library public-function rustdoc check and regression coverage.
I will make the gate run that check and warning-denying rustdoc, and split chained lint checks.
I will prove a temporary lint fault stops the gate, restore the file, and run the full gate.
The gate already denies rustdoc warnings; its lint-standard check has the reported chained-command fault. Added Rust regression tests first; the checker does not exist yet.
Regression tests failed before implementation, then six checker cases passed. The crate scan found seven undocumented extension functions in charpoly, families, and tutte; I will complete their sections as authorized. Ruff found one new long line, which will be split without an exception.
All seven Rust test cases pass in 0.25 seconds, and lint-standard and Clippy checks pass without new exceptions. A temporary forbidden lint comment made the actual gate exit 1 at check_lints, without GATE GREEN; the original file was restored in a finally block. The full clean gate is next.
Completed: the clean full gate ended with GATE GREEN, including both feature modes, 69 doctests per mode, warning-denying rustdoc, and the microcontroller build. The new Rust regression suite passes in under one second. Temporary lint-fault proof: gate exited 1 at check_lints; the fault was removed before the green run. No fixtures or lint exceptions changed.
