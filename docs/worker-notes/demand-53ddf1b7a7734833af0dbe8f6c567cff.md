# Worker notes: GRAPHINV-CROSS-1-SVERIF

Plan: two tests in tests/sverif.rs fail under qemu cross runs.
- float_is_sealed: builds a control program with host rustc against the rlib built for the cross target (E0461 target mismatch). Fix: pass the test's own target triple to rustc, or skip-compile check consistently.
- fresh_property_identities: a wall-clock assert (time budget) fails under qemu emulation slowness. Fix: scale/skip the time bound when the run is emulated, not change results.
No fixture or tolerance change.
