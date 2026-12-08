# Worker notes: GRAPHINV-PYPI-NAME-PYRMATH

- Done: git mv of the one tracked Python package folder to the pyrmath name.
- Done: rewrote the old prefix in the 23 tracked files that named it, using literal paths (no xargs, per owner rule).
- Done: added gate step "Python: package name prefix is pyrmath" before the first Python lint step.
- Gate run 1: failed only because this notes file named the old prefix. Fixed by rewording this file.
- Next: rerun tools/gate.sh and check it ends with GATE GREEN and the wheel step is not SKIPPED.
