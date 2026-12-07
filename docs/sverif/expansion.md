# Expansion after release 0.1

Draft scope, not a change to PLAN.md or authorization to implement. Inputs read:
AGENTS.md, PLAN.md (scope, exclusions, C1–C9), PROVENANCE.md, all 18 specs,
Rust root exports and Graph public signatures, and docs/sverif/dod.md.
The four proposed specs use the existing spec fields but stay outside spec/.
No code, fixtures, dependencies, published API or task plan changes here.

SKIPPED: pinned upstream documentation, adjacent-module names/docstrings and
book/paper text are not available in the allowed repository inputs. The session
prohibits network access; no download was attempted. This is a repository-based
shortlist, not a complete upstream census. Upstream function availability is
unverified. NetworkX is unpinned and unread; it is not an oracle commitment.
Book/paper citations below remain locator missing, read none. Licence statements
are checked against PROVENANCE.md, not a fresh upstream distribution audit.

Current baseline matters: spec/tutte_more.yaml already implements flow and
reliability polynomials; spec/families_euler.yaml already implements unlabeled
connected counts and forests. Other extensions include matching numbers,
eccentricity, domination, rooted trees, distance/Seidel polynomials and walks.
These are not new candidates despite older PLAN.md later-work wording.

Source keys and terms:

- R: repository specifications/API, MIT OR Apache-2.0; user-work examples below
  are design inferences from these contracts, not measured demand.
- B: Biggs, Algebraic Graph Theory; G: Godsil, Algebraic Combinatorics;
  BM: Bondy and Murty, Graph Theory; HP: Harary and Palmer, Graphical Enumeration;
  GV: Golub and Van Loan, Matrix Computations. As-published books, citation only;
  no text or code redistribution permission inferred, no source text read.
- M: mpmath 1.3.0; N: numpy 2.3.5; S: scipy 1.16.3; Y: sympy 1.14.0.
  Each BSD-3-Clause per PROVENANCE.md; proposed oracle calls only, no code port.
- No external dataset is proposed. Any later census/table import needs its own
  source terms and owner check; generate values independently instead.

Every size below counts medium rows. A core row includes Rust, spec, independent
oracle/generator work, generated fixtures and tests: 1–2 rows for a small function.
BIND adds 6–10 rows per function: C 1–2, wasm 1, Go pure/cgo 2–3, ctypes 1,
pyo3 1–3. These are planning estimates, not claims of current binding coverage.
Absent pyo3 requires an owner-approved bootstrap (another 2–4 rows shared across
functions), or an explicit done-bar deferral as allowed by dod.md D5.18.
Batch/constructor outputs may need the upper binding estimate for ABI design.
No binding is silently free because Rust has a wrapper. Split writing at useful
boundaries below 40 minutes per row, with separate test time.

