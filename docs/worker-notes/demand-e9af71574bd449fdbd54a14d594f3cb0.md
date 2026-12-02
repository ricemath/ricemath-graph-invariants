Implement the four chromatic helpers within the assigned file set.
Start with failing Rust integration tests; generate exact oracle data independently.
Check graph capacity, checked evaluation and colouring identities, then run the gate.
Initial integration test added; expect unresolved imports before implementation. CodeGraph index is empty; read the assigned module and existing replay patterns directly.
Four APIs implemented. Added exact saturation-ordered colourability search so chromatic_index can handle dense line graphs without polynomial expansion; oracle generator written with independent checks.
Generated 173 rows using the specified interpreter with standard-library-only independent routes; all route pairs agree. Full replay and family property tests are now running.
Focused tests pass (173 exact rows plus identities and limits, about one second). Clippy found two test-style issues, now fixed; gate requested See also rustdoc sections, now added.
Gate has passed fixture integrity, spec coverage, rustdoc, formatting, Clippy and Python lint. Running complete Rust tests, no_std checks and documentation next.
Final gate ends GATE GREEN: full tests, no_std tests, rustdoc, Clippy, fixture integrity, specs and microcontroller build all pass. Four requested functions, generator, generated data and tests are complete; no push or publish performed.
