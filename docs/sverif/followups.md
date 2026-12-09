KEY_TAIL: SVERIF-FIX-R4-1-C-FRESH-REPLAY
TITLE: Replay the fresh points through the C library
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F2 and F3 parts of D5.1 to D5.5. Replay every row of tests/sverif/generated/fresh_points.tsv through the C exports and compare with column `o` and the error column. No ignored tests to turn on.
Files it may change: capi/tests/, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh rows, when capi/tests/replay_fresh.rs fresh_replay runs, then each C result equals column `o` (spectra within k) or the error column.
2. Given a function name in the fresh rows without a C dispatch, when the same test runs, then the test fails and names it.

KEY_TAIL: SVERIF-FIX-R4-2-GO-CGO-FRESH-REPLAY
TITLE: Replay the fresh points through the Go packages
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F2 and F3 parts of D5.9 to D5.14. Replay every row of tests/sverif/generated/fresh_points.tsv through go and go/cgo. No ignored tests to turn on.
Files it may change: go/*_test.go, go/cgo/*_test.go, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh rows, when go/fresh_test.go TestFreshReplay runs, then each pure Go result equals column `o` (spectra within k) or the error column.
2. Given the fresh rows, when go/cgo/fresh_test.go TestFreshReplayCgo runs, then each cgo result equals column `o` (spectra within k) or the error column.

KEY_TAIL: SVERIF-FIX-R4-3-PYTHON-FRESH-REPLAY
TITLE: Replay the fresh points through the Python package
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F2 and F3 parts of D5.16. Replay the rows of tests/sverif/generated/fresh_points.tsv for every function that the Python package exposes, with the f32 aliases. No ignored tests to turn on.
Files it may change: python/tests/, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh rows of the exposed functions, when python/tests/test_replay.py test_fresh_rows_replay runs, then each result equals column `o` (spectra within k) or the error column.
2. Given an exposed computing function without a fresh row, when the same test runs, then the test fails and names it.

KEY_TAIL: SVERIF-FIX-R4-4-PYTHON-EXTENSION-SCOPE
TITLE: Record the Python extension functions as open work
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F3 part of D5.18. The 34 extension functions are not in the Python package (ctypes and pyo3). Name them in PLAN.md as later work with the task id of the owner's row that adds them; the owner gives that id. If the owner gives none, report D5.18 as a gap. No ignored tests to turn on.
Files it may change: PLAN.md, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when it is read, then each of the 34 functions is named as open Python work with a task id.
2. Given docs/sverif/report.md, when D5.18 is read, then it names the ctypes and pyo3 inventories and that task id.

KEY_TAIL: SVERIF-FIX-R4-5-UPSTREAM-SCOPE-CENSUS
TITLE: Census the upstream functions against the plan scope
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve D1.24. The owner first approves an upstream documentation source for PROVENANCE.md, or decides that the unavailable outcome of dod.md D1.24 counts as yes. Without one of these, ask the owner. No ignored tests to turn on.
Files it may change: PROVENANCE.md, PLAN.md, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given an approved source, when the census is read, then each upstream function is in scope, excluded in PLAN.md or listed as a gap.
2. Given the owner decision without a source, when docs/sverif/report.md D1.24 is read, then it records the decision and its date.

KEY_TAIL: SVERIF-FIX-R4-6-LOCAL-TMPDIR-GATE
TITLE: Run the gate with checkout-local temporary folders
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve D7.7. Run the command of dod.md D7.7 in a session that is permitted to set TMPDIR and XDG_CACHE_HOME for tools/gate.sh, and record the exit status and the last line. No ignored tests to turn on.
Files it may change: docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the checkout-local folders, when tools/gate.sh runs, then it exits 0 and its last line is `GATE GREEN`.
2. Given docs/sverif/report.md, when D7.7 is read, then it records that command, the exit status and the last line.
