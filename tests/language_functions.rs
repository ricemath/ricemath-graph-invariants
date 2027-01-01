//! Regression checks for language parity and C export diagnostics.

#[cfg(test)]
mod common;

use std::process::Command;

fn python_check(body: &str) {
    if !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/check_language_functions.py")
        .is_file()
    {
        assert!(
            !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("PLAN.md")
                .is_file(),
            "repository checkout is missing tools/check_language_functions.py"
        );
        eprintln!("SKIP: repository checker is outside the published Rust package");
        return;
    }
    let script = format!(
        "import runpy\nfrom pathlib import Path\nfrom tempfile import TemporaryDirectory\nfrom unittest.mock import AsyncMock, patch\ng = runpy.run_path('tools/check_language_functions.py')\n{body}"
    );
    let output = Command::new("python3")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-I", "-c", &script])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn removed_function_names_language_and_function() {
    // Given a lost function, when checked, then the diagnostic names both it and its language.
    python_check(
        r"lost = g['absent'](['triangle_count'], {'go': set()})
assert g['check'](lost, [], set()) == ['go: triangle_count is absent']
assert g['self_test'](['triangle_count'], {'go': {'trianglecount'}}) == []
assert g['self_test'](['triangle_count'], {'go': set()}) == ['self-test: go: no function was found']
",
    );
}

#[test]
fn implemented_gap_fails_until_removed_and_gaps_only_shrink() {
    // Given a completed gap, when checked, then the old entry fails until --write removes it.
    python_check(
        r"with TemporaryDirectory() as directory:
    path = Path(directory) / 'gaps.txt'
    lost = {('go', 'triangle_count'), ('ada', 'radius')}
    g['write_gaps'](path, lost, [])
    assert g['read_gaps'](path) == lost
    remaining = {('ada', 'radius')}
    assert g['check'](remaining, [], g['read_gaps'](path)) == ['go: triangle_count is there: run --write']
    g['write_gaps'](path, remaining, [])
    assert g['check'](remaining, [], g['read_gaps'](path)) == []
    g['write_gaps'](path, lost, [])
    assert g['read_gaps'](path) == remaining
    assert g['check'](lost, [], g['read_gaps'](path)) == ['go: triangle_count is absent']
",
    );
}

#[test]
fn exports_reject_missing_and_undeclared_symbols() {
    // Given header and export differences, when compared, then both directions are reported.
    python_check(
        r"with TemporaryDirectory() as directory:
    root = Path(directory)
    include = root / 'capi' / 'include'
    include.mkdir(parents=True)
    (include / 'ricemath_graphinv.h').write_text('int rm_graphinv_radius(void);\nint rm_graphinv_girth(void);\n')
    symbols = 'rm_graphinv_radius T 0 1\nrm_graphinv_hidden T 1 1\nother T 2 1\n'
    with patch.dict(g['exports'].__globals__, export_symbols=AsyncMock(return_value=symbols)):
        assert g['exports'](root, 'library.so') == ['rm_graphinv_girth is in the header and not in the library', 'rm_graphinv_hidden is in the library and not in the header']
    symbols = 'rm_graphinv_radius T 0 1\nrm_graphinv_girth T 1 1\n'
    with patch.dict(g['exports'].__globals__, export_symbols=AsyncMock(return_value=symbols)):
        assert g['exports'](root, 'library.so') == []
",
    );
}

#[test]
fn header_names_spellings_and_exception_rules() {
    python_check(
        r"with TemporaryDirectory() as directory:
    root = Path(directory)
    include = root / 'capi' / 'include'
    include.mkdir(parents=True)
    (include / 'ricemath_graphinv.h').write_text('// rm_graphinv_fake(void)\nint rm_graphinv_radius(void);\nint rm_graphinv_girth(void);\nint rm_graphinv_error_kind(void);\n')
    assert g['functions'](root) == ['girth', 'radius']
    page = root / g['TABLE']
    page.parent.mkdir()
    page.write_text('| language | function | reason |\n| go | *_u | the name is RadiusMeasured |\n| go | radius |\n| unknown | radius | unsupported language |\n')
    assert g['exceptions'](root) == [('go', '*_u', 'the name is RadiusMeasured')]
assert 'radiussingle' in g['spellings']('radius_f32')
assert 'radiusf32u' in g['spellings']('radius_f32_u')
lost = {('go', 'radius_u')}
assert g['check'](lost, [('go', '*_u', 'the name is RadiusMeasured')], set()) == []
assert 'this is no reason' in g['check'](lost, [('go', '*_u', 'later')], set())[0]
assert 'not necessary' in g['check'](set(), [('go', '*_u', 'the name is RadiusMeasured')], set())[0]
",
    );
}

#[test]
fn source_scan_excludes_tests_and_tracks_vb_assembly() {
    python_check(
        r"with TemporaryDirectory() as directory:
    root = Path(directory)
    (root / 'go' / 'tests').mkdir(parents=True)
    (root / 'go' / 'main.go').write_text('func Radius() {}')
    (root / 'go' / 'main_test.go').write_text('func Girth() {}')
    (root / 'go' / 'tests' / 'extra.go').write_text('func Diameter() {}')
    found = g['names'](root, 'go')
    assert 'radius' in found
    assert not {'girth', 'diameter'} & found
    (root / 'csharp').mkdir()
    source = root / 'csharp' / 'Binding.cs'
    source.write_text('public int Radius() {}')
    assert 'radius' in g['names'](root, 'vb')
    source.write_text('')
    assert 'radius' not in g['names'](root, 'vb')
",
    );
}

#[test]
fn export_command_failure_cannot_pass_as_empty_symbols() {
    python_check(
        r"import asyncio
from types import SimpleNamespace
process = SimpleNamespace(returncode=1, communicate=AsyncMock(return_value=(b'', b'nm failed')))
with patch('asyncio.create_subprocess_exec', return_value=process):
    try:
        asyncio.run(g['export_symbols']('library.so'))
    except RuntimeError as error:
        assert str(error) == 'nm failed'
    else:
        raise AssertionError('failed nm command passed')
",
    );
}
