# Contribute to graphinvariants

The Go code is a port of the Rust crate in this repository.
Behaviour comes from that crate and its `spec/` files.
Start a behaviour change there. Then update the Go port.
Read the repository [rules](https://github.com/ricemath/ricemath-graph-invariants/blob/HEAD/AGENTS.md)
and [plan](https://github.com/ricemath/ricemath-graph-invariants/blob/HEAD/PLAN.md) first.

## Tests

Run `go test ./...` in `go/`.
Run `nice -n 10 tools/gate.sh` from the repository root for all checks.
The last line must be `GATE GREEN`.
See [INSTALL.md](INSTALL.md) for the optional cgo tests and their build tag.

The files in `go/testdata/fixtures/` are copies of `tests/fixtures/`.
The gate checks that each copy is equal to its source.
Do not edit a fixture by hand. The generators are in `tools/oracle/`.
Add edge cases and keep new tests under one minute.

## Format and lint

Use `gofumpt` and `goimports` to format Go files.
From the repository root, `gofumpt -l go` and `goimports -l go` must print nothing.
The gate runs `go vet`, `staticcheck` and `golangci-lint`.
The lint settings are in [.golangci.yml](.golangci.yml).
It also runs tests with the race detector, benchmarks once, and cross builds.

Keep the pure Go module on the standard library only.
Do not add a module dependency or a `go.sum` file.
Keep the checked integer limits and error behaviour of the Rust crate.
Write `T(x*y) + z` when a product feeds a sum.

## Report a problem

Use the [issue tracker](https://github.com/ricemath/ricemath-graph-invariants/issues).
Include the Go version, input graph, expected result and actual result.
See [README.md](README.md) for the API and error examples.
