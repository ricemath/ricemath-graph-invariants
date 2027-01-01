//! Test of `tools/gate_scope.py`: its self-test checks the rules of the shorter review gate.

#[cfg(test)]
mod common;

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tool = root.join("tools/gate_scope.py");
    if !tool.is_file() {
        // The crate package has no tools/ folder: there is nothing to check here.
        eprintln!("SKIP: tools/gate_scope.py is not in this package");
        return;
    }
    let python = Command::new("python3").arg("--version").output();
    if python.is_err() {
        eprintln!("SKIP: python3 is not installed");
        return;
    }
    let out = Command::new("python3")
        .arg("-I")
        .arg(&tool)
        .arg("--self-test")
        .current_dir(root)
        .output()
        .expect("python3 runs tools/gate_scope.py");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "gate_scope self-test failed:\n{text}");
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output:\n{text}"
    );
}

#[test]
fn gate_scope_review_path_rules() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_scope.py").is_file() {
        return;
    }
    let out = Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import runpy
scope = runpy.run_path('tools/gate_scope.py')
kept = scope['kept']
# Given a language and its supporting files, when classified, then only its needs run.
assert kept(['php/src/api.php', 'tools/gate.d/40-php.sh',
             'tools/lint/php.ini', 'docs/php.md', 'README.md']) == {'php'}
# Given Rust tests, when classified, then Rust runs without language bindings.
assert kept(['tests/gate_scope.rs']) == {'rust'}
# Given shared implementation or unknown gate parts, when classified, then run everything.
for path in ('src/lib.rs', 'capi/src/lib.rs', 'tools/gate.d/40-shared.sh', 'unknown'):
    assert kept([path]) is None, path
# Given text, when classified, then repository checks suffice.
assert kept(['AGENTS.md', 'README.md', 'docs/design.md']) == set()
assert kept(['tools/language_gaps/php.txt']) == {'php'}
print('review path rules: ok')
",
        ])
        .current_dir(root)
        .output()
        .expect("python3 checks review scope paths");
    assert!(
        out.status.success(),
        "review path rules failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
