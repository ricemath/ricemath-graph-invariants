I will add a standard-library public-function rustdoc check and regression coverage.
I will make the gate run that check and warning-denying rustdoc, and split chained lint checks.
I will prove a temporary lint fault stops the gate, restore the file, and run the full gate.
The gate already denies rustdoc warnings; its lint-standard check has the reported chained-command fault. Added Rust regression tests first; the checker does not exist yet.
