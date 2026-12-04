I will inspect the repository rules and the three named Go test files.
I will clear the listed lint findings while preserving assertions and arithmetic.
I will reduce only the corresponding baseline entries and run focused tests and the project gate.
The named paths resolve to go/; the baseline already has no entries for these tests.
I am checking live lint diagnostics before replacing ignored errors with explicit test failures.
The configured Go lint passed before edits; its default errcheck ignores blank assignments. All 54 listed ignored errors now fail their tests explicitly; baseline entries were already absent.
The first focused run caught one redeclaration after adding error checks; corrected it and split independent walk-count cases to keep functions short. Retrying from the Go module directory.
Go tests passed in 3.125 seconds; lint requested a smaller matching identity test after explicit checks increased its statements. Split the complete/empty cases with formulas unchanged; full gate is running.
Rust clippy, fixture manifest verification, spec checks, and lint baseline/self-tests passed in the gate. No fixture, public API, or baseline file was edited.
