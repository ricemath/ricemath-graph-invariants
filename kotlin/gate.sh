#!/usr/bin/env bash
# Kotlin package gate: generator check, build over the Java classes, tests, page example.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in java javac; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Kotlin: required tool $tool is not installed" >&2; exit 1; }
done
kotlinc_real="$(readlink -f "$(command -v kotlinc)")"
stdlib="$(dirname "$kotlinc_real")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "Kotlin: kotlin-stdlib.jar is not in ../lib beside $kotlinc_real" >&2; exit 1; }
stdlib="$(readlink -f "$stdlib")"
python3 -I tools/gen_kotlin.py --check
cargo build --release --offline --locked -p ricemath-graph-invariants-capi
lib="$PWD/target/release/libricemath_graph_invariants_capi.so"
[ -f "$lib" ] || { echo "Kotlin: $lib was not built" >&2; exit 1; }
rm -rf target/kotlin
mkdir -p target/kotlin/java target/kotlin/main target/kotlin/test
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/graphinvariants/*.java
kotlinc -Werror -jvm-target 22 -cp target/kotlin/java -d target/kotlin/main \
  kotlin/src/main/kotlin/com/ricemath/graphinvariants/kotlin/*.kt
main_cp="target/kotlin/java:target/kotlin/main:$stdlib"
kotlinc -Werror -jvm-target 22 -cp "$main_cp" -d target/kotlin/test kotlin/src/test/kotlin/TestMain.kt
for name in coverage errors replay page; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.graph-invariants.lib="$lib" \
    -Dkotlin.gate.kotlinc="$kotlinc_real" -Dkotlin.gate.classpath="$PWD/target/kotlin/java:$PWD/target/kotlin/main:$stdlib" \
    -cp "$main_cp:target/kotlin/test" TestMainKt "$name"
done
echo "Kotlin: generator check, coverage, errors, replay and page example passed"
