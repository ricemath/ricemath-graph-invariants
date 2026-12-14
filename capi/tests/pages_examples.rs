//! Given docs/c-api.md, when each marked C example is compiled and run, then its output is the text block
//! after it. Each function section has the parts of the page form.
use std::path::PathBuf;
use std::process::Command;

const PAGE: &str = include_str!("../../docs/c-api.md");
const PARTS: [&str; 7] = [
    "In plain words",
    "Call",
    "Inputs",
    "Result",
    "Errors",
    "Example",
    "Method",
];

/// The body of the fence that follows `marker`, and the text fence after it if any.
fn blocks(marker: &str) -> Vec<(String, Option<String>)> {
    let mut out = Vec::new();
    let mut rest = PAGE;
    while let Some(at) = rest.find(marker) {
        rest = &rest[at + marker.len()..];
        let code = rest.split_once("```c\n").expect("c fence").1;
        let (code, after) = code.split_once("```").expect("end of fence");
        let text = after
            .strip_prefix("\n\n```text\n")
            .map(|t| t.split_once("```").expect("end of text").0.to_owned());
        out.push((code.to_owned(), text));
    }
    out
}

fn library() -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let name = "libricemath_graph_invariants_capi.a";
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let found = [
        tmp.join("..").join(name),
        root.join("target/release").join(name),
    ];
    found.into_iter().find(|p| p.is_file()).expect(
        "build the C library first: cargo build --release -p ricemath-graph-invariants-capi",
    )
}

fn run(source: &str, tag: &str) -> String {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let c = dir.join(format!("page_{tag}.c"));
    let exe = dir.join(format!("page_{tag}"));
    std::fs::write(&c, source).expect("write c file");
    let include = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("include");
    let built = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(include)
        .arg(&c)
        .arg(library())
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .expect("run cc");
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let ran = Command::new(&exe).output().expect("run example");
    assert!(ran.status.success(), "the example returned a failure");
    String::from_utf8(ran.stdout).expect("utf8")
}

const HEAD: &str = "#include \"ricemath_graphinv.h\"\n#include <stdio.h>\nint main(void) {\n";

// Given each marked example of docs/c-api.md, when it runs on the library, then it prints the block after it.
#[test]
fn function_examples_print_the_page_output() {
    let setup = &blocks("<!-- page-setup -->")[0].0;
    let examples = blocks("<!-- page-example -->");
    assert!(examples.len() >= 28, "one example for each function");
    let mut source = format!("{HEAD}{setup}\n");
    let mut want = String::new();
    for (code, text) in &examples {
        source.push_str(&format!("{{\n{code}}}\n"));
        want.push_str(text.as_deref().expect("an output block"));
    }
    source.push_str("return 0;\n}\n");
    assert_eq!(run(&source, "all"), want);
}

// Given the error example of docs/c-api.md, when it runs, then it prints the status, the kind name and the reason.
#[test]
fn error_example_prints_the_page_output() {
    let (code, text) = &blocks("<!-- page-error -->")[0];
    let source = format!("{HEAD}{code}return 0;\n}}\n");
    assert_eq!(
        run(&source, "error"),
        text.clone().expect("an output block")
    );
}

// Given each function section, when its parts are listed, then it has the seven parts of the page form.
#[test]
fn each_function_section_has_all_parts() {
    let sections: Vec<&str> = PAGE
        .split("\n### ")
        .skip(1)
        .filter(|s| s.contains("- **Example:**"))
        .collect();
    assert!(sections.len() >= 28, "a section for each function");
    for s in sections {
        let title = s.lines().next().unwrap_or_default();
        for part in PARTS {
            assert!(
                s.contains(&format!("- **{part}:**")),
                "{title} lacks {part}"
            );
        }
    }
}
