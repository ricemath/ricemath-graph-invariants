#!/usr/bin/env bash
# Offline C# checks, run from the repository root. Build output goes under target/csharp.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { printf 'C#: required tool dotnet is not installed\n' >&2; exit 1; }
lib=target/release/libricemath_graph_invariants_capi
case "$(uname -s)" in
  Darwin) lib=$lib.dylib ;;
  MINGW* | MSYS* | CYGWIN*) lib=target/release/ricemath_graph_invariants_capi.dll ;;
  *) lib=$lib.so ;;
esac
[ -f "$lib" ] || { printf 'C#: the C library %s is not built\n' "$lib" >&2; exit 1; }
# No package source: the projects use only the SDK, so the restore needs no download.
dotnet restore csharp/tests/RiceMath.GraphInvariants.Tests.csproj --source "$PWD/target/csharp/empty-source" >/dev/null 2>&1 || {
  mkdir -p target/csharp/empty-source
  dotnet restore csharp/tests/RiceMath.GraphInvariants.Tests.csproj --source "$PWD/target/csharp/empty-source"
}
dotnet build csharp/tests/RiceMath.GraphInvariants.Tests.csproj --no-restore -warnaserror
dotnet format csharp/tests/RiceMath.GraphInvariants.Tests.csproj --verify-no-changes --no-restore
dotnet format csharp/src/RiceMath.GraphInvariants.csproj --verify-no-changes --no-restore
RICEMATH_GRAPH_INVARIANTS_LIB="$PWD/$lib" dotnet target/csharp/RiceMath.GraphInvariants.Tests/bin/Debug/net10.0/RiceMath.GraphInvariants.Tests.dll

# Package: pack the C library of this platform, then replay against the package from a local folder only.
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) rid=linux-x64 ;;
  Linux-aarch64 | Linux-arm64) rid=linux-arm64 ;;
  Darwin-x86_64) rid=osx-x64 ;;
  Darwin-arm64) rid=osx-arm64 ;;
  *) rid=win-x64 ;;
esac
stage=target/csharp/staging
rm -rf "$stage" target/csharp/nupkg target/csharp/packages
mkdir -p "$stage/runtimes/$rid/native" target/csharp/nupkg
cp "$lib" "$stage/runtimes/$rid/native/"
dotnet pack csharp/src/RiceMath.GraphInvariants.csproj --no-restore -c Release -p:NativeStaging="$PWD/$stage" -o target/csharp/nupkg >/dev/null 2>&1 || {
  dotnet restore csharp/src/RiceMath.GraphInvariants.csproj --source "$PWD/target/csharp/empty-source" >/dev/null
  dotnet pack csharp/src/RiceMath.GraphInvariants.csproj --no-restore -c Release -p:NativeStaging="$PWD/$stage" -o target/csharp/nupkg
}
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
pkg="target/csharp/nupkg/RiceMath.GraphInvariants.$version.nupkg"
[ -f "$pkg" ] || { printf 'C#: package %s was not made (version differs from Cargo.toml?)\n' "$pkg" >&2; exit 1; }
python3 -I csharp/tools/check_package.py "$pkg" "$version" "$rid"
dotnet restore csharp/package-test/RiceMath.GraphInvariants.PackageTest.csproj --source "$PWD/target/csharp/nupkg" -p:PackageVersion="$version" --packages "$PWD/target/csharp/packages"
dotnet build csharp/package-test/RiceMath.GraphInvariants.PackageTest.csproj --no-restore -warnaserror -p:PackageVersion="$version"
env -u RICEMATH_GRAPH_INVARIANTS_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH dotnet target/csharp/RiceMath.GraphInvariants.PackageTest/bin/Debug/net10.0/RiceMath.GraphInvariants.PackageTest.dll
