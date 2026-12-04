Implement the XLL user guide and executable documentation check in the assigned paths.
Read the plan, provenance rules, declarations and harness before writing the check.
Write the check first, demonstrate failure without the guide, then document the exported API.
Run focused harness checks and the declared project gate; leave git writes to the launcher.
Read all XLL sources and the gate; wrote the documentation check first and connected it to the fixed harness translation unit. Windows Rust target is absent; checking available local build paths next.
The parser-only focused driver fails as intended: guide missing. MinGW compilation found a format portability issue, now fixed; lint checks are in progress. The real UDF execution still requires the absent Windows Rust target.
Wrote the guide and the sole README bullet. Missing-guide failure is demonstrated; fixing lint findings and generating the displayed example from the native C library before testing mutations.
Generated the example text using native C exports. Parser-only checks pass and reject altered output (printing the changed line), a missing registered ID, missing marker and an extra output line; restored the guide after each mutation.
The full gate stopped at the lint-exception baseline: a second include suppression is not allowed. Removed it and am checking the actual warning; also made the parser stop after its first output mismatch to avoid reading a failed stream.
MinGW compilation and cppcheck pass. Using a named documentation-test include in the fixed one-translation-unit harness avoids adding a lint exception; clang-tidy is checking it. The complete gate is running again.
- 2026-12-04T15:17:08Z launcher: no commit for 60 s; 428 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/worker-notes/demand-3a3a7b8c09914a6c80fefc275edce769.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
