//! Given a Linux build, when the shared library is linked into a program by its full path,
//! then the library has the SONAME lib<name>.so and the program keeps only that short name.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_graph_invariants_capi.so";

/// The shared library that this build wrote: target/<profile>/ when cargo puts it there, else the
/// newest copy in target/<profile>/build/<package>/<hash>/out/, where cargo keeps the cdylib.
fn shared_library() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    // The test binary lives in target/<profile>/deps/ (or below it).
    let Some(profile) = exe.ancestors().find(|dir| {
        dir.parent()
            .is_some_and(|parent| parent.file_name().is_some_and(|name| name == "target"))
            || dir.file_name().is_some_and(|name| name == "target")
    }) else {
        return PathBuf::from(SHORT_NAME);
    };
    let direct = profile.join(SHORT_NAME);
    if direct.exists() {
        return direct;
    }
    let mut found: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    let build = profile.join("debug").join("build").join("ricemath-graph-invariants-capi");
    for entry in std::fs::read_dir(&build).into_iter().flatten().flatten() {
        let candidate = entry.path().join("out").join(SHORT_NAME);
        if let Ok(time) = std::fs::metadata(&candidate).and_then(|m| m.modified()) {
            found.push((time, candidate));
        }
    }
    found.sort();
    found.pop().map_or(direct, |(_, path)| path)
}

/// The output of `readelf -d` for a file.
fn readelf_dynamic(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .unwrap_or_else(|e| panic!("readelf could not run: {e}"));
    assert!(out.status.success(), "readelf -d failed for {}", path.display());
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The names in the NEEDED entries of `readelf -d` output.
fn needed(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| line.split("Shared library: [").nth(1))
        .filter_map(|rest| rest.split(']').next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn given_linux_build_when_read_then_soname_is_short_name() {
    let lib = shared_library();
    assert!(lib.exists(), "shared library not found at {}", lib.display());
    let dynamic = readelf_dynamic(&lib);
    let expected = format!("Library soname: [{SHORT_NAME}]");
    assert!(
        dynamic.contains(&expected),
        "missing `{expected}` in readelf output:\n{dynamic}"
    );
}

#[test]
fn given_program_linked_by_full_path_when_read_then_needed_is_short_name_only() {
    let lib = shared_library();
    assert!(lib.exists(), "shared library not found at {}", lib.display());
    let dir = std::env::temp_dir().join(format!("graphinv-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("cannot create folder: {e}"));
    let source = dir.join("main.c");
    std::fs::write(&source, "int main(void) { return 0; }\n")
        .unwrap_or_else(|e| panic!("cannot write source: {e}"));
    let program = dir.join("linked");
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg(&source)
        .arg(&lib)
        .arg("-Wl,--no-as-needed")
        .arg("-o")
        .arg(&program)
        .status()
        .unwrap_or_else(|e| panic!("cc could not run: {e}"));
    assert!(status.success(), "linking with the full path failed");
    let dynamic = readelf_dynamic(&program);
    let names = needed(&dynamic);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        names.iter().any(|n| n == SHORT_NAME),
        "NEEDED list lacks {SHORT_NAME}: {names:?}"
    );
    assert!(
        names.iter().all(|n| !n.contains('/')),
        "NEEDED list has a path: {names:?}"
    );
}
