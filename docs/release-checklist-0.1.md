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
- Final focused test, package review and gate results are recorded below after execution.
