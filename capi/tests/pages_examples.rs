//! Given docs/c-api.md, when each marked C example is compiled and run, then its output is the text block
//! after it. Each function section has the parts of the page form.
#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(test)]
mod pages_examples {
    #[cfg(all(unix, not(target_env = "musl")))]
    use super::tool_present::tool_present;
    #[cfg(all(unix, not(target_env = "musl")))]
    use core::fmt::Write as _;
    #[cfg(all(unix, not(target_env = "musl")))]
    use std::path::PathBuf;
    #[cfg(all(unix, not(target_env = "musl")))]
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

    #[cfg(all(unix, not(target_env = "musl")))]
    /// The value of an option, or a panic with the reason (the lint rule denies `expect`).
    fn some<T>(value: Option<T>, why: &str) -> T {
        match value {
            Some(v) => v,
            None => panic!("{why}"),
        }
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    /// The value of a result, or a panic with the reason.
    fn good<T, E: core::fmt::Debug>(value: Result<T, E>, why: &str) -> T {
        match value {
            Ok(v) => v,
            Err(e) => panic!("{why}: {e:?}"),
        }
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    /// The body of the fence that follows `marker`, and the text fence after it if any.
    fn blocks(marker: &str) -> Vec<(String, Option<String>)> {
        let mut out = Vec::new();
        let mut rest = PAGE;
        while let Some(at) = rest.find(marker) {
            rest = &rest[at + marker.len()..];
            let code = some(rest.split_once("```c\n"), "c fence").1;
            let (code, after) = some(code.split_once("```"), "end of fence");
            let text = after
                .strip_prefix("\n\n```text\n")
                .map(|t| some(t.split_once("```"), "end of text").0.to_owned());
            out.push((code.to_owned(), text));
        }
        out
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    fn library() -> PathBuf {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let name = "libricemath_graph_invariants_capi.a";
        let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        let found = [
            tmp.join("..").join(name),
            root.join("target/release").join(name),
        ];
        some(
            found.into_iter().find(|p| p.is_file()),
            "build the C library first: cargo build --release -p ricemath-graph-invariants-capi",
        )
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    fn run(source: &str, tag: &str) -> String {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        let c = dir.join(format!("page_{tag}.c"));
        let exe = dir.join(format!("page_{tag}"));
        good(std::fs::write(&c, source), "write c file");
        let include = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("include");
        let built = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(include)
            .arg(&c)
            .arg(library())
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output();
        let built = good(built, "run cc");
        assert!(
            built.status.success(),
            "{}",
            String::from_utf8_lossy(&built.stderr)
        );
        let ran = good(Command::new(&exe).output(), "run example");
        assert!(ran.status.success(), "the example returned a failure");
        good(String::from_utf8(ran.stdout), "utf8")
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    const HEAD: &str = "#include \"ricemath_graphinv.h\"\n#include <stdio.h>\nint main(void) {\n";

    // Given each marked example of docs/c-api.md, when it runs on the library, then it prints the block after it.
    #[test]
    #[cfg(all(unix, not(target_env = "musl")))]
    fn function_examples_print_the_page_output() {
        if !tool_present("cc", "--version") {
            return;
        }
        let setup = &blocks("<!-- page-setup -->")[0].0;
        let examples = blocks("<!-- page-example -->");
        assert!(examples.len() >= 28, "one example for each function");
        let mut source = format!("{HEAD}{setup}\n");
        let mut want = String::new();
        for (code, text) in &examples {
            let _ = write!(source, "{{\n{code}}}\n");
            want.push_str(some(text.as_deref(), "an output block"));
        }
        source.push_str("return 0;\n}\n");
        assert_eq!(run(&source, "all"), want);
    }

    // Given the error example of docs/c-api.md, when it runs, then it prints the status, the kind name and the reason.
    #[test]
    #[cfg(all(unix, not(target_env = "musl")))]
    fn error_example_prints_the_page_output() {
        if !tool_present("cc", "--version") {
            return;
        }
        let (code, text) = &blocks("<!-- page-error -->")[0];
        let source = format!("{HEAD}{code}return 0;\n}}\n");
        assert_eq!(run(&source, "error"), some(text.clone(), "an output block"));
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
}
