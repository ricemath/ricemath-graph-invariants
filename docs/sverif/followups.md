# Disposition of the open independent-check findings

Recheck 5 ran the proof command of each repaired entry again; all passed (see report.md, Recheck 5). Open now: R4-5 and R4-6 only (F3, grade B).

These entries address the findings open at recheck 3. They record repairs and limitations;
they assign no new grade. Historical observations remain in report.md.

## SVERIF-FIX-R4-1 — C fresh replay (F2/F3, D5.1–D5.5)

repaired. `capi/tests/replay_fresh.rs` reads every row of the existing independent
`tests/sverif/generated/fresh_points.tsv` at run time. Exact outputs are compared with
column `o`; spectra use each row's `k64`/`k32` and epsilon-scaled maximum magnitude.
`Exhausted` rows replay the last valid input and its exact value; they are domain census
markers, not error expectations. Every computing name needs dispatch, and the census
requires all 61 functions. Maximum matchings also have disjoint pairs that are graph edges.
The dispatch is regenerated from the C header by `tools/sverif/write_fresh_c_test.py`.

Proof: `cargo test --offline --locked -j 2 -p ricemath-graph-invariants-capi --test replay_fresh`
(`fresh::fresh_replay`). No core result is used as the oracle.

## SVERIF-FIX-R4-2 — Go and cgo fresh replay (F2/F3, D5.9–D5.14)

repaired. `go/fresh_test.go` and `go/cgo/fresh_test.go` pass their own callable tables to
`go/internal/fresh/replay.go`. Every fresh row is dispatched, including f32 and f64 spectra,
exact values, errors with the input name, and exhausted-domain boundary values. Missing
dispatch or a callable with no row fails. Both packages compare directly with column `o`.

Proof: from `go/`, `CGO_ENABLED=1 go test -tags ricemath_capi -run '^TestFreshReplay' -count=1 . ./cgo`
(`TestFreshReplay`, `TestFreshReplayCgo`).

## SVERIF-FIX-R4-3 — Python fresh replay (F2/F3, D5.16)

repaired. `python/tests/test_replay.py::test_fresh_rows_replay` dispatches all exposed
computations and f32 spectrum aliases against the independent oracle. Its public-name
census fails if an exposed computation has no fresh row. Graph results use the fresh
format (order, size, sorted degrees); matching results use their size. Integer polynomials
and Tutte coefficients remain exact; spectra use the row bounds.

Proof: `python3 -m pytest -q -p no:cacheprovider python/tests/test_replay.py -k fresh`,
with `PYTHONPATH=python` and `RICEMATH_GRAPH_INVARIANTS_LIB` naming the built C library.

The replay's edge parser now constructs two-element tuples, and runtime assertions
narrow dynamic results before spectrum comparisons and exact serialization. This
repairs the 12 reported static typing errors without lint exceptions. Proof:
`PYTHONPATH=python pyright python/tests/test_replay.py` reports 0 errors; the full
`python/tests/test_replay.py` run passes 8 tests with the library and reference-stream
environment variables used by the gate. Ruff lint and formatting checks also pass.

## SVERIF-FIX-R4-4 — Python extension scope (F3, D5.18)

repaired. The premise of this finding is stale: both backend implementations and the
public package now expose the 34 extensions. There is no missing addition to put into a
new owner task. `python/tests/test_replay.py::test_extension_functions_exposed` checks the
extension names against callable public names; `test_exposed_functions_all_replayed`
checks coverage. `test_report_names_extensions_exposed` checks the report inventory.
Fresh replay covers all 61 computations, including those extensions. The pyo3 module
is present; executing its fresh replay in an installed wheel remains a factory check.

Proof: `python3 -m pytest -q -p no:cacheprovider python/tests/test_replay.py -k 'fresh or extension or exposed'`.

## SVERIF-FIX-R4-5 — Upstream scope census (F3, D1.24)

cannot be closed in this repository during this task.
Reason: no approved upstream documentation source or owner decision is present, and
this task explicitly prohibits fetching pages. An upstream function census cannot be
inferred from this library's own inventory. The owner must approve a licence-compatible
source and supply it offline, or record the decision accepting the unavailable outcome.
D1.24 remains SKIPPED; no source or decision has been invented.

## SVERIF-FIX-R4-6 — Checkout-local temporary-folder gate (F3, D7.7)

cannot be closed in this session.
Reason: the session explicitly forbids the whole gate. The factory must run the D7.7
command with checkout-local temporary/cache folders and record its exit status and final
line. Earlier default-TMPDIR success is not evidence for that command. D7.7 remains SKIPPED.
The task's overall full-gate criterion likewise awaits factory verification.

## Other historical findings and ignored tests

F1 and D2–D4 were already closed at recheck 3; this task changes no numerical formula,
limit, or fixture. Historical unavailable mutation/source checks are not rerun: the task
prohibits mutation campaigns and fetching pages. No `#[ignore]` exists in the verification
suite to remove. No new grade is assigned.

Proof: `cargo test --offline --locked -j 2 --test sverif --test sverif_followups`;
`each_open_finding_has_a_disposition` checks all six entries, and the binding inventory
checks the current report evidence using run-time reads. Repository-only checks print a
skip line when their containing folder is absent from a distributed crate.
