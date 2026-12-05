I will inspect the repository rules and existing CI prerequisite checks.
I will add the release metadata validation and regression tests before implementation.
I will preserve blank owner fields and pinned CI actions, then run focused tests and tools/gate.sh.
Only the requested release paths, gate step, and this required work record will change.
Confirmed missing CI files, existing prerequisite regression suite, blank CITATION owner fields, and MISS_HIT 0.9.44. Adding release-step regression tests first.
The first regression run failed as expected: all three release tests lacked .zenodo.json. Added blank metadata, pinned workflow, prerequisite installer, and standard-library gate validation; focused tests now run against implementation.
All 53 focused tests pass, including both DOI rejection cases. Full gate passed release metadata, fixture/spec checks, Rust formatting and clippy; C checks are running.
Added edge coverage for publication date, creator and citation ORCID, release date, title/license mismatch, CFF version, and explicitly empty fields. Added a workflow trigger/order/pinning regression test. CI setup also installs local TypeScript for the ESLint configuration.
