# Worker notes: GRAPHINV-SVERIF-FIX-R3-1-CORE-ERROR-CHARPOLY-SPECTRA

Plan: add three Rust tests to tests/sverif.rs (spectra_c8_cases, charpoly_limits, error_contract)
that resolve the F3 parts of D3.4, D3.8, D3.20; update docs/sverif/report.md for those rows.
Why: the task asks for tests only; no src change. Keep tools/gate.sh green.

- start: reading AGENTS.md, tests/sverif.rs, src/error.rs, src/charpoly.rs, src/spectra API.
- wrote spectra_c8_cases, charpoly_limits, error_contract in tests/sverif.rs; running them next
- 3 tests pass; report rows D3.4/D3.8/D3.20 set to yes; running tools/gate.sh
- 2026-12-07T10:50:56Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-c5ed27ef318e4d8da7aabc92cc59c195.md, tests/sverif.rs.
- 2026-12-07T10:51:56Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-c5ed27ef318e4d8da7aabc92cc59c195.md, tests/sverif.rs.
- 2026-12-07T10:52:56Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-c5ed27ef318e4d8da7aabc92cc59c195.md, tests/sverif.rs.
- 2026-12-07T10:53:57Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-c5ed27ef318e4d8da7aabc92cc59c195.md, tests/sverif.rs.
- done: fmt/clippy fixed (type alias, assert_ne); tools/gate.sh ends GATE GREEN; final commit
