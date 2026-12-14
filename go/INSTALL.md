# Install graphinvariants

## Requirements

Use Go 1.24 or later. The pure Go package uses the standard library only.
It needs no C compiler and no cgo.

## Install a release

In your Go module, run:

```sh
go get ricemath.com/graph-invariants@latest
```

For version 0.1.1, run:

```sh
go get ricemath.com/graph-invariants@v0.1.1
```

Add this import to your code:

```go
import "ricemath.com/graph-invariants"
```

The package name is `graphinvariants`. Save this check as `main.go`:

```go
package main

import (
	"fmt"
	"ricemath.com/graph-invariants"
)

func main() {
	fmt.Println(graphinvariants.Version)
}
```

Run `go run .`. It prints `0.1.1` for version 0.1.1.
See the [README](README.md) for graph examples.

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import
page names the `go/` folder of the repository. Go reads that folder field
from version 1.25.

## Offline builds

On a connected machine, add the module to your application first.
Then run `go mod vendor` in your application.
Copy the application and its `vendor/` folder to the offline machine.
Run `go build -mod=vendor ./...` there.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-graph-invariants
cd ricemath-graph-invariants/go
go test ./...
```

The repository-only tests run in this clone. They skip when their source
files are absent from an installed module.

## Maintainers: cgo

The optional `cgo/` package calls the Rust C library.
It needs a C compiler and the `ricemath_capi` build tag.
From the repository root, build the library:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-graph-invariants-capi
```

Then run this command in `go/`:

```sh
CGO_ENABLED=1 go test -tags ricemath_capi ./cgo/...
```

This package needs the clone's `target/release/` library.
It does not work from the module cache.
