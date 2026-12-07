# Release 0.1.0 checklist

Release preparation only. The owner publishes. `publish = false` stays set in this checkout.
The version is 0.1.0 in Cargo.toml, this crate's Cargo.lock entry, CITATION.cff and the VERSION test.

## Owner commands and expected results

Run from the repository root. Review each result before proceeding to the next step.
The publication, tag and push commands below are instructions for the owner; this row did not run them.

1. Licence and provenance check: `cat LICENSE-MIT LICENSE-APACHE NOTICE PROVENANCE.md` and
   `cargo tree --offline --locked`. Expect the MIT and Apache-2.0 texts, the copyright holder
   Kevin J. Rice, the stated source permissions and only libm as a library dependency.
   Review citations marked `read: none` without treating them as sources that were read.
2. Package review: `cargo package --list --allow-dirty --offline`. Expect an exit status of 0
   and a list containing the library, tests and their fixtures, the validation example and report,
   licences and release documentation. Confirm no required file is absent and no unintended file
   is included. Repeat `cargo package --list --offline` from the clean final release checkout.
3. After approving the contents, remove the guard with `sed -i '/^publish = false$/d' Cargo.toml`.
   Expect exit status 0 and no output; `git diff -- Cargo.toml` must show the single guard removal.
   Record this owner change in the release commit and use a clean checkout for the next step.
4. `cargo publish --dry-run`. Expect exit status 0, successful packaging and verification,
   and Cargo's indication that the upload was aborted due to the dry run. This may need network
   access and registry credentials. Review the result before the owner separately authorizes
   the real upload. No publish command, including a dry run, was executed by this row.
5. After the owner approves the release commit, `git tag -a v0.1.0 -m 'Release 0.1.0'`.
   Expect exit status 0 and no output; `git show --no-patch v0.1.0` must identify the approved commit.
6. `git push origin HEAD` followed by `git push origin v0.1.0`.
   Expect a successful branch update (or an up-to-date result) and a new `v0.1.0` tag on origin.
   Only the owner performs these remote operations.

## Owner decisions from PLAN.md

Confirm the five scope adjustments before publication:

1. Small graphs mean at most 32 vertices, and Tutte inputs at most 24 edges. Exponential functions
   are intended for small inputs; fixture sizes are smaller than the type's maximum.
2. NetworkX was named as the oracle but was not installed, called or read. Validation instead uses
   exact Python integers and fractions, brute force, sympy, numpy, scipy and mpmath.
3. Enumeration covers five counts with formulas or recurrences: labeled graphs, connected labeled
   graphs, labeled trees, unlabeled graphs and unlabeled trees. Search-based counts are deferred.
4. Laplacian spectra were implemented with the seed matrix builders rather than a separate row.
5. Exact results and intermediates use checked u128/i128 arithmetic; overflow gives Error::NoValue.

The later list remains outside 0.1: graphs above 32 vertices, multigraph and directed inputs,
weighted graphs, isomorphism and canonical forms, faster Tutte above 24 edges, flow and reliability
polynomials, more enumerations, eigenvectors, a separate petgraph adapter, the separate Python
package, calculator pages, C ABI and other languages, and the owner's platform matrix.

The petgraph overlap note positions this crate around exact polynomials, spectra and enumeration,
with no_std and no allocation. Storage, traversal and general graph algorithms remain petgraph's
role; `Graph::from_edges` is an input bridge. No petgraph dependency is introduced. The owner should
review that positioning and any future adapter as a separate crate.

Remaining validation limits in PLAN.md: no NetworkX comparison, no direct Rust 1.85 toolchain run
(the MSRV is lint-checked), no speed measurements and no CI workflow. The microcontroller build
runs only if its Rust target is installed. Spectra are measured against the recorded fixture bounds;
these results do not claim a universal error bound for every possible graph.

## Commands run for this row

- `nice -n 10 cargo test --offline --locked -j 2 --lib tests::version_is_set`:
  before metadata changes, the strengthened test failed with 0.0.0 versus 0.1.0 as intended.
- Repeated `nice -n 10 cargo test --offline --locked -j 2 --lib tests::version_is_set`:
  exit 0; last nonempty line:
  `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 17 filtered out; finished in 0.00s`.
- `nice -n 10 cargo package --list --allow-dirty --offline` (the requested
  `cargo package --list --allow-dirty --offline` with reduced scheduling priority): exit 0;
  last line: `tools/oracle/mirror.py`.
  All files under `tests/fixtures/` and `docs/` were present, including exact.tsv, values.tsv,
  values_f32.tsv, MANIFEST and docs/validation-report.json. tests/common/mod.rs and
  examples/validation_report.rs were also present. No required fixture or document was missing.
  The package also includes this release checklist and the required worker notes; the owner should
  review those notes as part of the package-content review.
- README verification: exactly 27 distinct function rows; all exact equality counts and both
  precision measurements and maximum bounds match docs/validation-report.json.
- `nice -n 10 tools/gate.sh` (the declared `tools/gate.sh` with reduced scheduling priority):
  exit 0; last line: `GATE GREEN`. Formatting, clippy, lint checks, fixture and spec checks,
  default-feature and no_std host tests, all doctests, validation-report reproduction,
  documentation with warnings denied, and the thumbv7em-none-eabihf build passed.
  C lint reported `SKIPPED: no C files`; there are no JavaScript files to lint.

No publish, tag or push command was run. `publish = false` remains set.

## crates.io package

Gate step `crates.io package: file list and size` output on this tree:

    crates.io package: 99 files, archive 232968 bytes

Extra paths of the `include` list (tuple `EXTRA` in `tools/gate.sh`), each read at build time by
`include_str!`:

- `spec/*.yaml`: `tests/sverif.rs` and `tests/doc_examples.rs`.
- `docs/guide/*.md`: `tests/doc_examples.rs`.
- `docs/sverif/report.md`: `tests/sverif.rs` (`binding_inventory_evidence`).

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-graph-invariants`, Settings, Trusted Publishing: add repository
   `ricemath/ricemath-graph-invariants-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository Settings, Environments: create `crates-io` with required reviewers.
3. Later versions: set the version in `Cargo.toml` and `CHANGELOG.md`, then push the tag `v<version>`.

Proof run (not a gate step), last line of each command:

- `cargo package --allow-dirty --offline`:
  `Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.43s`
- `cargo test --offline` in a copy of `target/package/ricemath-graph-invariants-0.1.0/` outside the
  repository: `error: 4 targets failed:` (28 of 32 test targets pass). The four targets check the
  repository, not the crate: `doc_examples` (`guide_and_readme_links_resolve`: README links to
  `docs/release-checklist-0.1.md`), `fn_docs` and `lint_standard` (they run `tools/lint/*.py`),
  `sverif` (`binding_constants_agree`, `binding_inventory_evidence`, `example_census`: they read
  `capi/`, `wasm/`, `go/`, `python/` and `tools/gate.sh`). This is open for the owner in
  `NEEDS_OWNER.json`. The temporary folder was not removed: the run rules of this row forbid `rm`.
