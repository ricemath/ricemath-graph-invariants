//! Checks language selection and lint failures without installed language tools.
#![cfg(unix)]

#[cfg(test)]
mod common;

use core::error::Error;
use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;
static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Sandbox(PathBuf);

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn script() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("tools/ is absent in the packaged crate; lint script test skipped");
        return None;
    }
    let path = root.join("tools/lint.sh");
    assert!(path.is_file(), "tools/lint.sh is missing");
    Some(path)
}

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("git runs");
    assert!(output.status.success(), "{output:?}");
}

fn sandbox(source: &Path) -> Result<Sandbox, Box<dyn Error>> {
    let root = std::env::temp_dir().join(format!(
        "graphinv-lint-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&root)?;
    let temp = Sandbox(root);
    for folder in ["tools", "bin", "home", "wasm", "go"] {
        fs::create_dir(temp.0.join(folder))?;
    }
    fs::copy(source, temp.0.join("tools/lint.sh"))?;
    fs::write(temp.0.join("wasm/checked.js"), "const x = 1;\n")?;
    fs::write(temp.0.join("go/checked.go"), "package checked\n")?;
    for tool in [
        "git", "dirname", "mktemp", "sort", "cut", "grep", "cat", "touch", "rm",
    ] {
        let found = Command::new("/bin/sh")
            .args(["-c", "command -v \"$1\"", "find-tool", tool])
            .env("PATH", "/usr/bin:/bin")
            .output()?;
        assert!(
            found.status.success(),
            "required test utility {tool} is missing"
        );
        let path = String::from_utf8(found.stdout)?;
        symlink(path.trim(), temp.0.join("bin").join(tool))?;
    }
    git(&temp.0, &["init", "-q"]);
    git(&temp.0, &["add", "tools", "wasm", "go"]);
    git(
        &temp.0,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "initial",
        ],
    );
    git(&temp.0, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Ok(temp)
}

fn stub(root: &Path, name: &str, code: i32) -> TestResult {
    let path = root.join("bin").join(name);
    fs::write(
        &path,
        format!("#!/bin/sh\necho '{name} invoked' >&2\nexit {code}\n"),
    )?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

fn run(root: &Path, args: &[&str]) -> Output {
    Command::new("/bin/sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(root)
        .env("HOME", root.join("home"))
        .env("PATH", root.join("bin"))
        .env_remove("RICEMATH_JS_TOOLS")
        .output()
        .expect("lint script runs")
}

#[test]
fn clean_branch_selects_no_language() -> TestResult {
    // Given a clean shared head, when lint runs, then it names no language.
    let Some(source) = script() else {
        return Ok(());
    };
    let temp = sandbox(&source)?;
    let output = run(&temp.0, &[]);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    Ok(())
}

#[test]
fn untracked_and_committed_changes_select_only_their_language() -> TestResult {
    // Given a new wasm file, when lint runs, then only wasm runs, before and after commit.
    let Some(source) = script() else {
        return Ok(());
    };
    let temp = sandbox(&source)?;
    stub(&temp.0, "node", 0)?;
    fs::write(temp.0.join("wasm/new.js"), "const y = 2;\n")?;
    // A finding in the new file proves that untracked files are also checked.
    fs::write(
        temp.0.join("bin/node"),
        r#"#!/bin/sh
case "$2" in wasm/new.js) exit 8 ;; esac
"#,
    )?;
    let finding = run(&temp.0, &[]);
    assert_eq!(finding.status.code(), Some(1));
    assert!(String::from_utf8(finding.stdout)?.contains("lint: wasm has findings"));
    stub(&temp.0, "node", 0)?;
    for committed in [false, true] {
        if committed {
            git(&temp.0, &["add", "wasm/new.js"]);
            git(
                &temp.0,
                &[
                    "-c",
                    "user.name=Test",
                    "-c",
                    "user.email=test@example.invalid",
                    "-c",
                    "commit.gpgsign=false",
                    "commit",
                    "-qm",
                    "change",
                ],
            );
        }
        let output = run(&temp.0, &[]);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(String::from_utf8(output.stdout)?, "lint: wasm is done\n");
    }
    Ok(())
}

#[test]
fn finding_exits_one_and_names_language() -> TestResult {
    // Given a failing linter, when wasm lint runs, then it exits one and names wasm.
    let Some(source) = script() else {
        return Ok(());
    };
    let temp = sandbox(&source)?;
    stub(&temp.0, "node", 9)?;
    let output = run(&temp.0, &["wasm"]);
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stdout)?;
    assert!(text.contains("node invoked"), "{text}");
    assert!(text.contains("lint: wasm has findings"), "{text}");
    Ok(())
}

#[test]
fn missing_tool_fails() -> TestResult {
    // Given no node in an isolated PATH, when wasm lint runs, then the script fails.
    let Some(source) = script() else {
        return Ok(());
    };
    let temp = sandbox(&source)?;
    let output = run(&temp.0, &["wasm"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8(output.stdout)?.contains("lint: wasm has findings"));
    Ok(())
}

#[test]
fn all_languages_run_after_a_finding_and_list_only_names_them() -> TestResult {
    // Given two languages, when all lint runs, then a finding does not hide the other check.
    let Some(source) = script() else {
        return Ok(());
    };
    let temp = sandbox(&source)?;
    symlink("/bin/bash", temp.0.join("bin/bash"))?;
    stub(&temp.0, "node", 9)?;
    stub(&temp.0, "gofumpt", 0)?;
    stub(&temp.0, "goimports", 0)?;
    let output = run(&temp.0, &["--all"]);
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stdout)?;
    assert!(text.contains("lint: wasm has findings"), "{text}");
    assert!(text.contains("lint: go is done"), "{text}");
    let listed = run(&temp.0, &["--list"]);
    assert!(listed.status.success(), "{listed:?}");
    assert_eq!(String::from_utf8(listed.stdout)?, "wasm\ngo\n");
    Ok(())
}
