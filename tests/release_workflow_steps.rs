//! Checks the order of steps in the release and CPAN workflows (text reads only).

use std::fs;
use std::path::Path;

/// The workflows are not in the crate package. In an unpacked package there is no
/// `.github` folder, so the tests return early there; the repository checkout runs them.
fn read(name: &str) -> Option<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".github")
        .join("workflows");
    let path = dir.join(name);
    if !path.is_file() {
        return None;
    }
    Some(
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display())),
    )
}

#[test]
fn release_check_builds_the_c_library_before_the_tests() {
    let Some(yaml) = read("release.yml") else {
        return;
    };
    let build_cmd = "- run: cargo build --locked --release -p ricemath-graph-invariants-capi";
    let test_cmd = "- run: cargo test --workspace --locked --release";
    let build_at = yaml
        .find(build_cmd)
        .expect("release.yml has no step that builds the C library");
    let test_at = yaml
        .find(test_cmd)
        .expect("release.yml has no workspace test step");
    assert!(
        build_at < test_at,
        "the C library build must come before the workspace tests"
    );
}

#[test]
fn cpan_jobs_install_cpanm_before_the_first_cpanm_call() {
    let Some(yaml) = read("cpan.yml") else { return };
    let install = "name: Install cpanm";
    let first_call = "run: cpanm ";
    // A job starts at a line with exactly two spaces of indent before a key.
    let mut jobs: Vec<String> = Vec::new();
    for line in yaml.lines() {
        let is_job_start = line.starts_with("  ") && !line.starts_with("   ");
        if is_job_start {
            jobs.push(String::new());
        }
        if let Some(job) = jobs.last_mut() {
            job.push_str(line);
            job.push('\n');
        }
    }
    let mut checked = 0;
    for job in jobs.iter().filter(|j| j.contains(first_call)) {
        let call_at = job.find(first_call).unwrap();
        let install_at = job
            .find(install)
            .expect("a job calls cpanm without an Install cpanm step");
        assert!(install_at < call_at, "Install cpanm must come before cpanm");
        checked += 1;
    }
    assert!(
        checked >= 1,
        "no job calls cpanm; the test found nothing to check"
    );
}
