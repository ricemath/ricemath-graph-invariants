# Release notes

## Unreleased

<!-- parts -->

## [0.2.0]

No package registry has this version yet. Go tag: `go/v0.2.0`.

### Breaking changes

None. The tag `v0.1.2` is not in this clone, so the public items of `src/` were compared with the tag `py-v0.1.2`, which has the same Rust source release. No public name or call was removed or changed; the new items are additions.

### Changes

- CPAN workflow: each job that calls `cpanm` writes `PERL5LIB` to `GITHUB_ENV` and adds `~/perl5/bin` to the path, so the Perl modules are found when cpanm is not root; `tests/cpan_workflow_perl5lib.rs` checks it.
- Python tests: the thread test catches the errors of both layers (compiled and ctypes) and compares their names, codes and fields, so it passes with the wheel for free-threaded Python.
- Sources and methods (part 1 of 2): a register of works and functions in `docs/bibliography/`, a method section for each function of `charpoly`, `chromatic`, `families`, `graph` and `independence` in `docs/methods/`, and `tools/bibliography.py --check` in the gate. The other functions are in the gap list. No result changes.
- Tests: `cargo test` passes with only Rust installed; a test whose program (`python3`, `cc`) is missing prints SKIP, and the gate (`RICEMATH_REPO_TESTS=1`) fails instead.
- Ada: `Flow_Polynomial` in `Tutte`, and a test that the Ada folder has every C function of the header, or names the reason it has no function by name.
- Python: `wheels.yml` builds a source package (no built C library inside) and wheels for free-threaded Python 3.14t; the artifacts are named `extra-...` and are not published.
- C archives: new archive for Windows on ARM64, and archives for `x86-64-v3` and `x86-64-v4` on Linux and Windows x86-64; the normal archives stay the baseline and are recommended. The C archive workflow installs Python for its replay step and checks every `$LIB_` name it uses.
- Spanning tree counts and modular powers with an odd modulus are about 7 times faster. The results are the same.
- C library in `capi/`: static and shared library, a header file, every function, and spectra in `f64` and `f32`. Build it from a checkout.
- C# and .NET: the NuGet package `RiceMath.GraphInvariants` has the C library for each platform. The workflow `nuget.yml` builds it; no package is published yet.
- COBOL: a user page, copybooks (the line that was too long is fixed), an example, and tests of all functions of the C library against the reference data. The gate builds and runs them with `cobc`.
- Excel XLL: 29 more functions (chromatic index, domination, matching, cover, Hosoya, metric indices, polynomials, family counts, centre, periphery, line graph and others), tested against the C library and the reference results.
- Python: 34 more functions from the C library, among them `center`, `periphery`, `eccentricity`, `line_graph`, `is_bipartite`, `maximum_matching`, `walk_count` and the Seidel and signless Laplacian characteristic polynomials. They are checked against the reference data. See `python/README.md`.
- Ada: 10 more functions from the C library (four spectra, reliability polynomial, chromatic index, acyclic orientation and proper colouring counts, and four family counts), tested against the reference data. `flow_polynomial` is in Ada too (`Flow_Polynomial`, tested against the reference data). See `docs/ada.md`.
- Go, Perl, MATLAB and Octave, and Excel: build each one from a checkout. See the page of each language.
- Docs: new pages for Kotlin, PHP, Swift and Visual Basic (package in preparation); the Languages line links to them.
- C library: the shared library finds itself in the folder where it is installed; a program linked to it no longer looks for the build folder of the build machine (macOS and Linux archives).
- CI: the GitHub gate runs for pushes to `main`, `dev-*` and `release/**`, for tags and for pull requests, not for each `task/...` branch push; a newer run on the same branch cancels the older one.
- C archives: `c-release.yml` makes the `target` folder before the processor level check, and a test checks that every `LIB_` name it uses is set in its `env:` block.
- CI: the gate and the platform run test the unpacked crate package (`cargo package`, then `cargo test` in the unpacked folder); tests of the repository itself are left out of the package.
- Docs: the speed page `docs/benchmarks.md` gives the processor family, rustc, date and command beside each table, and says that the Montgomery ratio depends on the processor (1.4 to 8.3 times faster in the measured runs); the Rust 0.1.0 note says the power is about 1.7 times faster in its benchmark of docs/benchmarks.md.

## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Python 0.1.1 (2026-12-11)

Package `pyrmathgraphinvariants` on PyPI.

- All the invariant functions of the Rust crate, called from Python.
- Exact results are Python integers. Spectra are Python floats.
- It uses the standard library only.

## JavaScript 0.1.1 (2026-12-11)

Package `@ricemath/graph-invariants` on npm.

- All the invariant functions of the Rust crate, for Node and for the browser (WebAssembly).
- Exact results are `BigInt` values.

## Rust 0.1.1 (2026-12-08)

Crate `ricemath-graph-invariants` on crates.io.

- Package update. The functions are the same as in 0.1.0.

## Rust 0.1.0 (2026-12-08)

First release of the crate `ricemath-graph-invariants` on crates.io.

- Graphs: `Graph` (at most 32 vertices), builders and edits, `IntPoly`, `TuttePoly`, `Error`, the `Float` type for `f32` and `f64`, and `VERSION`.
- Spectra: `adjacency_spectrum`, `laplacian_spectrum`, `signless_laplacian_spectrum`, `normalized_laplacian_spectrum`.
- Trees: `spanning_tree_count`, exact.
- Polynomials: `characteristic_polynomial`, `laplacian_characteristic_polynomial`, `chromatic_polynomial`, `tutte_polynomial` (at most 24 edges), `matching_polynomial`, `independence_polynomial`, `clique_polynomial`.
- Numbers: `chromatic_number`, `perfect_matching_count`, `independence_number`, `clique_number`.
- Counts of graph families: `labeled_graph_count`, `connected_labeled_graph_count`, `labeled_tree_count`, `unlabeled_graph_count`, `unlabeled_tree_count`.
- Distances and cycles: `component_count`, `diameter`, `radius`, `wiener_index`, `girth`, `triangle_count`.
- All 27 functions are at the crate root. The crate does not allocate memory, has no unsafe code, works with `no_std`, and checks integer arithmetic.
- Dual licence: MIT or Apache-2.0.
