//! Regression checks for required public-function rustdoc sections.

#[cfg(test)]
mod common;

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn check(source: Option<&str>) -> Output {
    let mut command = Command::new("python3");
    command
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if source.is_some() {
        command.arg("--stdin").stdin(Stdio::piped());
    }
    let mut child = command.spawn().unwrap();
    if let Some(text) = source {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
    child.wait_with_output().unwrap()
}

const DOCS: &str = "/// # Usage\n/// Call this function.\n/// # Examples\n/// An example.\n/// # See also\n/// Related items.\n";

#[test]
fn missing_sections_report_function_and_line() {
    // Given an undocumented public function, when checked, then all missing sections are named.
    let output = check(Some("\npub fn absent() -> Result<(), Error> { Ok(()) }"));
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stdout).unwrap();
    for expected in [
        "<stdin>:2",
        "absent",
        "# Usage",
        "# Examples",
        "# See also",
        "# Errors",
    ] {
        assert!(text.contains(expected), "{text}");
    }
}

#[test]
fn each_required_section_is_enforced() {
    for heading in ["Usage", "Examples", "See also"] {
        let source = format!(
            "{}pub fn item() {{}}",
            DOCS.replace(&format!("/// # {heading}\n"), "")
        );
        let output = check(Some(&source));
        assert_eq!(output.status.code(), Some(1));
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .contains(&format!("# {heading}"))
        );
    }
}

#[test]
fn result_requires_errors_even_with_multiline_signature_and_attribute() {
    let source = format!(
        "{DOCS}#[must_use]\npub\n fn checked<T>(\n value: T,\n)\n -> core::result::Result<T, Error> {{ Ok(value) }}"
    );
    let output = check(Some(&source));
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("# Errors")
    );
    assert!(
        check(Some(&format!("/// # Errors\n/// On failure.\n{source}")))
            .status
            .success()
    );
}

#[test]
fn ignores_nonpublic_functions_comments_and_strings() {
    let source = format!(
        r##"{DOCS}#[must_use]
pub const fn item() -> usize {{ 1 }}
fn private() {{}}
pub(crate) fn internal() {{}}
// pub fn commented() {{}}
/* outer /* nested */ pub fn hidden() {{}} */
const TEXT: &str = r#"pub fn quoted() {{}}"#;
const OTHER: &str = "pub fn string() {{}}";
"##
    );
    assert!(check(Some(&source)).status.success());
}

#[test]
fn docs_cannot_leak_from_previous_item_or_code_fence() {
    let source = format!("{DOCS}pub fn first() {{}}\npub fn second() {{}}");
    assert_eq!(check(Some(&source)).status.code(), Some(1));
    let source =
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn fenced() {}";
    assert_eq!(check(Some(source)).status.code(), Some(1));
}

#[test]
fn crate_public_functions_have_required_docs() {
    // Given the crate sources, when checked, then every public function passes.
    let output = check(None);
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn read_text(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn spec_files() -> Vec<(String, String)> {
    let dir = format!("{}/spec", env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yaml"))
        .map(|path| {
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                std::fs::read_to_string(&path).unwrap(),
            )
        })
        .collect();
    files.sort();
    files
}

#[test]
fn scope_consistency() {
    // Given the extension specs, when PLAN.md is compared, then scope prose agrees with them.
    let plan = read_text("PLAN.md");
    let later = plan
        .split("Later, not in 0.1:")
        .nth(1)
        .unwrap()
        .split("## Design points")
        .next()
        .unwrap();
    let specs = spec_files();
    for name in ["tutte_more.yaml", "families_euler.yaml"] {
        assert!(
            specs
                .iter()
                .any(|(file, text)| file == name && text.contains("status: implemented")),
            "{name}"
        );
    }
    assert!(!later.contains("flow and reliability"), "{later}");
    assert!(!plan.contains("(unlabeled connected graphs, regular graphs)"));
    assert!(plan.contains("spec/tutte_more.yaml") && plan.contains("spec/families_euler.yaml"));
}

#[test]
fn public_contract_fields() {
    // Given each spec, when checked, then range, errors, type rule and citation status are stated.
    for (file, text) in spec_files() {
        for key in [
            "summary:",
            "signatures:",
            "range_note:",
            "types:",
            "citations:",
            "    read:",
        ] {
            assert!(text.contains(key), "{file} lacks {key}");
        }
    }
}

#[test]
fn provenance_consistency() {
    // Given spec citations, when provenance is checked, then each source is approved or unresolved.
    let provenance = read_text("PROVENANCE.md");
    for (file, text) in spec_files() {
        let lines: Vec<&str> = text.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            let Some(source) = line.trim().strip_prefix("- source:") else {
                continue;
            };
            let surname = source
                .trim()
                .trim_matches('"')
                .split([',', ' '])
                .next()
                .unwrap();
            let unresolved = source.contains("unresolved");
            assert!(
                provenance.contains(surname) || unresolved,
                "{file}: {source} is neither approved nor unresolved"
            );
            let rest = lines.get(index + 1..index + 3).unwrap().join("\n");
            if rest.contains("read: none") {
                assert!(
                    rest.contains("missing") || rest.contains("documentation only"),
                    "{file}: invented locator for {source}"
                );
            }
        }
    }
}
