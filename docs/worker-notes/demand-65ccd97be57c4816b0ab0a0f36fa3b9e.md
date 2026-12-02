Implement the JavaScript wrapper and declarations from the existing WebAssembly ABI.
Read the repository plan and ABI before writing, keeping changes within the task paths plus this required note.
Validate the named Node examples, strict JavaScript type checking, and the project gate.
Leave git writes and publication to the launcher.
Read the ABI and lint settings; initial Node import fails with ERR_MODULE_NOT_FOUND as expected. Implemented the table-driven wrapper; next add declarations and run build/type checks.
Added explicit API declarations and wrapper documentation. Running strict tsc and the offline wasm release build before focused Node checks.
Offline wasm build and tsc passed. Node prints 33 11 38; Petersen gives 2000n, 3 and the documented polynomial. Focused assertions cover high-word BigInt, errors, every member, f32, memory growth and source forms; all pass. Next run the full gate.
The gate has passed fixture integrity, specs, Rust formatting/clippy, and lint baseline checks; JavaScript lint is running. Reviewed declarations and clarified dimension/grid parameter names without changing behavior.
JavaScript lint passed in the gate; export/declaration/package checks also passed (exactly 3 exports and 11/4/33 interface members). Rust and C test suites are passing so far; awaiting remaining gate steps.
The gate passed host tests, C thread tests, wasm unit tests, validation report comparison, and no_std host tests; now checking documentation and remaining platform steps. No implementation failures found.
Completed: `nice -n 10 cargo build --offline --locked --release -j 2 -p ricemath-graph-invariants-wasm --target wasm32-unknown-unknown` succeeded; `tsc -p tools/lint/tsconfig.lint.json` reported nothing; Node checks passed with `33 11 38`, `2000n`, `3`, and the documented polynomial. `nice -n 10 sh tools/gate.sh` exited 0 with last line `GATE GREEN`. Work is complete; launcher handles commits.
