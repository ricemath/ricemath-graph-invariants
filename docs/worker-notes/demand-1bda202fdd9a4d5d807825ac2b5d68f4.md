# Worker notes: GRAPHINV-SVERIF-FIX-R2-1-RUSTDOC-CITATIONS

Plan: add a `# Citation` and a `# Number type` rustdoc section to each public function named in a spec `functions:` list.
Citation text and locators are copied from spec/*.yaml only (read: none stays read: none, locator missing stays missing).
charpoly functions state the exact-integer rule (checked i128/u128, overflow is NoValue).
Tests: tests/fn_docs.rs rustdoc_citation_status and rustdoc_number_type_rule. Only `///` lines change in src/.
- added graph.rs/poly.rs citation status none; wrote tests rustdoc_citation_status, rustdoc_number_type_rule
- report.md fix note added; gate running
- clippy doc_markdown: backticked locators; rerunning gate
- 2026-12-07T06:22:05Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-1bda202fdd9a4d5d807825ac2b5d68f4.md, src/charpoly.rs, src/chromatic.rs, src/families.rs, src/graph.rs, src/independence.rs, src/matching.rs, src/metric.rs, src/poly.rs, src/spectrum.rs, src/trees.rs.
- 2026-12-07T06:23:06Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-1bda202fdd9a4d5d807825ac2b5d68f4.md, src/charpoly.rs, src/chromatic.rs, src/families.rs, src/graph.rs, src/independence.rs, src/matching.rs, src/metric.rs, src/poly.rs, src/spectrum.rs, src/trees.rs.
- 2026-12-07T06:24:09Z launcher: no commit for 60 s; 365 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-1bda202fdd9a4d5d807825ac2b5d68f4.md, src/charpoly.rs, src/chromatic.rs, src/families.rs, src/graph.rs, src/independence.rs, src/matching.rs, src/metric.rs, src/poly.rs, src/spectrum.rs, src/trees.rs.
- 2026-12-07T06:25:11Z launcher: no commit for 62 s; 428 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-1bda202fdd9a4d5d807825ac2b5d68f4.md, src/charpoly.rs, src/chromatic.rs, src/families.rs, src/graph.rs, src/independence.rs, src/matching.rs, src/metric.rs, src/poly.rs, src/spectrum.rs, src/trees.rs.
- 2026-12-07T06:26:13Z launcher: no commit for 60 s; 490 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-1bda202fdd9a4d5d807825ac2b5d68f4.md, src/charpoly.rs, src/chromatic.rs, src/families.rs, src/graph.rs, src/independence.rs, src/matching.rs, src/metric.rs, src/poly.rs, src/spectrum.rs, src/trees.rs.
- 2026-12-07T06:27:14Z launcher: no commit for 60 s; 550 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-1bda202fdd9a4d5d807825ac2b5d68f4.md, src/charpoly.rs, src/chromatic.rs, src/families.rs, src/graph.rs, src/independence.rs, src/matching.rs, src/metric.rs, src/poly.rs, src/spectrum.rs, src/trees.rs.
- 2026-12-07T06:28:14Z launcher: no commit for 60 s; 611 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-1bda202fdd9a4d5d807825ac2b5d68f4.md, src/charpoly.rs, src/chromatic.rs, src/families.rs, src/graph.rs, src/independence.rs, src/matching.rs, src/metric.rs, src/poly.rs, src/spectrum.rs, src/trees.rs.
