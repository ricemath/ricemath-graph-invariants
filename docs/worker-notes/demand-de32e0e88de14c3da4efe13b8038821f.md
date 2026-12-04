I will inspect the plan and wasm interface, then write the Excel dispatch tests before implementation.
I will add the four characteristic-polynomial custom functions, strict TypeScript tooling, and gate steps.
I will use the owner's narrow wasm extension only if the required existing Rust functions are absent.
I will run focused checks and the declared gate, recording outcomes and timings here.
Initial inspection: wrapper has 27 invariants and no f64 namespace; dispatch test written first and fails on missing engine.ts as intended. Owner extension needed for the two missing polynomials.
Base 06ec7ca504f4 also has only 27 invariants; current Rust modules contain 61. Adding 34 missing safe core dispatch routes and additive f64 names without changing legacy calls.
