//! Given the C release files, when checked offline, then archive and release guards hold.
// The root fixture helpers resolve fixtures relative to their crate, not capi.

const GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

fn workflow() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../.github/workflows/c-release.yml"
    ))
    .unwrap_or_default()
}

// Check the deliberately fixed YAML layout without an extra parser dependency.
fn valid(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let pins: Vec<_> = text
        .lines()
        .filter_map(|line| line.trim().trim_start_matches("- ").strip_prefix("uses: "))
        .collect();
    let header = release.split("    steps:\n").next().unwrap_or_default();
    build.contains("    tags: ['v*', 'c-v*']\n")
        && build.contains("  workflow_dispatch:\n")
        && build.contains("permissions:\n  contents: read\n")
        && build.contains("      fail-fast: false\n")
        && TARGETS.iter().all(|target| build.contains(target))
        && pins.len() == 8
        && pins.iter().all(|action| {
            let sha = action
                .split_once('@')
                .and_then(|(_, tail)| tail.split_whitespace().next())
                .unwrap_or_default();
            sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
        && header.lines().any(|line| line == GUARD)
        && header
            .lines()
            .filter(|line| line.trim().starts_with("if:"))
            .count()
            == 1
        && header.contains("    needs: build\n")
        && header.contains("      contents: write\n")
        && !build.contains("gh release")
        && release.contains("sha256sum *.tar.gz *.zip > SHA256SUMS.txt")
        && release.contains("sha256sum -c SHA256SUMS.txt")
        && release.contains("gh release view")
        && release.contains("gh release create")
        && release.contains("gh release upload")
}

#[test]
fn given_workflow_when_checked_then_all_platforms_and_tag_guards_hold() {
    assert!(valid(&workflow()), "C release workflow contract failed");
}

#[test]
fn given_unsafe_mutations_when_checked_then_they_are_rejected() {
    let original = workflow();
    assert!(valid(&original));
    for replacement in [
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "    if: true",
        "",
    ] {
        assert!(!valid(&original.replace(GUARD, replacement)));
    }
    for action in original
        .lines()
        .filter_map(|line| line.trim().trim_start_matches("- ").strip_prefix("uses: "))
    {
        let name = action.split('@').next().unwrap_or_default();
        assert!(!valid(&original.replace(action, &format!("{name}@v1"))));
    }
    for target in TARGETS {
        assert!(!valid(&original.replace(target, "missing-target")));
    }
}

// Every `$LIB_...` or `${LIB_...}` name used by a step must be set in the top-level `env:` block.
fn undefined_lib_names(text: &str) -> Vec<String> {
    let env = text
        .split_once("\nenv:\n")
        .and_then(|(_, rest)| rest.split_once("\nconcurrency:"))
        .map(|(block, _)| block)
        .unwrap_or_default();
    let defined: Vec<&str> = env
        .lines()
        .filter_map(|line| line.trim().split_once(':').map(|(name, _)| name))
        .collect();
    let mut missing = Vec::new();
    for (index, _) in text.match_indices("LIB_") {
        let before = &text[..index];
        if !(before.ends_with('$') || before.ends_with("${")) {
            continue;
        }
        let name: String = text[index..]
            .chars()
            .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '_')
            .collect();
        if !defined.contains(&name.as_str()) && !missing.contains(&name) {
            missing.push(name);
        }
    }
    missing
}

#[test]
fn given_workflow_when_read_then_every_lib_name_used_is_defined_in_env() {
    let text = workflow();
    assert!(text.contains("\nenv:\n"), "workflow has no env block");
    let missing = undefined_lib_names(&text);
    assert!(missing.is_empty(), "undefined LIB_ names: {missing:?}");
}

#[test]
fn given_undefined_lib_name_when_checked_then_it_is_reported() {
    let text = workflow().replace("  LIB_HEADER: ricemath_graphinv.h\n", "");
    assert_eq!(undefined_lib_names(&text), vec!["LIB_HEADER".to_string()]);
}

#[test]
fn given_document_when_read_then_archive_names_and_verification_are_present() {
    let page = include_str!("../../docs/c-api.md");
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-graph-invariants/releases",
        "ricemath-graph-invariants-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
        ".tar.gz",
        ".zip",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(page.contains(required), "missing {required}");
    }
}

#[test]
fn given_four_or_six_pinned_uses_when_checked_then_they_are_rejected() {
    let original = workflow();
    let lines: Vec<_> = original.lines().collect();
    let uses_line = lines
        .iter()
        .position(|line| line.trim().trim_start_matches("- ").starts_with("uses: "))
        .unwrap();
    let four = lines
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != uses_line)
        .map(|(_, line)| *line)
        .collect::<Vec<_>>()
        .join("\n");
    let six = format!("{original}\n{}\n", lines[uses_line]);
    assert!(!valid(&four), "four pinned uses lines must fail");
    assert!(!valid(&six), "six pinned uses lines must fail");
}

#[test]
fn given_workflow_when_read_then_ten_entries_levels_flags_and_count_hold() {
    let text = workflow();
    let build = text.split("\n  release:\n").next().unwrap_or_default();
    assert_eq!(build.matches("          - target: ").count(), 10);
    assert_eq!(build.matches("            level: baseline\n").count(), 6);
    assert_eq!(build.matches("            level: x86-64-v3\n").count(), 2);
    assert_eq!(build.matches("            level: x86-64-v4\n").count(), 2);
    assert!(build.contains("os: windows-11-arm"));
    assert!(build.contains("-C target-cpu=${cpu} -C target-feature=-fma"));
    assert!(!build.contains("target-cpu=native"));
    assert!(build.contains("-arch=$arch -host_arch=$arch"));
    assert!(build.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(build.contains("RICEMATH_GRAPH_INVARIANTS_LIB"));
    assert!(build.contains("built and not run"));
    assert!(text.contains("test \"${#archives[@]}\" -eq 10"));
}

#[test]
fn given_document_when_read_then_archive_table_lists_normal_archive_first() {
    let page = include_str!("../../docs/c-api.md");
    let normal = page.find("| Normal |").expect("normal row");
    for level in ["x86-64-v3", "x86-64-v4"] {
        let row = page.find(&format!("| `{level}`")).expect("level row");
        assert!(normal < row);
    }
    assert!(page.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}
