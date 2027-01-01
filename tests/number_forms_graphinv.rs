//! Number-form coverage of the discrete graph API and its native floating-point spectra.

#[cfg(test)]
mod common;

use std::path::Path;
use std::process::Command;

#[test]
fn graph_number_form_lists_are_complete_and_explain_missing_forms() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() || !root.join("tools").is_dir() {
        eprintln!("SKIP: number-form lists and tools are absent from the crate package");
        return;
    }
    for module in [
        "charpoly",
        "chromatic",
        "families",
        "independence",
        "matching",
        "metric",
        "spectrum",
        "trees",
        "tutte",
    ] {
        let text =
            std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        let mut rows = 0;
        for line in text.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {line}");
            assert!(!cells.contains(&"?"), "{module}: {line}");
            assert!(cells[6].is_empty(), "discrete inputs have no real formula");
            assert!(!cells[8].is_empty(), "{module}: missing reason");
            if module == "spectrum" {
                assert_eq!(cells[2], "native");
                assert!(cells[8].contains("no real parameter"), "{line}");
            } else {
                assert!(cells[1..6].iter().all(|cell| *cell == "-"), "{line}");
                assert!(cells[8].contains("no real number"), "{line}");
            }
            rows += 1;
        }
        assert!(rows > 0, "{module}: empty list");
    }
    let output = Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
