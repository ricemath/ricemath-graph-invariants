Plan: fix c-release.yml (mkdir -p target before rustc, undefined LIB_ names, missing tools/folders), add test in tests/ checking LIB_ names are in env, CHANGELOG 0.2.0 line. Run only focused tests, not full gate.
Fixed: setup-python added (python used w/o install); rustfmt on test file. Next: run focused test.
Last: committed; focused tests pass (2/2), fmt ok.
