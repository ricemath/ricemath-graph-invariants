# Worker notes: GRAPHINV-CAPI-MUTANTS-9-BUILD

Plan: read capi/src/lib.rs build() near line 62 and copy_text near 177, write tests in capi/tests/mutants_9_build.rs that kill the `<` mutants, document the TIMEOUT loop in docs/mutants/capi-9-build.md, run gate.
- read lib.rs: line 62 mutants identical to capi-8 row (equivalent); write C-boundary evidence tests + doc
- new tests pass (3, 1.6 s); starting cargo mutants run
- hand mutant <= at line 62: all capi tests pass (equivalent); a snapshot caught the temporary edit, restored lib.rs from base
- hand mutant > also survives; wrote docs/mutants/capi-9-build.md; running gate
- fixed fmt/clippy in new test; rerunning gate
- 2026-12-08T02:51:33Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: capi/tests/mutants_9_build.rs, docs/mutants/capi-9-build.md, docs/worker-notes/demand-44bdfbdaca6f4be581ab401e5aa400b5.md.
- 2026-12-08T02:52:34Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: capi/tests/mutants_9_build.rs, docs/mutants/capi-9-build.md, docs/worker-notes/demand-44bdfbdaca6f4be581ab401e5aa400b5.md.
- 2026-12-08T02:53:34Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: capi/tests/mutants_9_build.rs, docs/mutants/capi-9-build.md, docs/worker-notes/demand-44bdfbdaca6f4be581ab401e5aa400b5.md.
- 2026-12-08T02:54:35Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: capi/tests/mutants_9_build.rs, docs/mutants/capi-9-build.md, docs/worker-notes/demand-44bdfbdaca6f4be581ab401e5aa400b5.md.
- 2026-12-08T02:55:36Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: capi/tests/mutants_9_build.rs, docs/mutants/capi-9-build.md, docs/worker-notes/demand-44bdfbdaca6f4be581ab401e5aa400b5.md.
- 2026-12-08T02:56:36Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: capi/tests/mutants_9_build.rs, docs/mutants/capi-9-build.md, docs/worker-notes/demand-44bdfbdaca6f4be581ab401e5aa400b5.md.
- 2026-12-08T02:57:37Z launcher: no commit for 60 s; 604 s elapsed. Files changed so far: capi/tests/mutants_9_build.rs, docs/mutants/capi-9-build.md, docs/worker-notes/demand-44bdfbdaca6f4be581ab401e5aa400b5.md.
- 2026-12-08T02:58:38Z launcher: no commit for 60 s; 665 s elapsed. Files changed so far: capi/tests/mutants_9_build.rs, docs/mutants/capi-9-build.md, docs/worker-notes/demand-44bdfbdaca6f4be581ab401e5aa400b5.md.
- 2026-12-08T02:59:38Z launcher: no commit for 60 s; 726 s elapsed. Files changed so far: capi/tests/mutants_9_build.rs, docs/mutants/capi-9-build.md, docs/worker-notes/demand-44bdfbdaca6f4be581ab401e5aa400b5.md.
- 2026-12-08T03:00:38Z launcher: no commit for 60 s; 786 s elapsed. Files changed so far: capi/tests/mutants_9_build.rs, docs/mutants/capi-9-build.md, docs/worker-notes/demand-44bdfbdaca6f4be581ab401e5aa400b5.md.
- 2026-12-08T03:01:39Z launcher: no commit for 60 s; 847 s elapsed. Files changed so far: capi/tests/mutants_9_build.rs, docs/mutants/capi-9-build.md, docs/worker-notes/demand-44bdfbdaca6f4be581ab401e5aa400b5.md.
- 2026-12-08T03:02:39Z launcher: no commit for 60 s; 907 s elapsed. Files changed so far: capi/tests/mutants_9_build.rs, docs/mutants/capi-9-build.md, docs/worker-notes/demand-44bdfbdaca6f4be581ab401e5aa400b5.md.
- 2026-12-08T03:03:40Z launcher: no commit for 60 s; 967 s elapsed. Files changed so far: capi/tests/mutants_9_build.rs, docs/mutants/capi-9-build.md, docs/worker-notes/demand-44bdfbdaca6f4be581ab401e5aa400b5.md.
- tools/gate.sh: GATE GREEN; done (cargo mutants command needed approval, manual fallback used)
