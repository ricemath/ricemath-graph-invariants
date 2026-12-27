# Worker notes
- Review: the two flagged .github files already equal base on this head (no diff).
- Work done on head: gate.sh pyright step and tool list; _errors.py annotations; test_package.py shell=False.
- Failing: setup coverage needs pyright, setup script (.github/workflows/gate-setup.sh) is outside packet scope.
- Next: measure pyright completeness and list failing node tests; then ask owner for scope if needed.
