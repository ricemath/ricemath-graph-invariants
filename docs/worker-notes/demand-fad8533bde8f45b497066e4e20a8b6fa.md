Review the existing family-count implementation and the reported function-budget excess.
Reduce new helper functions by reusing the permitted oracle functions where appropriate.
Preserve the formulas, generated fixtures, and independent validation routes.
Run the focused Rust tests and project gate before handing in the change.
Focused family-count tests pass; generator duplicates existing rooted-tree methods and graph traversal. Reuse those seed methods and retain exact-series and census checks.
Reduced the generator from seven functions to two using seed oracle routines. Fixed one ruff assertion-style finding; system Python lacks oracle dependencies, so checking an existing offline oracle environment before regeneration.
Regenerated all 145 data rows in 2.79 seconds with the existing offline oracle environment; every exact value and error matches the prior data. Gate lint, default tests, and report comparison pass; no_std and documentation checks are finishing.
Complete: removed five generator functions by reusing the seed oracle; regeneration preserved all 145 data rows, focused tests pass, and the full project gate ended with GATE GREEN, including no_std and microcontroller checks.
