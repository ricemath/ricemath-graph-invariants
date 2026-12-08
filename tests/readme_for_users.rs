//! Checks that README.md, the crates.io crate page, is written for users of the crate.

const README: &str = include_str!("../README.md");

/// Gives the byte position of a line that is exactly `heading`, if one exists.
fn heading_position(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn readme_starts_with_the_crate_name_and_a_description() {
    // Given the README, when the first lines are read, then the crate name comes first.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-graph-invariants"));
    // Then a paragraph of plain text, not a heading or a marker, comes next.
    let first_text = lines
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default();
    assert!(
        !first_text.starts_with('#'),
        "description missing: {first_text}"
    );
    assert!(!first_text.starts_with("<!--"), "marker before description");
    assert!(
        first_text.contains("calculates"),
        "description: {first_text}"
    );
}

#[test]
fn readme_headings_come_in_order() {
    // Given the README, when the headings are found, then Install, Example and Citations are in order.
    let install = heading_position("## Install");
    let example = heading_position("## Example");
    let citations = heading_position("## Citations and licence");
    assert!(install.is_some() && example.is_some() && citations.is_some());
    let (install, example, citations) = (
        install.unwrap_or_default(),
        example.unwrap_or_default(),
        citations.unwrap_or_default(),
    );
    assert!(install < example, "Install must come before Example");
    assert!(example < citations, "Example must come before Citations");
    // When Other languages exists, then it comes after Example.
    if let Some(other) = heading_position("## Other languages") {
        assert!(example < other, "Other languages must come after Example");
    }
    // Then the install command is in the Install section.
    let install_text = README.get(install..example).unwrap_or_default();
    assert!(install_text.contains("cargo add ricemath-graph-invariants"));
    assert!(install_text.contains("ricemath-graph-invariants = \"0.1\""));
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when it is searched, then no text about the repository work occurs.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn readme_lists_each_language_with_status_and_document() {
    // Given the README, when Other languages is read, then each language has a header, a status and a link.
    let other = heading_position("## Other languages");
    assert!(other.is_some(), "missing ## Other languages");
    let other = other.unwrap_or_default();
    let section = README.get(other..).unwrap_or_default();
    let section = section
        .get(..section.find("\n## Citations").unwrap_or(section.len()))
        .unwrap_or_default();
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let mut last = 0;
    for (header, document) in languages {
        let start = section
            .lines()
            .scan(0, |offset, line| {
                let here = *offset;
                *offset += line.len() + 1;
                Some((here, line))
            })
            .find(|(_, line)| *line == header)
            .map(|(here, _)| here);
        assert!(start.is_some(), "missing {header}");
        let start = start.unwrap_or_default();
        assert!(start >= last, "{header} out of order");
        last = start;
        let body = section.get(start + header.len()..).unwrap_or_default();
        let body = body
            .get(..body.find("\n### ").unwrap_or(body.len()))
            .unwrap_or_default();
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header} has no status"
        );
        assert!(
            body.contains(&format!("]({document})")),
            "{header} has no link to {document}"
        );
    }
}
