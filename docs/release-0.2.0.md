# Release 0.2.0

All package files say 0.2.0. The test `tests/release_versions.rs` fails when two differ.
Nothing is published by this page's preparation. The owner runs the steps below.

## Order

Run `tools/gate.sh` first. Its last line must be `GATE GREEN`. Then, in this order:

1. crates.io: tag `v0.2.0`; run `cargo publish -p ricemath-graph-invariants`.
2. PyPI: tag `py-v0.2.0`; the workflow `wheels.yml` builds the wheels and publishes them.
3. npm (WebAssembly package in `wasm/js`): `npm publish` in `wasm/js`.
4. Go: tag `go/v0.2.0`.
5. C archives: tag `c-v0.2.0`.
6. NuGet (C#): the workflow `nuget.yml`.
7. Perl (CPAN), Java (Maven), R, MATLAB, Excel, Ada (Alire), Fortran (fpm): upload each package as its page describes.

## Check after the release

- Rust: `cargo add ricemath-graph-invariants@0.2.0` in a new project, then `cargo build`.
- Python: `pip install pyrmathgraphinvariants==0.2.0` in a new virtual environment, then import it.
- npm: `npm view <package> version` prints `0.2.0`.
- Go: `go get ricemath.com/graph-invariants@v0.2.0`; `Version` is `0.2.0`.
- Other packages: install the new version and print its version string.

## When one registry fails after another has the version

Never reuse or move a published version. crates.io, PyPI and npm do not allow it.

1. Do not delete the tag of a registry that succeeded. Yank the version only if it is wrong (`cargo yank --version 0.2.0`).
2. Fix the cause of the failure in the failed registry (credentials, metadata, build).
3. Retry the failed registry with the same version when nothing was uploaded there.
4. If the code must change, make version 0.2.1 in every package file and publish all registries again in the order above.
5. Write the result in `CHANGELOG.md`.
