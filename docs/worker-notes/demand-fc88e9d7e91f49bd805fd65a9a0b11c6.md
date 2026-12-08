# Worker notes: GRAPHINV-PYPI-NAME-PYRMATH

- Plan: git mv the one tracked package folder python/pyrmgraphinvariants to python/pyrmathgraphinvariants (only path that matches the awk rule).
- Then rewrite pyrm/PYRM names in the 23 tracked files that name them, using literal file paths (no xargs, per owner rule).
- Add gate step "Python: package name prefix is pyrmath" to tools/gate.sh before the first Python step.
- Run tools/gate.sh and check it ends with GATE GREEN.
