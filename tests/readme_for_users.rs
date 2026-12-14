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
fn readme_starts_with_the_crate_name_languages_and_a_description() {
    // Given the README, when the first lines are read, then the crate name comes first.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-graph-invariants"));
    // Then the Languages line comes next, and a plain description follows before Install.
    let mut text = lines.filter(|line| !line.trim().is_empty());
    let languages = text.next().unwrap_or_default();
    assert!(languages.starts_with("**Languages:**"), "{languages}");
    let description = text.next().unwrap_or_default();
    assert!(!description.starts_with('#'), "description missing");
    assert!(
        !description.starts_with("<!--"),
        "marker before description"
    );
    let install = heading_position("## Install").unwrap_or_default();
    assert!(README.find(description).unwrap_or(usize::MAX) < install);
    assert!(
        README
            .get(..install)
            .unwrap_or_default()
            .contains("calculates")
    );
}

#[test]
fn readme_headings_come_in_order() {
    // Given the README, when the headings are found, then the sections are in the planned order.
    let headings = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in headings {
        let at = heading_position(heading);
        assert!(at.is_some(), "missing {heading}");
        let at = at.unwrap_or_default();
        assert!(at >= last, "{heading} out of order");
        last = at;
    }
    assert!(heading_position("## Other languages").is_none());
    // Then the install command is in the Install section.
    let install = heading_position("## Install").unwrap_or_default();
    let quick = heading_position("## Quick start").unwrap_or_default();
    let install_text = README.get(install..quick).unwrap_or_default();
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
