"""Checks a .nupkg: metadata fields, version and the C library of one platform.

Usage: python3 -I csharp/tools/check_package.py <package> <version> <rid>
"""
import re
import sys
import zipfile

pkg, version, rid = sys.argv[1:4]
z = zipfile.ZipFile(pkg)
names = z.namelist()
nuspec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()


def field(tag: str) -> str:
    """Return the text of one nuspec element."""
    m = re.search(rf"<{tag}[^>]*>([^<]*)</{tag}>", nuspec)
    assert m, f"missing {tag}"
    return m.group(1)


assert field("id") == "RiceMath.GraphInvariants"
assert field("version") == version, "package version differs from Cargo.toml"
assert field("license") == "MIT OR Apache-2.0"
assert field("readme") == "README.md"
assert "README.md" in names
assert 'url="https://github.com/ricemath/ricemath-graph-invariants"' in nuspec
assert field("projectUrl").rstrip("/") == "https://ricemath.com"
assert "<dependency " not in nuspec, "the package has a dependency"
NATIVE = rf"runtimes/{rid}/native/[^/]*ricemath_graph_invariants_capi\.(so|dylib|dll)"
assert any(re.fullmatch(NATIVE, n) for n in names)
assert any(n.endswith("RiceMath.GraphInvariants.xml") for n in names), "no XML documentation"
print("package ok:", pkg)
