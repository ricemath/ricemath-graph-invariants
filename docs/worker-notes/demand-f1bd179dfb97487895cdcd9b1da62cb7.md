Plan: fix mkdir -p target in c-release.yml, check other steps for missing tools/vars/folders, add $LIB_ check to tests, add changelog line. Why: 0.2.0 C archive workflow fails.
Found: mkdir present; test expected 5 pins, file has 6 -> fixed; added LIB_ check tests. Running c_release_workflow tests.
Done: 8/8 c_release_workflow tests pass; pin regex OK on all 6 uses lines. Last line before stop.
