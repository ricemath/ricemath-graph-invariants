#!/usr/bin/env bash
# Offline Java 22 FFM checks, run from the repository root.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in java javac javadoc jar; do
  command -v "$tool" >/dev/null 2>&1 || { printf 'Java: required tool %s is not installed\n' "$tool" >&2; exit 1; }
done
mkdir -p target/java/classes target/java/test-classes target/java/javadoc
nice -n 10 javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/graphinvariants/*.java
nice -n 10 javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/test-classes java/src/test/java/com/ricemath/graphinvariants/*.java
nice -n 10 javadoc --release 22 -quiet -Xdoclint:all -Werror -d target/java/javadoc java/src/main/java/com/ricemath/graphinvariants/*.java
nice -n 10 java --enable-native-access=ALL-UNNAMED -Dricemath.graph-invariants.lib="$PWD/target/release/libricemath_graph_invariants_capi.so" -cp target/java/test-classes:target/java/classes com.ricemath.graphinvariants.BindingTest
nice -n 10 java --enable-native-access=ALL-UNNAMED -cp target/java/test-classes:target/java/classes com.ricemath.graphinvariants.LoaderTest
nice -n 10 java --enable-native-access=ALL-UNNAMED -cp target/java/test-classes:target/java/classes com.ricemath.graphinvariants.PageTest
