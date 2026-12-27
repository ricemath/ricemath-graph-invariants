I will inspect package, notice, and gate paths named by task.
I will add generated third-party licence text and sync distributed copies.
I will fix wheel/npm/C archive packaging and focused checks.
I will avoid full gate because its measured duration exceeds safe session budget.
Confirmed generated NOTICE current; go/NOTICE and python/NOTICE match.
Fixed workflow-template test to account for licence copies staged before maturin wheel builds.
The first npm run hit read-only default cache; reran with task /tmp cache and all four tests passed.
