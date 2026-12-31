I will inspect the existing pin, edge and property implementation and the retained replay failures.
I will preserve the current pin values and repair affected consumers without changing library behavior.
I will run focused tests for changed code; the factory owns the full gate run.
Inspection: Kotlin, Java and Excel already exclude Rust pins; PHP still parses the two-column pin file as oracle data. Focused Rust tests are building; next repair PHP discovery and validate replay.
Reproduced PHP failure: Undefined array key 2. Added a pin-file exclusion with a discovery regression that keeps all other oracle tables; validating PHP and existing Rust criteria next.
PHP replay now passes: 2007 exact rows plus 212 f64 and 212 f32 rows. All four Rust test targets passed (26 tests total). Running the focused PHP package checks and mw-test wrapper before final review.
PHP package checks and lint standard v1 passed. The mw-test affected-file selector selected zero Rust tests; retrying with --full and explicit test paths. Also checking the retained Kotlin replay fix without invoking its cleanup script.
Final checks: mw-test --full ran all 26 selected Rust tests successfully (12 seconds); PHP package checks and lint checks passed. Only PHP replay discovery, its regression, the changelog part and these notes changed. Full project gate remains reserved for factory validation.
Completed: retained Kotlin replay also passed all 2431 rows. PHP regression and all focused checks are green; no pin values, library code or plan changed.
