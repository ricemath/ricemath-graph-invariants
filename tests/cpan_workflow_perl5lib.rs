//! Checks that every job of the CPAN workflow that calls `cpanm` writes PERL5LIB
//! to `GITHUB_ENV` (text reads only). cpanm installs in ~/perl5 when it is not root.

use std::fs;
use std::path::Path;

#[test]
fn cpan_jobs_that_call_cpanm_write_perl5lib() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".github")
        .join("workflows")
        .join("cpan.yml");
    // Unpacked packages have no .github folder: the repository checkout runs this test.
    let Ok(text) = fs::read_to_string(&path) else {
        return;
    };
    let mut jobs: Vec<(String, String)> = Vec::new();
    let mut current: Option<(String, String)> = None;
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            if let Some(job) = current.take() {
                jobs.push(job);
            }
            current = Some((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some((_, body)) = current.as_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    if let Some(job) = current.take() {
        jobs.push(job);
    }
    assert!(!jobs.is_empty(), "no jobs found in cpan.yml");
    let mut checked = 0;
    for (name, body) in &jobs {
        if !body.contains("cpanm ") {
            continue;
        }
        checked += 1;
        assert!(
            body.contains("sudo apt-get install -y cpanminus"),
            "job {name} calls cpanm but does not install cpanminus"
        );
        assert!(
            body.contains("echo \"PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
            "job {name} calls cpanm but does not write PERL5LIB to GITHUB_ENV"
        );
    }
    assert!(checked > 0, "no job of cpan.yml calls cpanm");
}
