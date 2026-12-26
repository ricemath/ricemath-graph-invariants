//! Every package file that has a version says the same version.
#![allow(clippy::unwrap_used)]

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// Value after `key` on the first line that starts with `key`, quotes removed.
fn line_value(path: &str, key: &str) -> String {
    let text = read(path);
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with(key))
        .unwrap();
    line.trim_start()[key.len()..]
        .trim()
        .trim_matches(|c| c == '"' || c == ',' || c == '\'' || c == ';')
        .trim_start_matches(|c| c == '=' || c == ':' || c == ' ')
        .trim_matches(|c| c == '"' || c == ',' || c == '\'' || c == ';')
        .trim_start_matches('v')
        .to_string()
}

#[test]
fn given_package_files_when_versions_are_read_then_all_are_equal() {
    let want = env!("CARGO_PKG_VERSION");
    let got = [
        ("Cargo.toml", line_value("Cargo.toml", "version")),
        ("capi/Cargo.toml", line_value("capi/Cargo.toml", "version")),
        ("wasm/Cargo.toml", line_value("wasm/Cargo.toml", "version")),
        (
            "python/pyo3/Cargo.toml",
            line_value("python/pyo3/Cargo.toml", "version"),
        ),
        (
            "python/pyproject.toml",
            line_value("python/pyproject.toml", "version"),
        ),
        (
            "excel/package.json",
            line_value("excel/package.json", "\"version\""),
        ),
        (
            "wasm/js/package.json",
            line_value("wasm/js/package.json", "\"version\""),
        ),
        (
            "go/graphinvariants.go",
            line_value("go/graphinvariants.go", "const Version"),
        ),
        ("ada/alire.toml", line_value("ada/alire.toml", "version")),
        (
            "ada/src/ricemath_graph_invariants.ads",
            line_value(
                "ada/src/ricemath_graph_invariants.ads",
                "Version : constant String",
            ),
        ),
        (
            "java/pom.xml",
            line_value("java/pom.xml", "<version>").replace("</version>", ""),
        ),
        (
            "matlab/pkg/DESCRIPTION",
            line_value("matlab/pkg/DESCRIPTION", "Version"),
        ),
        ("r/DESCRIPTION", line_value("r/DESCRIPTION", "Version")),
        (
            "fortran/fpm.toml",
            line_value("fortran/fpm.toml", "version"),
        ),
        ("CITATION.cff", line_value("CITATION.cff", "version")),
        (
            "perl",
            line_value("perl/lib/Math/RiceMath/GraphInvariants.pm", "our $VERSION"),
        ),
        (
            "excel/manifest.xml",
            line_value("excel/manifest.xml", "<Version>")
                .replace("</Version>", "")
                .strip_suffix(".0")
                .unwrap()
                .to_string(),
        ),
    ];
    for (file, v) in &got {
        assert_eq!(v, want, "{file} has version {v}, expected {want}");
    }
}

#[test]
fn given_cargo_lock_when_read_then_workspace_packages_have_the_version() {
    let want = env!("CARGO_PKG_VERSION");
    let lock = read("Cargo.lock");
    let mut name = String::new();
    let mut seen = 0;
    for l in lock.lines() {
        if let Some(n) = l.strip_prefix("name = \"") {
            name = n.trim_end_matches('"').to_string();
        } else if let Some(v) = l.strip_prefix("version = \"") {
            if name.starts_with("ricemath-graph-invariants") {
                assert_eq!(v.trim_end_matches('"'), want, "{name} in Cargo.lock");
                seen += 1;
            }
        }
    }
    assert!(seen >= 3);
}
