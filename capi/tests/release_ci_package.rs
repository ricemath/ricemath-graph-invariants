//! Given release-ci.yml, when read, then each job tests the unpacked crate package.
// The root fixture helpers resolve fixtures relative to their crate, not capi.

fn workflow() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../.github/workflows/release-ci.yml"
    ))
    .unwrap_or_default()
}

/// The text of one job: from its header line to the next job header or the end.
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let start = text.find(&head).map_or(0, |at| at + 1);
    let rest = text.get(start..).unwrap_or_default();
    let body = rest.get(head.len() - 1..).unwrap_or_default();
    let end = body
        .lines()
        .scan(0usize, |at, line| {
            let here = *at;
            *at += line.len() + 1;
            Some((here, line))
        })
        .find(|(_, line)| line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':'))
        .map_or(body.len(), |(here, _)| here);
    body.get(..end).unwrap_or_default()
}

#[test]
fn given_release_ci_when_read_then_each_job_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(!body.is_empty(), "{name}: job missing");
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: no package step"
        );
        assert!(
            body.contains("tar -xzf"),
            "{name}: the package is not unpacked"
        );
        assert!(
            body.contains("CARGO_TARGET_DIR"),
            "{name}: no target dir for the package test"
        );
    }
    assert!(job(&text, "native").contains("cargo test --release)"));
    assert!(job(&text, "musl").contains("cargo test --release)"));
    assert!(job(&text, "emulated").contains("cross test --release --target ${{ matrix.target }})"));
    assert!(
        job(&text, "emulated").contains("CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml")
    );
}

#[test]
fn given_release_ci_when_read_then_native_and_musl_check_for_exactly_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        let body = job(&text, name);
        assert!(body.contains("expected exactly one .crate file"), "{name}");
        assert!(body.contains("-ne 1"), "{name}");
    }
}

#[test]
fn given_release_ci_when_read_then_the_windows_path_goes_through_cygpath() {
    let text = workflow();
    assert!(job(&text, "native").contains(
        "if [ \"$RUNNER_OS\" = Windows ]; then pkg_dir=\"$(cygpath -u \"$pkg_dir\")\"; fi"
    ));
}

#[test]
fn given_cross_config_when_read_then_each_emulated_target_has_a_table() {
    let cross = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../.github/cross.toml"
    ))
    .unwrap_or_default();
    let text = workflow();
    for target in text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- "))
        .filter(|target| target.ends_with("-linux-gnu") || target.ends_with("-gnueabihf"))
    {
        assert!(cross.contains(&format!("[target.{target}]")), "{target}");
    }
    for slow in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let table = cross
            .split_once(&format!("[target.{slow}]\n"))
            .map_or("", |(_, t)| t);
        assert!(
            table
                .lines()
                .next()
                .unwrap_or("")
                .contains("runner = \"native\""),
            "{slow}"
        );
    }
}
