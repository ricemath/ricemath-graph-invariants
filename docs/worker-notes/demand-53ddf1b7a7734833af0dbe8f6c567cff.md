# Worker notes: GRAPHINV-CROSS-1-SVERIF

Plan: two tests in tests/sverif.rs fail under qemu cross runs.
- float_is_sealed: builds a control program with host rustc against the rlib built for the cross target (E0461 target mismatch). Fix: pass the test's own target triple to rustc, or skip-compile check consistently.
- fresh_property_identities: a wall-clock assert (time budget) fails under qemu emulation slowness. Fix: scale/skip the time bound when the run is emulated, not change results.
No fixture or tolerance change.
- 2026-12-07T23:20:28Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-53ddf1b7a7734833af0dbe8f6c567cff.md, tests/sverif.rs.
- 2026-12-07T23:21:29Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-53ddf1b7a7734833af0dbe8f6c567cff.md, tests/sverif.rs.
- 2026-12-07T23:22:29Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-53ddf1b7a7734833af0dbe8f6c567cff.md, tests/sverif.rs.
- 2026-12-07T23:23:29Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/worker-notes/demand-53ddf1b7a7734833af0dbe8f6c567cff.md, tests/sverif.rs.
- 2026-12-07T23:24:30Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: docs/worker-notes/demand-53ddf1b7a7734833af0dbe8f6c567cff.md, tests/sverif.rs.
- Done: compile_outside passes --target <own triple> (own_triple/build_triple read the cargo target folder from the exe path, checked against `rustc --print target-list`); fresh_property_identities skips the 5 s CPU bound only when the build arch differs from the rustc host arch (runs_emulated). New test build_triple_reads_the_target_folder.
- Host sverif: 19 passed. tools/gate.sh: GATE GREEN. qemu-*-static is not installed here, so the cross runs were not repeated.
- Last line: finished, committing.
