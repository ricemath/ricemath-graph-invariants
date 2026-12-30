
## Unreleased: gate scope

- Review gate: with `SKYBUILD_REVIEW_BASE` set, `tools/gate.sh` first runs only the steps of the languages that the change touches (`tools/gate_scope.py`); a failing step runs the whole gate. The merge gate is unchanged.
