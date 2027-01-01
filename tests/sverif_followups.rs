//! Verification follow-ups retain proof or a concrete reason for every open finding.
#[cfg(test)]
mod common;

#[test]
fn each_open_finding_has_a_disposition() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/sverif").is_dir() {
        println!("SKIP follow-ups: docs/sverif is absent from this package");
        return;
    }
    let text = std::fs::read_to_string(root.join("docs/sverif/followups.md")).unwrap();
    for id in ["R4-1", "R4-2", "R4-3", "R4-4", "R4-5", "R4-6"] {
        let marker = format!("## SVERIF-FIX-{id}");
        let section = text
            .split(&marker)
            .nth(1)
            .unwrap_or_else(|| panic!("missing {id}"));
        let section = section.split("\n## ").next().unwrap();
        assert!(
            section.contains("repaired") || section.contains("cannot be closed"),
            "{id}: missing disposition"
        );
        assert!(
            section.contains("Proof:") || section.contains("Reason:"),
            "{id}: missing evidence"
        );
    }
}
