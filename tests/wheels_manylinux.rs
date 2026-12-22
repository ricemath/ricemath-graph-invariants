//! Given local platform workflows, when checked, then template platforms and graph replay remain.

#[cfg(test)]
mod common;

use std::path::Path;

fn read(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

#[test]
fn given_workflows_when_checked_then_actions_are_local_and_pinned() {
    for entry in
        std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows")).unwrap()
    {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "yml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for retired in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
            assert!(!text.contains(retired), "{}: {retired}", path.display());
        }
        for action in text
            .lines()
            .filter_map(|line| line.trim().trim_start_matches("- ").strip_prefix("uses: "))
        {
            assert!(!action.contains("/.github/workflows/"), "{action}");
            let (_, tail) = action.split_once('@').unwrap();
            let sha = tail.split_whitespace().next().unwrap();
            assert_eq!(sha.len(), 40, "{action}");
            assert!(sha.bytes().all(|byte| byte.is_ascii_hexdigit()), "{action}");
        }
    }
}

#[test]
fn given_templates_when_copied_then_platforms_and_library_values_are_present() {
    for name in ["release-ci.yml", "wheels.yml", "c-release.yml"] {
        let source = read(&format!("docs/sources/ci-template/{name}"));
        let workflow = read(&format!(".github/workflows/{name}"));
        assert!(source.contains("ricemath-roots"));
        assert!(workflow.contains("LIB_CAPI_PACKAGE: ricemath-graph-invariants-capi"));
        assert!(workflow.contains("GIT_CONFIG_KEY_1: core.eol"));
        assert!(!workflow.contains("ricemath-roots"));
        assert!(!workflow.contains("pyrmathroots"));
        for line in source.lines().filter(|line| {
            line.contains("os:") || line.contains("runner: [") || line.starts_with("          - ")
        }) {
            assert!(workflow.contains(line), "{name}: missing {line}");
        }
    }
    let release = read(".github/workflows/release-ci.yml");
    for required in [
        "  native:",
        "  musl:",
        "  emulated:",
        "tags: ['v*']",
        "  workflow_dispatch:",
    ] {
        assert!(release.contains(required), "{required}");
    }
    let wheels = read(".github/workflows/wheels.yml");
    for required in [
        "environment:\n      name: pypi",
        "https://pypi.org/p/pyrmathgraphinvariants",
        "pyrmathgraphinvariants-*) ;;",
    ] {
        assert!(wheels.contains(required), "{required}");
    }
}

#[test]
fn given_wheels_when_replayed_then_graph_fixtures_run_on_both_build_paths() {
    let wheels = read(".github/workflows/wheels.yml");
    assert_eq!(wheels.matches("../python/tests/test_replay.py").count(), 2);
    assert_eq!(
        wheels.matches("RICEMATH_GRAPH_INVARIANTS_RESULTS=").count(),
        2
    );
    assert_eq!(wheels.matches("--example fixture_results").count(), 2);
    for pilot in ["--features catalog", "catalog_results", "wheel_replay.py"] {
        assert!(!wheels.contains(pilot), "{pilot}");
    }
}
