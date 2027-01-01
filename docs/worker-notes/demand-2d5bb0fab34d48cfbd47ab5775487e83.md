I read PLAN.md and all four current gate scripts; each has a successful SKIPPED branch.
I will replace only those branches and add the requested restricted-PATH gate step.
I will run the new step directly and inspect the scoped diff; the full gate is out of budget.
The focused gate step passed and confirmed all four scripts report their own missing tool with status 1.
The stale-text search, SKIPPED search, and git diff --check found no issues; I will record final scope and evidence.
Final: requested script changes, gate step, and changelog entry are in place; the whole gate was not run per task budget.
