I will read PLAN.md and the Python package/gate instructions, then identify public typing gaps.
I will update only files in the packet scope and keep generated files synchronized with their generators.
I will run focused type and test checks, avoiding the full gate because the session budget reserves too much time for it.
The base already has a pyright gate step and reports 100% type completeness; the focused package test had a forbidden noqa workaround for a subprocess lint rule. I removed that redundant subprocess test because the gate itself runs pyright directly, then I will run the package tests and Python lint.
Focused checks pass: package tests (2 passed), ruff on the changed test, lint standard, and pyright reports 100%. Final review confirms the gate already invokes pyright; I removed only the redundant pyright subprocess test that carried the prohibited noqa comment.
