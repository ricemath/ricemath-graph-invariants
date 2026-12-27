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
    // Only the build job `wheels` counts here; the jobs `sdist` and `freethreaded` come after it.
    let wheels = wheels
        .split_once("\n  # The source package serves")
        .unwrap()
        .0;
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

#[test]
fn given_copied_workflows_when_compared_then_only_permitted_parts_differ() {
    for name in ["release-ci.yml", "wheels.yml", "c-release.yml"] {
        let mut expected = read(&format!("docs/sources/ci-template/{name}"))
            .replace("ricemath-roots", "ricemath-graph-invariants")
            .replace("ricemath_roots_capi", "ricemath_graph_invariants_capi")
            .replace("ricemath_roots.h", "ricemath_graphinv.h")
            .replace("pyrmathroots", "pyrmathgraphinvariants")
            .replace("  LIB_REPLAY_EXAMPLE: catalog_results\n", "");
        let mut actual = read(&format!(".github/workflows/{name}"));
        if name == "wheels.yml" {
            // The jobs `sdist` and `freethreaded` are new; the pilot template has neither.
            let start = actual.find("  # The source package serves").unwrap();
            let end = actual.find("  publish:\n").unwrap();
            actual.replace_range(start..end, "");
            // The ctypes library setup and graph replay replace the pilot's catalog replay.
            expected = expected.replace(
                r#"          "$py/python" -m pip install "maturin>=1.7,<2" pytest
"#,
                r#"          "$py/python" -m pip install "maturin>=1.7,<2" pytest
          cargo build --release --locked -p "$LIB_CAPI_PACKAGE"
          mkdir -p "python/$LIB_PYTHON_PACKAGE/_lib"
          bash tools/python/stage_licences.sh
          cp target/release/lib*_capi.so "python/$LIB_PYTHON_PACKAGE/_lib/"
          bash tools/python/stage_licences.sh
"#,
            );
            expected = expected.replace(
                r#"          cd python
          python -m maturin build --release --locked --out ../wheelhouse
"#,
                r#"          cd python
          python -m maturin build --release --locked --out ../wheelhouse
          cd ..
          python -I tools/python/check_wheel_licences.py wheelhouse
"#,
            );
            expected = expected.replace(
                r#"          cargo build --locked --release -p "$LIB_CAPI_PACKAGE" --features catalog --target-dir target/catalog
          cargo run --locked --quiet -p "$LIB_WASM_PACKAGE" --features catalog --example "$LIB_REPLAY_EXAMPLE" > catalog_results.tsv
          lib=$(find target/catalog/release -maxdepth 1 -name 'lib*.so' | head -n 1)
          mkdir -p wheel-run && cd wheel-run
          "$py/python" /w/python/tests/wheel_replay.py /w ../catalog_results.tsv "../$lib"
"#,
                r#"          mkdir -p target/python
          cargo run --locked --quiet -p "$LIB_WASM_PACKAGE" --example fixture_results > target/python/fixture_results.tsv
          cd target
          RICEMATH_GRAPH_INVARIANTS_RESULTS="$PWD/python/fixture_results.tsv" "$py/python" -m pytest -q -p no:cacheprovider --rootdir . ../python/tests/test_replay.py
"#,
            );
            expected = expected.replace(
                r#"          python -m pip install "maturin>=1.7,<2" pytest
"#,
                r#"          python -m pip install "maturin>=1.7,<2" pytest
          cargo build --release --locked -p "$LIB_CAPI_PACKAGE"
          mkdir -p "python/$LIB_PYTHON_PACKAGE/_lib"
          bash tools/python/stage_licences.sh
          if [ "$RUNNER_OS" = Windows ]; then
            cp target/release/*_capi.dll "python/$LIB_PYTHON_PACKAGE/_lib/"
          else
            cp target/release/lib*_capi.dylib "python/$LIB_PYTHON_PACKAGE/_lib/"
          fi
"#,
            );
            expected = expected.replace(
                r#"          cargo build --locked --release -p "$LIB_CAPI_PACKAGE" --features catalog --target-dir target/catalog
          cargo run --locked --quiet -p "$LIB_WASM_PACKAGE" --features catalog --example "$LIB_REPLAY_EXAMPLE" > catalog_results.tsv
          lib=$(find target/catalog/release -maxdepth 1 \( -name 'lib*.so' -o -name 'lib*.dylib' -o -name '*.dll' \) | head -n 1)
          mkdir -p wheel-run && cd wheel-run
          python "$GITHUB_WORKSPACE/python/tests/wheel_replay.py" "$GITHUB_WORKSPACE" ../catalog_results.tsv "../$lib"
"#,
                r#"          mkdir -p target/python
          cargo run --locked --quiet -p "$LIB_WASM_PACKAGE" --example fixture_results > target/python/fixture_results.tsv
          cd target
          RICEMATH_GRAPH_INVARIANTS_RESULTS="$PWD/python/fixture_results.tsv" python -m pytest -q -p no:cacheprovider --rootdir . ../python/tests/test_replay.py

"#,
            );
            assert_eq!(
                actual.split_once("\n  publish:\n").unwrap().0,
                expected.split_once("\n  publish:\n").unwrap().0,
                "{name}: template changed outside the permitted wheel replay"
            );
        } else if name == "c-release.yml" {
            // The C archives add Windows on ARM64 and level builds; only these template lines change.
            let changed = [
                "if [[ \"$TARGET\" != x86_64-apple-darwin ]]; then",
                "$vs = & $vswhere",
                "& cmd.exe /c",
                "if ($LASTEXITCODE -ne 0)",
                "name: c-archive-",
                "for target in ",
                "test \"${#archives[@]}\"",
                "gh release view",
            ];
            let mut rest = actual.lines();
            for line in expected.lines() {
                if changed
                    .iter()
                    .any(|mark| line.trim_start().starts_with(mark))
                {
                    continue;
                }
                assert!(
                    rest.any(|candidate| candidate == line),
                    "{name}: template line changed or moved: {line}"
                );
            }
        } else {
            assert_eq!(actual, expected, "{name}: template changed outside env");
        }
    }
}

#[test]
fn given_wheel_publish_when_compared_then_the_existing_job_is_preserved() {
    let wheels = read(".github/workflows/wheels.yml");
    let publish = wheels.split_once("\n  publish:\n").unwrap().1;
    let expected = r#"    name: publish to PyPI
    needs: wheels
    runs-on: ubuntu-24.04
    if: startsWith(github.ref, 'refs/tags/py-v')
    environment:
      name: pypi
      url: https://pypi.org/p/pyrmathgraphinvariants
    permissions:
      id-token: write
      contents: read
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          pattern: wheels-*
          merge-multiple: true
          path: dist
      - name: version check
        shell: bash
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(sed -n 's/^version = "\(.*\)"$/\1/p' python/pyproject.toml)
          if [ "$version" != "${TAG#py-v}" ]; then
            echo "python/pyproject.toml version '$version' differs from tag '$TAG'" >&2
            exit 1
          fi
      - name: check the file names in dist
        shell: bash
        run: |
          ls dist
          for file in dist/*; do
            case "$(basename "$file")" in
              pyrmathgraphinvariants-*) ;;
              *) echo "unexpected file in dist: $file" >&2; exit 1 ;;
            esac
          done
      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3
        with:
          packages-dir: dist
"#;
    assert_eq!(publish, expected);
}

#[test]
fn given_extra_jobs_when_read_then_artifacts_start_with_extra_and_publish_takes_wheels_only() {
    let wheels = read(".github/workflows/wheels.yml");
    for job in ["\n  sdist:\n", "\n  freethreaded:\n"] {
        assert!(wheels.contains(job), "{job}");
    }
    assert!(wheels.contains("name: extra-sdist"));
    assert!(wheels.contains("name: extra-freethreaded-${{ matrix.python }}-${{ matrix.os }}"));
    let publish = wheels.split_once("\n  publish:\n").unwrap().1;
    assert!(publish.contains("pattern: wheels-*"));
    assert!(!publish.contains("extra-"));
    let sdist = wheels.split_once("\n  sdist:\n").unwrap().1;
    let sdist = sdist.split_once("\n  freethreaded:\n").unwrap().0;
    assert!(!sdist.contains("_lib"), "the sdist job builds no C library");
    assert!(!sdist.contains("-p \"$LIB_CAPI_PACKAGE\""));
}
