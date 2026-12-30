//! Reads `.github/workflows/c-release.yml` as text: every `$LIB_...` name used in
//! the workflow must have a value in its top-level `env:` block.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn read_workflow() -> Option<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".github")
        .join("workflows")
        .join("c-release.yml");
    if !path.is_file() {
        return None;
    }
    Some(
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display())),
    )
}

/// Names of the top-level `env:` block: lines indented by two spaces after `env:` at column 0.
fn top_level_env_names(yaml: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut in_env = false;
    for line in yaml.lines() {
        if line == "env:" {
            in_env = true;
            continue;
        }
        if in_env && !line.is_empty() && !line.starts_with(' ') && !line.starts_with('#') {
            break;
        }
        if in_env {
            let trimmed = line.trim_start();
            if line.starts_with("  ") && !line.starts_with("   ") {
                if let Some((key, _)) = trimmed.split_once(':') {
                    names.insert(key.trim().to_string());
                }
            }
        }
    }
    names
}

/// Every `LIB_...` identifier that follows `$`, `${` or `env.`/`env:` on a line.
fn used_lib_names(yaml: &str) -> BTreeSet<String> {
    let mut used = BTreeSet::new();
    for line in yaml.lines() {
        let mut rest = line;
        while let Some(at) = rest.find("LIB_") {
            let before = &rest[..at];
            let prefixed = before.ends_with('$')
                || before.ends_with('{')
                || before.ends_with("env:")
                || before.ends_with("env.");
            let ident: String = rest[at..]
                .chars()
                .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '_')
                .collect();
            if prefixed && ident.len() > "LIB_".len() {
                used.insert(ident.clone());
            }
            rest = &rest[at + ident.len().max(4)..];
        }
    }
    used
}

#[test]
fn every_lib_name_used_in_c_release_has_a_value_in_env() {
    let Some(yaml) = read_workflow() else {
        return;
    };
    let defined = top_level_env_names(&yaml);
    let used = used_lib_names(&yaml);
    assert!(
        !used.is_empty(),
        "c-release.yml uses no LIB_ names; the check found nothing"
    );
    let missing: Vec<&String> = used.iter().filter(|n| !defined.contains(*n)).collect();
    assert!(
        missing.is_empty(),
        "c-release.yml uses LIB_ names with no value in its env block: {missing:?}"
    );
}

#[test]
fn c_release_processor_level_check_makes_the_target_folder_first() {
    let Some(yaml) = read_workflow() else {
        return;
    };
    let make_at = yaml
        .find("mkdir -p target\n")
        .expect("c-release.yml never makes the target folder");
    let rustc_at = yaml
        .find("rustc tests/c-archives/cpu.rs -o target/cpu-level")
        .expect("c-release.yml has no processor level build");
    assert!(
        make_at < rustc_at,
        "mkdir -p target must come before the rustc call"
    );
}
