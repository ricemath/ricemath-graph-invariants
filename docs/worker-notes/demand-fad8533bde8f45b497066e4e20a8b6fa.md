Review the existing family-count implementation and the reported function-budget excess.
Reduce new helper functions by reusing the permitted oracle functions where appropriate.
Preserve the formulas, generated fixtures, and independent validation routes.
Run the focused Rust tests and project gate before handing in the change.
Focused family-count tests pass; generator duplicates existing rooted-tree methods and graph traversal. Reuse those seed methods and retain exact-series and census checks.
Reduced the generator from seven functions to two using seed oracle routines. Fixed one ruff assertion-style finding; system Python lacks oracle dependencies, so checking an existing offline oracle environment before regeneration.
