#!/usr/bin/env bash
# Install CI prerequisites before the offline gate runs.
set -euo pipefail
cd "$(dirname "$0")/../.."
export CARGO_BUILD_JOBS=2
export GOFLAGS=-p=2
export GOMAXPROCS=2
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"

sudo apt-get update
sudo apt-get install -y --no-install-recommends build-essential clang-tidy cppcheck gnucobol gcc-mingw-w64-x86-64 gfortran octave-dev libperl-critic-perl libtest2-suite-perl octave r-base r-cran-testthat perltidy python3-pip python3-venv wine wine64
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
npm install --prefix "$JS_TOOLS" typescript@5.9.3 eslint@9.39.5 typescript-eslint@8.74.0 prettier@3.10.1 @types/node@22.20.7
python3 -m pip install --user --break-system-packages ruff==0.17.6 pyright==1.1.414 pytest==9.2.0 miss_hit==0.9.44 maturin==1.16.0 fpm==0.12.0 setuptools==78.1.1 wheel==0.46.3
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# Fetch each independent package before the gate disables the network.
while IFS= read -r -d '' lockfile; do
  cargo fetch --locked --manifest-path "${lockfile%Cargo.lock}Cargo.toml"
done < <(git ls-files -z -- '*Cargo.lock')
