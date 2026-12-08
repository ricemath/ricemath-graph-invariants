# Worker notes: GRAPHINV-PYPI-NAME-PYRMATH

- Done: git mv of the one tracked Python package folder to the pyrmath name.
- Done: rewrote the old prefix in the 23 tracked files that named it, using literal paths (no xargs, per owner rule).
- Done: added gate step "Python: package name prefix is pyrmath" before the first Python lint step.
- Gate run 1: failed only because this notes file named the old prefix. Fixed by rewording this file.
- Next: rerun tools/gate.sh and check it ends with GATE GREEN and the wheel step is not SKIPPED.
- 2026-12-08T14:32:26Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/workflows/wheels.yml, .gitignore, README.md, docs/python.md, docs/worker-notes/demand-fc88e9d7e91f49bd805fd65a9a0b11c6.md, python/README.md, python/examples/example.py, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/check.sh, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs.
- 2026-12-08T14:33:27Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .github/workflows/wheels.yml, .gitignore, README.md, docs/python.md, docs/worker-notes/demand-fc88e9d7e91f49bd805fd65a9a0b11c6.md, python/README.md, python/examples/example.py, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/check.sh, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs.
- 2026-12-08T14:34:28Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: .github/workflows/wheels.yml, .gitignore, README.md, docs/python.md, docs/worker-notes/demand-fc88e9d7e91f49bd805fd65a9a0b11c6.md, python/README.md, python/examples/example.py, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/check.sh, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs.
- 2026-12-08T14:35:28Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: .github/workflows/wheels.yml, .gitignore, README.md, docs/python.md, docs/worker-notes/demand-fc88e9d7e91f49bd805fd65a9a0b11c6.md, python/README.md, python/examples/example.py, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/check.sh, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs.
