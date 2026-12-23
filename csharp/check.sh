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