| ID / kind | Name and Rust signature sketch | User reason and source | Source / licence; proposed oracle | Core size + bindings | Needs / scope and exclusion review |
|---|---|---|---|---|---|
| C1 Convenience | `from_adjacency_rows(rows: &[u32]) -> Result<Graph, Error>` | Users with bitset adjacency rows can avoid rebuilding edge pairs (R: Graph neighbors/from_edges). | R; BM citation only; O bit-pair reconstruction, S independent matrix predicate, P round trip. X none. | 1–2 + BIND | Free constructor in a new module avoids editing shared Graph; owner approves module export and generator scope. Keep 32, symmetry, no loops. |
| C2 Convenience | `matching_count(g: &Graph, k: usize) -> u128` | Users asking for k disjoint edges should not decode signed powers of a polynomial (R: spec/matching.yaml). | R; BM/G citation only; O vertex recurrence, S edge-subset census, P polynomial identity. X none. | 1 + BIND | Reuse matching polynomial; no tool/dependency; exponential cost remains. Draft fixes out-of-range k as zero. |
| C3 Convenience | `eccentricities(g: &Graph, out: &mut [usize]) -> Result<usize, Error>` | A caller needing every vertex eccentricity can use one checked batch interface (R: spec/metric_more.yaml). | R; BM citation only; O BFS, X S shortest_path, P radius/diameter extrema. | 1–2 + BIND | Caller buffer; bounded BFS; no new tool. Preserve empty/disconnected distance errors; owner approves export. |
| C4 Convenience | `laplacian_spectra<T: Float>(graphs: &[Graph], out: &mut [T]) -> Result<usize, Error>` | Collections of small graphs can share one packed output buffer (R: spec/spectrum.yaml). | R; GV/B citation only; O M eigsy, X N eigvalsh, P per-graph trace. | 1–2 + BIND | Define offsets by prefix orders; keep scalar solver; no speed/SIMD claim. Owner accepts batch partial-write policy. |
| S1 Sibling | `adjacency_eigenpairs<T: Float>(g: &Graph, values: &mut [T], vectors: &mut [T]) -> Result<usize, Error>` | Spectral users need modes as well as eigenvalues (topic: GV/B; R: spectrum spec). | GV/B citation only; O M eigsy, X N eigh, P residual/orthogonality with subspace checks. | 4–6 + BIND | PLAN defers eigenvectors without a further reason; deferral still holds until solver/API authorization and error bounds. Needs numerical research, caller n² buffer; no new dependency. |
| S2 Sibling | `labeled_regular_graph_count(n: usize, degree: usize) -> Result<u128, Error>` | Enumerators need counts conditioned on degree (topic: HP; R: families spec). | HP citation only; O degree-constrained backtracking, S all-edge census, P parity/complement. X none. | 3–5 + BIND | PLAN says regular counts need search; still true. Establish a measured small-order cap and checked intermediates before implementation. No imported census. |
| S3 Sibling | `weighted_laplacian_spectrum<T: Float>(n: usize, edges: &[(usize, usize, T)], out: &mut [T]) -> Result<usize, Error>` | Conductance networks need edge strengths instead of binary adjacency (topic: B/GV; R: spectrum). | B/GV citation only; O M matrix eigsy, X N eigvalsh, P trace/scaling. | 3–5 + BIND | PLAN excludes weighted inputs without a further reason; representation change remains material. Decide finite/nonnegative weights, duplicate/zero policy and new mirror bounds; no existing Graph change assumed. |
| S4 Sibling | `tutte_polynomial_extended(g: &Graph) -> Result<ExtendedTuttePoly, Error>` | Sparse graphs with more than 24 edges exceed the current cutoff (R: spec/tutte.yaml). | Tutte (1954), citation only; O rank-subset sums, S deletion/contraction, P evaluations. X none. | 5–8 + BIND | PLAN requires a faster method; still holds, plus fixed result capacity must grow. Research method/cap first; no increase to existing constant or hidden allocation. New result type requires owner scope approval. |
| A1 Adjacent | `effective_resistance<T: Float>(g: &Graph, u: usize, v: usize) -> Result<T, Error>` | Electrical-distance users need a pair metric beyond shortest paths (topic: B; R: Laplacian/tree APIs). | B citation only; O exact Fraction grounded solve, X Y inverse or S dense solve, P trees equal distances. | 2–3 + BIND | Owner DISC-9, this crate. Needs conditioning/error-bound research and disconnected convention; no other crate. Resistances of unweighted unit edges only. |
| A2 Adjacent | `graph_energy<T: Float>(g: &Graph) -> Result<T, Error>` | Spectral comparisons often need the sum of absolute adjacency eigenvalues (topic: G; R: spectrum). | G/B citation only; O M high-precision sum, X N eigvalsh sum, P disjoint-union additivity. | 1–2 + BIND | Owner DISC-9, this crate. Propagate C8 error through summation in T; no new tool/dependency. No empirical demand claim. |
| A3 Adjacent | `distance_matrix(g: &Graph, out: &mut [u8]) -> Result<usize, Error>` | Custom distance indices need all pairs without rebuilding traversal (R: metric and distance-charpoly specs). | R; BM citation only; O BFS, X S shortest_path, P symmetry/triangle inequality. | 1–2 + BIND | Owner DISC-9, this crate. Decide disconnected sentinel versus error; row-major n² output, checked capacity; no new dependency. |
| A4 Adjacent | `try_from_petgraph<N, E>(g: &UnGraph<N, E>) -> Result<Graph, AdapterError>` | Users holding another graph container need a checked conversion (R: PLAN overlap and adapter exclusion). | PLAN petgraph documentation listing, MIT OR Apache-2.0; version unpinned, docs unread. O independent edge census, P relabeling/round trip; X none. | 2–3 + 0 bindings | Owner separate petgraph adapter crate per PLAN; catalog identifier unavailable in checkout, owner must assign it. Core remains libm-only. Pin/version/license check and decide node remapping, loops, parallel edges; not authorized here. |

Implementation prerequisites common to drafts: owner authorizes future row file
sets, module exports, independent generator changes and generated fixtures.
Current row restrictions do not grant that authority. Keep no_std, fixed stack
storage, checked arithmetic, existing lint gates and the C error-detail contract.
C4 bindings must preserve the C success-only output rule: choose bounded staging
or a preflight/recompute design, rather than exposing Rust partial writes at C.
No new lint checker or dependency is needed for C1–C4. Future tests must run in
under one minute each; use sparse capacity cases, not dense exponential cases.
No task-board read or Petri change is needed by any proposed numerical function.

Validation contracts for drafts are Given/When/Then statements in their validation
entries and name future Rust tests. They are proposals, not tests run in this row.
This document does not amend the frozen SVERIF requirements or implementation plan.

Ranked shortlist (all candidates, best use/size estimate first; draft links are
relative to this document). Each line states the remaining start decision:

1. C2 [matching_count](proposed/matching_count.yaml): approve name/export and generated k-index fixture rows; no mathematical research needed.
2. C1 [from_adjacency_rows](proposed/adjacency_rows.yaml): approve free constructor location, deterministic invalid-row checks and binding input layout.
3. C3 [eccentricities](proposed/eccentricities.yaml): accept buffer-first validation and all-or-nothing writes; authorize BFS row and oracle scope.
4. C4 [laplacian_spectra](proposed/laplacian_spectra.yaml): accept packed layout and partial writes on solver failure; choose binding batch convention.
5. A2 graph_energy: accept propagated scalar bound and name; then write full spec and generated float oracle rows.
6. A3 distance_matrix: choose disconnected convention and byte layout before spec/ABI work.
7. A1 effective_resistance: choose connectivity convention and conditioning bound; commission focused numerical research.
8. A4 try_from_petgraph: assign external catalog crate and pin petgraph documentation/licence; approve conversion policy.
9. S1 adjacency_eigenpairs: authorize solver work and settle repeated-eigenspace validation, memory layout and bounds.
10. S2 labeled_regular_graph_count: approve measured search cap and resource budget; decide degree validation order.
11. S3 weighted_laplacian_spectrum: approve a separate weighted-input API, validation policy and float error model.
12. S4 tutte_polynomial_extended: approve algorithm research and larger result type/cap before any existing limit changes.
