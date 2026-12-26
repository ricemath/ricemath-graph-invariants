# worker notes GRAPHINV-GITHUB-GATE-RUNS-ONLY-FOR-SHARED-BRANCHES
- Plan: replace ci.yml trigger line with task text; update the one old-line assert in .github/workflows/gate-prerequisites.mjs:233; add one CHANGELOG line under an Unreleased heading.
- Run only node --test on gate-prerequisites.mjs and a yaml/ci check; not full gate.
- Done: ci.yml, gate-prerequisites.mjs assert, CHANGELOG line committed. node --test name-pattern test passes. Full gate not run (session limit).
