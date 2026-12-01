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
    // Given a Rust block, when it changes, then its complete body must still appear in a test.
    let test_source = include_str!("doc_examples.rs");
    let normalize = |text: &str| text.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    let tests = normalize(test_source);
    let mut blocks = 0;
    for block in readme.split("```rust\n").skip(1) {
        let body = block.split("```").next().unwrap_or_default();
        assert!(tests.contains(&normalize(body.trim())));
        blocks += 1;
    }
    assert_eq!(blocks, 1);
}

#[test]
fn compute_graph_spectra_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_graph_invariants::{
        Graph, adjacency_spectrum, laplacian_spectrum, normalized_laplacian_spectrum,
        signless_laplacian_spectrum,
    };
    use std::io::Write;
    // Input: the path on 3 vertices, labeled 0 to 2.
    let graph = Graph::from_edges(3, &[[0, 1], [1, 2]])?;
    let mut values = [0.0_f64; 3];
    let count = adjacency_spectrum(&graph, &mut values)?;
    writeln!(std::io::stdout(), "adjacency: {values:?}")?; // -sqrt(2), 0, sqrt(2)
    assert_eq!(count, 3);
    assert!((values.iter().map(|v| v * v).sum::<f64>() - 4.0).abs() < 1e-12);
    laplacian_spectrum(&graph, &mut values)?;
    writeln!(std::io::stdout(), "Laplacian: {values:?}")?; // 0, 1, 3
    assert!((values.iter().sum::<f64>() - 4.0).abs() < 1e-12);
    signless_laplacian_spectrum(&graph, &mut values)?;
    writeln!(std::io::stdout(), "signless Laplacian: {values:?}")?; // 0, 1, 3
    assert!((values.iter().sum::<f64>() - 4.0).abs() < 1e-12);
    normalized_laplacian_spectrum(&graph, &mut values)?;
    writeln!(std::io::stdout(), "normalized Laplacian: {values:?}")?; // 0, 1, 2
    assert!((values.iter().sum::<f64>() - 3.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn count_spanning_trees_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_graph_invariants::{Graph, spanning_tree_count};
    use std::io::Write;
    // Input: the complete graph on 4 vertices, as an edge list.
    let graph = Graph::from_edges(4, &[[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]])?;
    let trees = spanning_tree_count(&graph)?;
    writeln!(std::io::stdout(), "spanning trees: {trees}")?; // 16
    assert_eq!(trees, 16);
    // A disconnected graph has no spanning tree.
    assert_eq!(spanning_tree_count(&Graph::empty(2)?)?, 0);
    Ok(())
}

#[test]
fn compute_characteristic_polynomials_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_graph_invariants::{
        Graph, characteristic_polynomial, laplacian_characteristic_polynomial,
    };
    use std::io::Write;
    // Input: a triangle.
    let graph = Graph::from_edges(3, &[[0, 1], [1, 2], [2, 0]])?;
    let adjacency = characteristic_polynomial(&graph)?;
    writeln!(std::io::stdout(), "A: {:?}", adjacency.coefficients())?;
    assert_eq!(adjacency.coefficients(), &[-2, -3, 0, 1]); // x^3 - 3x - 2
    let laplacian = laplacian_characteristic_polynomial(&graph)?;
    writeln!(std::io::stdout(), "L: {:?}", laplacian.coefficients())?;
    assert_eq!(laplacian.coefficients(), &[0, 9, -6, 1]); // x^3 - 6x^2 + 9x
    assert_eq!(adjacency.evaluate(2)?, 0); // 2 is an adjacency eigenvalue
    Ok(())
}

#[test]
fn compute_chromatic_and_tutte_polynomials_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_graph_invariants::{
        Graph, chromatic_number, chromatic_polynomial, tutte_polynomial,
    };
    use std::io::Write;
    // Input: a cycle on 4 vertices.
    let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
    let chromatic = chromatic_polynomial(&graph);
    writeln!(std::io::stdout(), "P(k): {:?}", chromatic.coefficients())?;
    assert_eq!(chromatic.coefficients(), &[0, -3, 6, -4, 1]);
    let colourings = chromatic.evaluate(3)?; // 3 colours
    let minimum = chromatic_number(&graph);
    writeln!(
        std::io::stdout(),
        "colourings: {colourings}, minimum: {minimum}"
    )?;
    assert_eq!((colourings, minimum), (18, 2));
    let tutte = tutte_polynomial(&graph)?; // x^3 + x^2 + x + y
    let trees = tutte.evaluate(1, 1)?;
    writeln!(std::io::stdout(), "T(1, 1): {trees}")?;
    assert_eq!(trees, 4);
    assert_eq!((tutte.coefficient(3, 0), tutte.coefficient(0, 1)), (1, 1));
    Ok(())
}

#[test]
fn count_matchings_independent_sets_and_cliques_block_1() -> Result<(), Box<dyn core::error::Error>>
{
    use ricemath_graph_invariants::{
        Graph, clique_number, clique_polynomial, independence_number, independence_polynomial,
        matching_polynomial, perfect_matching_count,
    };
    use std::io::Write;
    // Input: a cycle on 4 vertices.
    let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
    let matching = matching_polynomial(&graph); // x^4 - 4x^2 + 2
    let perfect = perfect_matching_count(&graph);
    writeln!(std::io::stdout(), "matching: {:?}", matching.coefficients())?;
    writeln!(std::io::stdout(), "perfect matchings: {perfect}")?;
    assert_eq!(matching.coefficients(), &[2, 0, -4, 0, 1]);
    assert_eq!(perfect, 2);
    let independent = independence_polynomial(&graph); // 1 + 4x + 2x^2
    let cliques = clique_polynomial(&graph); // 1 + 4x + 4x^2
    writeln!(
        std::io::stdout(),
        "independent: {:?}",
        independent.coefficients()
    )?;
    writeln!(std::io::stdout(), "cliques: {:?}", cliques.coefficients())?;
    assert_eq!(independent.coefficients(), &[1, 4, 2]);
    assert_eq!(cliques.coefficients(), &[1, 4, 4]);
    let largest = (independence_number(&graph), clique_number(&graph));
    writeln!(std::io::stdout(), "largest sizes: {largest:?}")?;
    assert_eq!(largest, (2, 2));
    Ok(())
}

#[test]
fn guide_rust_blocks_match_their_tests() {
    // Given a guide page, when its Rust block changes, then a test must hold the same body.
    let normalize = |text: &str| text.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    let tests = normalize(include_str!("doc_examples.rs"));
    for page in [
        include_str!("../docs/guide/compute-graph-spectra.md"),
        include_str!("../docs/guide/count-spanning-trees.md"),
        include_str!("../docs/guide/compute-characteristic-polynomials.md"),
        include_str!("../docs/guide/compute-chromatic-and-tutte-polynomials.md"),
        include_str!("../docs/guide/count-matchings-independent-sets-and-cliques.md"),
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
