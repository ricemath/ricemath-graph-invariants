//! Test of `tools/gate_scope.py`: its self-test checks the rules of the shorter review gate.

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
