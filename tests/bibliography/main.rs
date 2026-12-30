//! `tools/bibliography.py --check` fails, with the name and what to write, for each fault. Each
//! test builds a small sample tree in a new folder under the system temp folder, writes the
//! generated files with `--write`, breaks one thing and runs `--check`. The sample has two
//! functions: `alpha` (a definition with a method section) and `beta` (a textbook function in the
//! gap list). Each test takes well under a second.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SRC: &str =
    "pub fn alpha(x: u32) -> u32 {\n    x\n}\n\npub fn beta(x: u32) -> u32 {\n    x\n}\n";
const WORKS: &str =
    "[book1]\nkind = \"book\"\nauthors = [\"Doe, J.\"]\ntitle = \"A Book\"\nchecked = \"no\"\n";
const FUNCS: &str = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/a.md#alpha\"\n\n[\"beta\"]\nkind = \"textbook\"\nmethod = \"docs/methods/a.md#beta\"\nrefs = [{ work = \"book1\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n";
const METHODS: &str = "# Methods\n\n## alpha\n\nDefinition: alpha returns its input.\n\n## beta\n\nSteps: beta returns its input.\n";

fn tool() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py")
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn run(root: &Path, flag: &str) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool())
        .arg(flag)
        .arg("--root")
        .arg(root)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// A written, passing sample tree.
fn sample(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("bibliography-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    put(&root, "src/a.rs", SRC);
    put(&root, "docs/bibliography/works.toml", WORKS);
    put(&root, "docs/bibliography/functions.toml", FUNCS);
    put(&root, "docs/bibliography/first-gaps.txt", "beta\n");
    put(
        &root,
        "docs/missing-citations.txt",
        "beta\tno source was read\n",
    );
    put(&root, "docs/methods/a.md", METHODS);
    assert!(run(&root, "--write").0);
    root
}

/// Break the sample and expect `--check` to fail with `needle` in its report.
fn fails(name: &str, change: impl Fn(&Path), needle: &str) {
    let root = sample(name);
    assert!(run(&root, "--check").0, "the sample must pass first");
    change(&root);
    let (ok, report) = run(&root, "--check");
    let _ = fs::remove_dir_all(&root);
    assert!(!ok, "the check must fail: {report}");
    assert!(
        report.contains(needle),
        "the report names {needle}: {report}"
    );
}

#[test]
fn the_sample_passes() {
    let root = sample("pass");
    let (ok, report) = run(&root, "--check");
    let _ = fs::remove_dir_all(&root);
    assert!(ok, "{report}");
}

#[test]
fn a_new_public_function_without_an_entry_fails_and_is_named() {
    fails(
        "noentry",
        |r| put(r, "src/a.rs", &format!("{SRC}\npub fn gamma() {{}}\n")),
        "gamma: no entry",
    );
}

#[test]
fn a_gap_name_that_is_not_in_first_gaps_fails() {
    fails(
        "newgap",
        |r| {
            put(r, "src/a.rs", &format!("{SRC}\npub fn gamma() {{}}\n"));
            put(r, "docs/missing-citations.txt", "beta\tr\ngamma\tr\n");
        },
        "gamma: not in docs/bibliography/first-gaps.txt",
    );
}

#[test]
fn a_function_with_no_read_source_must_be_in_the_gap_list() {
    fails(
        "notgap",
        |r| put(r, "docs/missing-citations.txt", ""),
        "beta: not complete and not in the gap list",
    );
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    fails(
        "completegap",
        |r| {
            put(r, "docs/bibliography/first-gaps.txt", "alpha\nbeta\n");
            put(r, "docs/missing-citations.txt", "alpha\tr\nbeta\tr\n");
        },
        "alpha: complete, so remove it",
    );
}

#[test]
fn a_name_that_is_not_in_src_fails() {
    fails(
        "nosrc",
        |r| put(r, "src/a.rs", "pub fn alpha() {}\n"),
        "beta: the entry names a function not in src/",
    );
}

#[test]
fn a_ref_that_names_no_work_fails() {
    fails(
        "nowork",
        |r| put(r, "docs/bibliography/works.toml", ""),
        "the work 'book1', which is not",
    );
}

#[test]
fn a_via_ref_without_the_via_work_fails() {
    fails(
        "novia",
        |r| {
            let text = FUNCS.replace("read = \"none\"", "read = \"via\", via = \"other\"");
            put(r, "docs/bibliography/functions.toml", &text);
        },
        "read via needs `via`",
    );
}

#[test]
fn a_missing_method_heading_fails() {
    fails(
        "noheading",
        |r| {
            put(
                r,
                "docs/methods/a.md",
                "# Methods\n\n## alpha\n\nDefinition: x.\n",
            );
        },
        "beta: the method heading is missing",
    );
}

#[test]
fn a_direct_ref_without_a_locator_fails() {
    fails(
        "nolocator",
        |r| {
            let text = FUNCS.replace("read = \"none\"", "read = \"direct\"");
            put(r, "docs/bibliography/functions.toml", &text);
        },
        "needs a locator that was read",
    );
}

#[test]
fn a_written_file_that_differs_fails() {
    fails(
        "differs",
        |r| put(r, "src/a.rs", &format!("/// Doc.\n{SRC}")),
        "src/a.rs: differs from the generated text",
    );
}

#[test]
fn a_made_file_is_written_and_not_compared() {
    let root = sample("made");
    put(&root, "docs/bibliography/works.bib", "changed\n");
    put(&root, "docs/pages/bibliography.md", "changed\n");
    let (ok, report) = run(&root, "--check");
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib")).unwrap();
    let _ = fs::remove_dir_all(&root);
    assert!(ok, "{report}");
    assert!(bib.contains("@misc{book1"), "{bib}");
}

#[test]
fn a_spec_citation_may_not_say_more_than_the_register() {
    fails(
        "spec",
        |r| {
            put(
                r,
                "spec/a.yaml",
                "citations:\n  - source: \"Doe\"\n    work: book1\n    locator: \"p. 1\"\n    read: direct\n",
            );
        },
        "says more than the register does",
    );
}
