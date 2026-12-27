# Worker notes
- Review: the two flagged .github files already equal base on this head (no diff).
- Work done on head: gate.sh pyright step and tool list; _errors.py annotations; test_package.py shell=False.
- Failing: setup coverage needs pyright, setup script (.github/workflows/gate-setup.sh) is outside packet scope.
- Next: measure pyright completeness and list failing node tests; then ask owner for scope if needed.
- Pyright verifytypes: 100% (103/103 public names). Head already has the typing fixes.
- Node prereq tests: 22 fail because gate-setup.sh does not install pyright; fix needs .github files (out of scope) -> NEEDS_OWNER.json.
- pytest python/tests: 1207 pass, 8 fail (replay and wheel; RICEMATH_WHEEL env missing). Not checked against base.
- Stopping here; the run needs the owner's decision on scope.
