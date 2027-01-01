//! The names of the plain public functions: each one is in the pins, in the edge test and in the validation report.
//! A name that is not there needs a line `// not here: NAME: REASON` in the test, or a row in `docs/validation-gaps.tsv`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

#[cfg(test)]
mod common;

/// The start of each function name of the C header.
const PREFIX: &str = "rm_graphinv_";
/// Endings of a second form of a function. The plain function has the test.
const FORMS: [&str; 7] = [
    "_u",
    "_propagate",
    "_f32",
    "_batch",
    "_exact",
    "_ratio",
    "_i64",
];

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(path).unwrap_or_default()
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
}

/// Read the joined register through the parts tool and include every source part in a clean tree.
fn register(root: &Path) -> String {
    let mut text = String::new();
    if root.join("tools/parts.py").is_file() {
        let output = Command::new("python3")
            .args([
                "-I",
                "tools/parts.py",
                "--show",
                "docs/bibliography/functions.toml",
            ])
            .current_dir(root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "could not read the function register"
        );
        text = String::from_utf8(output.stdout).unwrap();
    }
    for entry in fs::read_dir(root.join("docs/bibliography/functions.d"))
        .into_iter()
        .flatten()
    {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "toml") {
            text.push('\n');
            text.push_str(&fs::read_to_string(path).unwrap());
        }
    }
    text
}

/// The plain functions of the C header and of the register of the sources; empty in the crate package.
fn plain_functions() -> BTreeSet<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/include");
    let header: String = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|file| fs::read_to_string(file.ok()?.path()).ok())
        .collect();
    let register = register(Path::new(env!("CARGO_MANIFEST_DIR")));
    let exports = header
        .split(PREFIX)
        .skip(1)
        .filter_map(|rest| rest.split_once('(').map(|(name, _)| name));
    let entries = register
        .lines()
        .filter_map(|line| line.strip_prefix("[\"")?.strip_suffix("\"]"));
    let all: BTreeSet<&str> = exports
        .chain(entries)
        .map(|name| name.rsplit("::").next().unwrap_or(name))
        .filter(|name| words(name).count() == 1)
        .collect();
    let second = |name: &str| {
        FORMS.iter().any(|form| {
            name.strip_suffix(form)
                .is_some_and(|base| all.contains(base))
        })
    };
    all.iter()
        .filter(|name| !second(name))
        .map(ToString::to_string)
        .collect()
}

fn missing(text: &str) -> Vec<String> {
    let there: BTreeSet<&str> = words(text).collect();
    plain_functions()
        .into_iter()
        .filter(|name| !there.contains(name.as_str()))
        .collect()
}

#[test]
fn each_function_has_a_pin_an_edge_test_and_a_place_in_the_report() {
    let report = read("docs/validation-report.json") + &read("docs/validation-gaps.tsv");
    for (what, text) in [
        ("tests/plain_api.rs", read("tests/plain_api.rs")),
        ("tests/edge_inputs.rs", read("tests/edge_inputs.rs")),
        ("the validation report", report),
    ] {
        let lost = missing(&text);
        assert!(lost.is_empty(), "{what} lacks {lost:?}");
    }
}

#[test]
fn a_function_that_is_absent_is_named() {
    let all = plain_functions();
    let Some(first) = all.first() else {
        return;
    };
    let rest: Vec<String> = all.iter().skip(1).cloned().collect();
    assert_eq!(missing(&rest.join(" ")), core::slice::from_ref(first));
}

#[test]
fn register_names_are_visible_without_a_joined_file() {
    let root = std::env::temp_dir().join(format!("graphinv-api-names-{}", std::process::id()));
    let parts = root.join("docs/bibliography/functions.d");
    fs::create_dir_all(&parts).unwrap();
    fs::write(parts.join("writer.toml"), "[\"new_plain_function\"]\n").unwrap();
    let text = register(&root);
    assert!(text.contains("[\"new_plain_function\"]"));
    fs::remove_dir_all(root).unwrap();
}
