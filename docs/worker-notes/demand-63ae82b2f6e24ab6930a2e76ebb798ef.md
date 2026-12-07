# demand-63ae82b2 notes
Task: pyo3 part (c): import switch in __init__.py, stubs, maturin pyproject, wheels.yml with maturin-action, gate wheel step, docs/python.md.
Plan: read gate.sh wheel step, python/ layout, pyo3 crate; edit; add plain pytest tests; run gate.
- edited __init__.py (pyo3 else ctypes), replay catches both error families, pyproject -> maturin; next gate wheel step
- 2026-12-07T22:22:01Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .gitignore, docs/worker-notes/demand-63ae82b2f6e24ab6930a2e76ebb798ef.md, python/pyproject.toml, python/pyrmgraphinvariants/__init__.py, python/tests/test_replay.py.
- gate wheel step uses maturin; wheels.yml rewritten; next wheel tests + stubs + docs
- wheel tests pass (replay via pyo3, 5 wheel tests); next ruff, docs, overhead numbers, full gate
- docs done; overhead measured (pyo3 4.9us vs ctypes 21.8us triangle_count); running full gate
- 2026-12-07T22:25:02Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: .github/workflows/wheels.yml, .gitignore, docs/python.md, docs/worker-notes/demand-63ae82b2f6e24ab6930a2e76ebb798ef.md, python/pyproject.toml, python/pyrmgraphinvariants/__init__.py, python/pyrmgraphinvariants/__init__.pyi, python/setup.py, python/tests/test_replay.py, python/tests/wheel/test_pyo3_wheel.py, tools/gate.sh.
- 2026-12-07T22:26:04Z launcher: no commit for 61 s; 394 s elapsed. Files changed so far: .github/workflows/wheels.yml, .gitignore, docs/python.md, docs/worker-notes/demand-63ae82b2f6e24ab6930a2e76ebb798ef.md, python/pyproject.toml, python/pyrmgraphinvariants/__init__.py, python/pyrmgraphinvariants/__init__.pyi, python/setup.py, python/tests/test_replay.py, python/tests/wheel/test_pyo3_wheel.py, tools/gate.sh.
- 2026-12-07T22:27:10Z launcher: no commit for 60 s; 460 s elapsed. Files changed so far: .github/workflows/wheels.yml, .gitignore, docs/python.md, docs/worker-notes/demand-63ae82b2f6e24ab6930a2e76ebb798ef.md, python/pyproject.toml, python/pyrmgraphinvariants/__init__.py, python/pyrmgraphinvariants/__init__.pyi, python/setup.py, python/tests/test_replay.py, python/tests/wheel/test_pyo3_wheel.py, tools/gate.sh.
