# Worker notes: GRAPHINV-PYPI-NAME-PYRMATH (attempt 2, post-check fixes)

- Rename is already in the tree: the old-prefix grep prints nothing and the worktree is clean.
- Plan: fix the post-check findings (pyright, vulture, refurb) in python/pyrmathgraphinvariants/*.py and python/tests/test_package.py with minimal, behaviour-preserving edits.
- Then run tools/gate.sh and confirm the last line is GATE GREEN.
- 2026-12-08T14:44:26Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .git-msg/GRAPHINV-PYPI-NAME-PYRMATH.txt, .github/workflows/wheels.yml, .gitignore, README.md, docs/python.md, docs/worker-notes/demand-fc88e9d7e91f49bd805fd65a9a0b11c6.md, python/README.md, python/examples/example.py, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/check.sh, python/pyo3/src/functions.rs.
- 2026-12-08T14:45:26Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .git-msg/GRAPHINV-PYPI-NAME-PYRMATH.txt, .github/workflows/wheels.yml, .gitignore, README.md, docs/python.md, docs/worker-notes/demand-fc88e9d7e91f49bd805fd65a9a0b11c6.md, python/README.md, python/examples/example.py, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/check.sh, python/pyo3/src/functions.rs.
