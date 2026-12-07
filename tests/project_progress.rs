//! README progress block: exactly one pair of markers, placed after the first heading, and
//! the block is the supplied text. Given the README, when it is read, then the markers and
//! the block hold; this runs without reading any logfile or board.

use std::fs;

#[test]
fn readme_has_one_progress_block_after_first_heading() {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"))
        .expect("README.md must be readable");
    let start = "<!-- factory-progress:start -->";
    let end = "<!-- factory-progress:end -->";
    assert_eq!(text.matches(start).count(), 1, "one start marker");
    assert_eq!(text.matches(end).count(), 1, "one end marker");
    let first_heading = text
        .find("\n# ")
        .or_else(|| text.find("# "))
        .expect("heading");
    let s = text.find(start).unwrap();
    let e = text.find(end).unwrap();
    assert!(
        first_heading < s && s < e,
        "block lies after the first heading"
    );
    let block = &text[s..e + end.len()];
    assert!(block.contains("## Factory progress"));
    assert!(block.contains("| 112 | 4 | 0 | 2 |"));
    assert!(block.contains("`GRAPHINV-SVERIF-FIX-R2-3-BOUNDARY-MATRIX`"));
    assert!(block.contains("Commits main..dev-002: 24"));
}
