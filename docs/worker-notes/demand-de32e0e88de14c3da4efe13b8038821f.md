I will inspect the plan and wasm interface, then write the Excel dispatch tests before implementation.
I will add the four characteristic-polynomial custom functions, strict TypeScript tooling, and gate steps.
I will use the owner's narrow wasm extension only if the required existing Rust functions are absent.
I will run focused checks and the declared gate, recording outcomes and timings here.
Initial inspection: wrapper has 27 invariants and no f64 namespace; dispatch test written first and fails on missing engine.ts as intended. Owner extension needed for the two missing polynomials.
Base 06ec7ca504f4 also has only 27 invariants; current Rust modules contain 61. Adding 34 missing safe core dispatch routes and additive f64 names without changing legacy calls.
Excel package and gate steps are written. Native wasm unit tests pass; strict Excel checks pass. Adding a separate native reference replay for all 34 new functions before the full gate.
Native tests passed. Host lacks wasm32-unknown-unknown; wasm build cannot run here. Split the extension dispatcher to meet the 80-line lint; checking native reference replay and full gate next.
Gate stopped at the new native replay function length lint. Replaced repetitive replay statements with a macro table; corrected test type annotations. Existing wrapper JavaScript strict checking passes.
Native replay now proves all 34 additions against core results (END 34). Strict Clippy passes. Improving wrapper decoded-result assertions and checking full gate; wasm execution remains unavailable on this host.
Full gate is in Rust test compilation. Added f64 integer checks; native reference mode preserves legacy fixture output. Grouping additive type declarations to keep the extension small.
Missing-tool gate branch ends GATE GREEN; malformed eslint-disable comments fail with file and line, and a named next-line rule with reason passes. Compacting extension dispatch into the same table-macro style as the existing dispatcher.
Reused the native exact replay table for the added functions. Missing-tool and malformed-exception checks passed; Excel large-integer coverage now includes K16. No existing signatures or errors changed.
Gate has passed Rust, C, documentation, and no_std checks; wasm steps correctly skip the absent target. Final compact dispatcher and native replay are being rechecked before the final gate run.
Gate reached Go staticcheck but its default cache is read-only in this sandbox. Rerunning unchanged gate with XDG_CACHE_HOME under target/. Excel-specific changes stay within 400 lines; additional wasm files implement the owner-authorized 61-function prerequisite.
Reference replay is restricted to the 34 authorized additions so later public functions cannot expand this row. Error factories accept Office error objects as well as Error instances. Final gate is running with a writable cache.
Supplemental Node smoke tests passed for initialization, all four adapters, signed integers above 2^53, every error category, exception identity, and an Office-style error object factory.
