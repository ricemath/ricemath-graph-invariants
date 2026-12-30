//! Checks that each workflow defines its `LIB_` names and installs the programs it calls (text reads only).

use std::fs;
use std::path::Path;

/// Returns the workflow files, or `None` when the folder is absent (unpacked crate file).
fn workflows() -> Option<Vec<(String, String)>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".github")
        .join("workflows");
    if !dir.is_dir() {
        eprintln!("no .github/workflows folder here; check skipped");
        return None;
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).expect("cannot list workflows") {
        let path = entry.expect("entry").path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("yml"))
        {
            let text =
                fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {name}: {e}"));
            out.push((name, text));
        }
    }
    assert!(!out.is_empty(), "the workflows folder has no yml file");
    Some(out)
}

/// Splits a workflow into jobs (a job key has exactly two spaces of indent, under `jobs:`).
fn jobs(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if !line.starts_with(' ') && !line.is_empty() {
            in_jobs = line.starts_with("jobs:");
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push(String::new());
        }
        if let Some(job) = out.last_mut() {
            job.push_str(line);
            job.push('\n');
        }
    }
    out
}

/// Names that start with `LIB_` in a text.
fn lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let b = text.as_bytes();
    let mut i = 0;
    while i + 4 <= b.len() {
        let boundary = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
        if boundary && text[i..].starts_with("LIB_") {
            let mut j = i + 4;
            while j < b.len()
                && (b[j].is_ascii_uppercase() || b[j].is_ascii_digit() || b[j] == b'_')
            {
                j += 1;
            }
            names.push(text[i..j].to_string());
            i = j;
        } else {
            i += 1;
        }
    }
    names
}

fn undefined_libs(text: &str) -> Vec<String> {
    let mut bad: Vec<String> = Vec::new();
    for name in lib_names(text) {
        let defined = text.lines().any(|l| {
            let t = l.trim_start().trim_start_matches("- ");
            t.strip_prefix(name.as_str())
                .is_some_and(|r| r.starts_with(':'))
        });
        if !defined && !bad.contains(&name) {
            bad.push(name);
        }
    }
    bad
}

#[test]
fn every_used_lib_name_is_defined() {
    let Some(files) = workflows() else { return };
    for (name, text) in files {
        let bad = undefined_libs(&text);
        assert!(bad.is_empty(), "{name} uses undefined names: {bad:?}");
    }
}

#[test]
fn an_undefined_lib_name_is_found_and_named() {
    let sample = "env:\n  LIB_A: 1\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_libs(sample), vec!["LIB_B".to_string()]);
}

fn calls(job: &str, program: &str) -> Option<usize> {
    let pat = format!("{program} ");
    job.lines().position(|l| {
        let t = l.trim_start();
        !t.starts_with('#')
            && (t.starts_with(&pat)
                || t.contains(&format!("&& {pat}"))
                || t.contains(&format!("run: {pat}"))
                || t.contains(&format!("\"$py/python\" -m {program}"))
                || t.contains(&format!("python -m {program} ")))
    })
}

fn line_of(job: &str, needle: &str) -> Option<usize> {
    job.lines().position(|l| l.contains(needle))
}

#[test]
fn pytest_and_cpanm_are_installed_before_use() {
    let Some(files) = workflows() else { return };
    for (name, text) in files {
        for job in jobs(&text) {
            if let Some(at) = calls(&job, "pytest") {
                let inst = job
                    .lines()
                    .take(at)
                    .any(|l| l.contains("pip install") && l.contains("pytest"));
                assert!(
                    inst,
                    "{name}: a job calls pytest with no earlier install:\n{}",
                    job.lines().next().unwrap_or("")
                );
            }
            if let Some(at) = calls(&job, "cpanm") {
                let inst = job.lines().take(at).any(|l| {
                    l.contains("Install cpanm")
                        || l.contains("install App::cpanminus")
                        || l.contains("apt-get install") && l.contains("cpanminus")
                });
                assert!(inst, "{name}: a job calls cpanm with no earlier install");
                assert!(
                    job.contains("PERL5LIB") && job.contains("GITHUB_ENV"),
                    "{name}: a cpanm job does not set PERL5LIB in GITHUB_ENV"
                );
            }
        }
    }
}

#[test]
fn java_jobs_use_setup_java_before_first_use() {
    let Some(files) = workflows() else { return };
    let mut seen = 0;
    for (name, text) in files {
        assert!(
            !text.contains("JAVA_HOME_25"),
            "{name}: uses a machine Java name"
        );
        for job in jobs(&text) {
            let first = ["javac", "java", "mvn"]
                .iter()
                .filter_map(|p| calls(&job, p))
                .min();
            if let Some(at) = first {
                let setup = line_of(&job, "actions/setup-java@").unwrap_or(usize::MAX);
                assert!(
                    setup < at,
                    "{name}: a job uses Java before a setup-java step"
                );
                seen += 1;
            }
        }
    }
    assert!(seen > 0, "no Java job found");
}
