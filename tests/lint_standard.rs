//! Regression checks for the lint standard checker.

#[cfg(test)]
mod common;
mod tool_present;

use tool_present::tool_present;

#[test]
fn cfg_attr_checks_every_lint_and_ignores_quoted_reasons() {
    if !tool_present("python3", "--version") {
        return;
    }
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
    let result = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let output = match result {
        Ok(output) => output,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(
        output.status.success(),
        "lint parser regression failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
