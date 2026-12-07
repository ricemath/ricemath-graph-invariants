# Worker notes: GRAPHINV-SVERIF-FIX-R2-1-RUSTDOC-CITATIONS

Plan: add a `# Citation` and a `# Number type` rustdoc section to each public function named in a spec `functions:` list.
Citation text and locators are copied from spec/*.yaml only (read: none stays read: none, locator missing stays missing).
charpoly functions state the exact-integer rule (checked i128/u128, overflow is NoValue).
Tests: tests/fn_docs.rs rustdoc_citation_status and rustdoc_number_type_rule. Only `///` lines change in src/.
- added graph.rs/poly.rs citation status none; wrote tests rustdoc_citation_status, rustdoc_number_type_rule
- report.md fix note added; gate running
- clippy doc_markdown: backticked locators; rerunning gate
