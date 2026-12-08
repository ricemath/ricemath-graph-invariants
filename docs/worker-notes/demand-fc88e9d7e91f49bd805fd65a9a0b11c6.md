# Worker notes: GRAPHINV-PYPI-NAME-PYRMATH (attempt 2, post-check fixes)

- Rename is already in the tree: the old-prefix grep prints nothing and the worktree is clean.
- Plan: fix the post-check findings (pyright, vulture, refurb) in python/pyrmathgraphinvariants/*.py and python/tests/test_package.py with minimal, behaviour-preserving edits.
- Then run tools/gate.sh and confirm the last line is GATE GREEN.
