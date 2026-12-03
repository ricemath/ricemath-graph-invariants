//! Regression checks for the lint standard checker.

#[cfg(test)]
mod common;

#[test]
fn cfg_attr_checks_every_lint_and_ignores_quoted_reasons() {
    let script = r#"
import runpy
checker = runpy.run_path("tools/lint/check_lints.py")
attributes = checker["attributes"]
marker = chr(35)
assert attributes(marker + '[cfg_attr(test, expect(dead_code, reason = "x"), allow(unused))]') == [
    ("expect", 'dead_code, reason = "x"'), ("allow", "unused")]
assert attributes(marker + '[cfg_attr(test, cfg_attr(unix, allow(dead_code)), expect(unused))]') == [
    ("allow", "dead_code"), ("expect", "unused")]
assert attributes(marker + '[expect(dead_code, reason = "allow(unused) and ) are text")]') == [
    ("expect", 'dead_code, reason = "allow(unused) and ) are text"')]
"#;
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 is required by the project gate");
    assert!(
        output.status.success(),
        "lint parser regression failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
