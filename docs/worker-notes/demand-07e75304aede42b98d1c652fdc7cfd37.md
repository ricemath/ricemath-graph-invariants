Document Graph public functions 13–23 with usage, errors, runnable examples, and related links.
Keep signatures, implementation, tests, and fixtures unchanged; use repository sources only.
Verify documentation with doctests, cargo doc, and the declared project gate.
Confirmed target methods: without_vertex through petersen (13–23). Graph has no spec file; documented limits will follow implementations and PLAN.md.
CodeGraph status names this checkout but index has zero nodes; explore returned no source, so read graph.rs directly.
Added short sections and root-import doctests for the 11 methods; checking the patch for scope and heading placement before focused tests.
All 11 documentation blocks are written; focused doctests started. Structural check verifies section order, root Graph imports, and Usage length.
Focused doctests passed: 46/46. Gate passed fixtures, specs, formatting, clippy, and lint checks; integration tests are running.
Full gate ended GATE GREEN: default and no_std tests, 46 doctests each, warning-free rustdoc, and thumbv7em-none-eabihf build passed.
Initial source comparison hit truncated git output from the command wrapper; reran comparison through the native git executable.
Complete: native git comparison confirms only target rustdoc changed; signatures, implementation, earlier methods, and existing tests match the base. No fixtures changed; all required checks passed.
