#!/usr/bin/env bash
# Offline Java 22 FFM checks, run from the repository root.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in java javac javadoc jar; do
  command -v "$tool" >/dev/null 2>&1 || { printf 'Java: required tool %s is not installed\n' "$tool" >&2; exit 1; }
done
python3 -I - <<'PYMETA'
from pathlib import Path
import tomllib
import xml.etree.ElementTree as ET
p = ET.parse("java/pom.xml").getroot()
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
def text(path):
    value = p.findtext(path, namespaces=ns)
    assert value and value.strip(), f"Missing Maven metadata: {path}"
    return value
assert text("m:groupId") == "com.ricemath"
assert text("m:artifactId") == "ricemath-graph-invariants"
assert text("m:version") == tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
for field in ("name", "description", "url", "developers/m:developer/m:name",
              "scm/m:connection", "scm/m:developerConnection", "scm/m:url"):
    text("m:" + field)
assert text("m:url") == "https://ricemath.com"
assert {x.text for x in p.findall("m:licenses/m:license/m:name", ns)} == {"MIT", "Apache-2.0"}
assert len(p.findall("m:licenses/m:license/m:url", ns)) == 2
assert not p.findall(".//m:dependencies/m:dependency", ns)
for artifact, goal in (("maven-source-plugin", "jar-no-fork"), ("maven-javadoc-plugin", "jar")):
    plugins = p.findall("m:build/m:plugins/m:plugin", ns)
    assert any(x.findtext("m:artifactId", namespaces=ns) == artifact
               and goal in [g.text for g in x.findall(".//m:goal", ns)] for x in plugins)
print("Java POM: Central metadata, no dependencies, source/javadoc jars and crate version passed")
PYMETA
if [[ "${1:-}" == metadata ]]; then exit 0; fi
mkdir -p target/java/classes target/java/test-classes target/java/javadoc
nice -n 10 javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/graphinvariants/*.java
nice -n 10 javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/test-classes java/src/test/java/com/ricemath/graphinvariants/*.java
nice -n 10 javadoc --release 22 -quiet -Xdoclint:all -Werror -d target/java/javadoc java/src/main/java/com/ricemath/graphinvariants/*.java
case "$(uname -s)" in
  Linux) platform=linux; filename=libricemath_graph_invariants_capi.so; separator=: ;;
  Darwin) platform=macos; filename=libricemath_graph_invariants_capi.dylib; separator=: ;;
  MINGW*|MSYS*) platform=windows; filename=ricemath_graph_invariants_capi.dll; separator=';' ;;
  *) printf 'Unsupported Java gate platform\n' >&2; exit 1 ;;
esac
case "$(uname -m)" in
  x86_64|amd64) arch=x86_64 ;;
  aarch64|arm64) arch=aarch64 ;;
  *) printf 'Unsupported Java gate architecture\n' >&2; exit 1 ;;
esac
mkdir -p "target/java/resources/native/$platform-$arch" target/java/resources/META-INF
cp "target/release/$filename" "target/java/resources/native/$platform-$arch/"
cp LICENSE-MIT LICENSE-APACHE NOTICE target/java/resources/META-INF/
jar --create --file target/java/ricemath-graph-invariants.jar -C target/java/classes . -C target/java/resources .
# A clean child environment proves the bundled jar supplies the C library.
env -u RICEMATH_GRAPH_INVARIANTS_LIB -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
  -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  nice -n 10 java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
  -cp "target/java/test-classes${separator}target/java/ricemath-graph-invariants.jar" com.ricemath.graphinvariants.BindingTest
nice -n 10 java --enable-native-access=ALL-UNNAMED -cp "target/java/test-classes${separator}target/java/classes" com.ricemath.graphinvariants.LoaderTest
nice -n 10 java --enable-native-access=ALL-UNNAMED -cp "target/java/test-classes${separator}target/java/classes" com.ricemath.graphinvariants.PageTest
