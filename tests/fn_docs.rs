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
