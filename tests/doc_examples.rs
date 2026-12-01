//! Executable README and guide page examples and checks for the public function index.

#[cfg(test)]
mod common;

#[test]
fn readme_block_1_count_spanning_trees() -> Result<(), ricemath_graph_invariants::Error> {
    use ricemath_graph_invariants::{Graph, diameter, spanning_tree_count};
    // Construct an unweighted path from vertex pairs.
    let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3]])?;
    let trees = spanning_tree_count(&graph)?;
    assert_eq!(trees, 1);
    let longest_distance = diameter(&graph)?;
    assert_eq!(longest_distance, 3); // Distances count edges.
    assert_eq!(graph.order(), 4);
    assert_eq!(graph.size(), 3);
    Ok(())
}

#[test]
fn readme_covers_root_functions_and_runs_each_rust_block() {
    // Given the crate root, when reading the README, then every free function has an index row.
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    let mut functions = 0;
    for export in root.split("pub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        let (_, names) = statement.split_once("::").unwrap_or_default();
        for name in names.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if name.chars().next().is_some_and(|c| c.is_ascii_lowercase()) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
                functions += 1;
            }
        }
    }
    assert_eq!(functions, 27);
    // Given the landing page, when scanning headings, then the requested sections stay in order.
    let headings = [
        "## What you can compute",
        "## Install and count spanning trees",
        "## Find a function",
        "## Handle errors and choose a float type",
        "## Accuracy and validation",
        "## Citations and licence",
    ];
    let mut rest = readme;
    for heading in headings {
        assert!(rest.contains(heading), "missing section {heading}");
        let (_, tail) = rest.split_once(heading).unwrap_or_default();
        rest = tail;
    }
    // Given a README or guide Rust block, when it changes, then its complete body must still appear in a test.
    let test_source = include_str!("doc_examples.rs");
    let normalize = |text: &str| text.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    let tests = normalize(test_source);
    for page in [
        readme,
        include_str!("../docs/guide/compute-characteristic-polynomials.md"),
        include_str!("../docs/guide/compute-chromatic-and-tutte-polynomials.md"),
        include_str!("../docs/guide/compute-graph-spectra.md"),
        include_str!("../docs/guide/count-matchings-independent-sets-and-cliques.md"),
        include_str!("../docs/guide/count-spanning-trees.md"),
    ] {
        let mut blocks = 0;
        for block in page.split("```rust\n").skip(1) {
            let body = block.split("```").next().unwrap_or_default();
            assert!(tests.contains(&normalize(body.trim())));
            blocks += 1;
        }
        assert_eq!(blocks, 1);
    }
}
