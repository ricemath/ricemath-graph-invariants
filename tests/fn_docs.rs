//! Regression checks for required public-function rustdoc sections.

#[cfg(test)]
mod common;
mod tool_present;

use tool_present::tool_present;

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn check(source: Option<&str>) -> Option<Output> {
    if !tool_present("python3", "--version") {
        return None;
    }
    let mut command = Command::new("python3");
    command
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if source.is_some() {
        command.arg("--stdin").stdin(Stdio::piped());
    }
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return None;
        }
    };
    if let Some(text) = source {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
    Some(child.wait_with_output().unwrap())
}

macro_rules! checked {
    ($source:expr) => {
        match check($source) {
            Some(output) => output,
            None => return,
        }
    };
}

const DOCS: &str = "/// # Usage\n/// Call this function.\n/// # Examples\n/// An example.\n/// # See also\n/// Related items.\n";

#[test]
fn missing_sections_report_function_and_line() {
    // Given an undocumented public function, when checked, then all missing sections are named.
    let output = checked!(Some("\npub fn absent() -> Result<(), Error> { Ok(()) }"));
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
        let output = checked!(Some(&source));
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
    let output = checked!(Some(&source));
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("# Errors")
    );
    assert!(
        checked!(Some(&format!("/// # Errors\n/// On failure.\n{source}")))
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
    assert!(checked!(Some(&source)).status.success());
}

#[test]
fn docs_cannot_leak_from_previous_item_or_code_fence() {
    let source = format!("{DOCS}pub fn first() {{}}\npub fn second() {{}}");
    assert_eq!(checked!(Some(&source)).status.code(), Some(1));
    let source =
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn fenced() {}";
    assert_eq!(checked!(Some(source)).status.code(), Some(1));
}

#[test]
fn crate_public_functions_have_required_docs() {
    // Given the crate sources, when checked, then every public function passes.
    let output = checked!(None);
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

/// The text of a joined file, made at run time by `tools/parts.py` (a fresh clone has no such file).
fn joined_text(name: &str) -> String {
    let out = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(out.status.success(), "parts.py --show {name} failed");
    String::from_utf8(out.stdout).unwrap()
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
    let provenance = joined_text("PROVENANCE.md");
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

/// The value of a top-level `key:` line of a spec, without quotes.
fn spec_field<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find_map(|line| line.strip_prefix(key)?.strip_prefix(':'))
        .unwrap_or_else(|| panic!("no {key}"))
        .trim()
        .trim_matches('"')
}

/// The items of a `[a, b]` list field of a spec.
fn spec_list(text: &str, key: &str) -> Vec<String> {
    spec_field(text, key)
        .trim_matches(['[', ']'])
        .split(',')
        .map(|item| item.trim().to_owned())
        .collect()
}

/// The `(source, locator, read)` triples of the citations of a spec.
fn spec_citations(text: &str) -> Vec<(String, String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let value = |line: &str, key: &str| {
        line.trim()
            .strip_prefix(key)
            .unwrap_or_else(|| panic!("{line} lacks {key}"))
            .trim()
            .trim_matches('"')
            .to_owned()
    };
    lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.trim().starts_with("- source:"))
        .map(|(index, line)| {
            (
                value(line, "- source:"),
                value(lines[index + 1], "locator:"),
                value(lines[index + 2], "read:"),
            )
        })
        .collect()
}

/// The `///` block above `pub fn <name>` (or `pub const fn`) in `source`, trimmed lines.
fn fn_doc(source: &str, name: &str) -> Option<String> {
    let lines: Vec<&str> = source.lines().collect();
    let at = lines.iter().position(|line| {
        let line = line.trim_start();
        [format!("pub fn {name}"), format!("pub const fn {name}")]
            .iter()
            .any(|head| {
                line.strip_prefix(head.as_str())
                    .is_some_and(|rest| rest.starts_with(['(', '<']))
            })
    })?;
    let mut docs: Vec<&str> = lines[..at]
        .iter()
        .rev()
        .map(|line| line.trim())
        .skip_while(|line| line.starts_with("#["))
        .take_while(|line| line.starts_with("///"))
        .collect();
    docs.reverse();
    Some(docs.join("\n"))
}

/// The public function names declared in `source` (code lines only).
fn public_fns(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|line| {
            let line = line.trim_start();
            let rest = line
                .strip_prefix("pub fn ")
                .or_else(|| line.strip_prefix("pub const fn "))?;
            Some(rest.split(['(', '<']).next().unwrap().trim().to_owned())
        })
        .collect()
}

#[test]
fn rustdoc_citation_status() {
    // Given each public function of src/, when its rustdoc is read, then it names the citation
    // status of its spec (every source, locator and read value), or the explicit status `none`
    // for the shared-API items that no spec covers.
    let mut covered: Vec<(String, String)> = Vec::new();
    for (file, text) in spec_files() {
        let module = spec_field(&text, "module");
        let source = read_text(&format!("src/{module}.rs"));
        let citations = spec_citations(&text);
        assert!(!citations.is_empty(), "{file} has no citation");
        for name in spec_list(&text, "functions") {
            let doc = fn_doc(&source, &name).unwrap_or_else(|| panic!("{module}::{name}"));
            assert!(
                doc.contains("/// # Citation"),
                "{name}: no citation section"
            );
            assert!(
                doc.contains(&format!("`spec/{file}`")),
                "{name}: spec not named"
            );
            for (cited, locator, read) in &citations {
                let line = format!("/// - {cited}; locator: `{locator}`; read: `{read}`.");
                assert!(doc.contains(&line), "{name}: lacks {line}");
            }
            covered.push((format!("{module}.rs"), name));
        }
    }
    let dir = format!("{}/src", env!("CARGO_MANIFEST_DIR"));
    let mut checked = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let source = std::fs::read_to_string(&path).unwrap();
        for name in public_fns(&source) {
            checked += 1;
            if covered.iter().any(|(f, n)| *f == file && *n == name) {
                continue;
            }
            // A public function with no spec is only allowed in the shared API files.
            assert!(
                file == "graph.rs" || file == "poly.rs",
                "{file}: {name} has no spec"
            );
            let doc = fn_doc(&source, &name).unwrap_or_else(|| panic!("{file}: {name}"));
            assert!(
                doc.contains("/// # Citation") && doc.contains("citation status: none"),
                "{file}: {name} states no citation status"
            );
        }
    }
    assert!(checked > covered.len(), "{checked}");
}

#[test]
fn rustdoc_number_type_rule() {
    // Given the charpoly specs, when rustdoc is checked, then exact integer types are stated.
    let source = read_text("src/charpoly.rs");
    let mut count = 0;
    for (file, text) in spec_files() {
        if spec_field(&text, "module") != "charpoly" {
            continue;
        }
        for name in spec_list(&text, "functions") {
            let doc = fn_doc(&source, &name).unwrap_or_else(|| panic!("{file}: {name}"));
            assert!(doc.contains("Exact-integer exemption"), "{name}");
            assert!(doc.contains("checked integer"), "{name}");
            for ty in spec_list(&text, "types") {
                assert!(doc.contains(&format!("`{ty}`")), "{name}: {ty}");
            }
            count += 1;
        }
    }
    assert!(count >= 2, "characteristic polynomials must be checked");
}
