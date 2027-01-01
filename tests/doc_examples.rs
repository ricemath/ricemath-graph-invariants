//! Executable README and guide page examples and checks for the public function index.

#[cfg(test)]
mod common;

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
                assert!(
                    readme.contains(&format!("- [`{name}`](#{name}): returns ")),
                    "missing {name}"
                );
                functions += 1;
            }
        }
    }
    assert_eq!(functions, 27);
    // Given the landing page, when scanning headings, then the requested sections stay in order.
    let headings = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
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
    // Given the README, then each Rust block is a tested copy: 2 quick starts and 29 examples.
    let mut readme_blocks = 0;
    for block in readme.split("```rust\n").skip(1) {
        let body = block.split("```").next().unwrap_or_default();
        assert!(tests.contains(&normalize(body.trim())));
        readme_blocks += 1;
    }
    assert_eq!(readme_blocks, 31);
    for page in [
        include_str!("../docs/guide/compute-characteristic-polynomials.md"),
        include_str!("../docs/guide/compute-chromatic-and-tutte-polynomials.md"),
        include_str!("../docs/guide/compute-graph-distances-and-cycles.md"),
        include_str!("../docs/guide/compute-graph-spectra.md"),
        include_str!("../docs/guide/count-graph-and-tree-families.md"),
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
    assert_eq!(adjacency.coefficients(), &[-2, -3, 0, 1]); // x^3 - 3x - 2
    let laplacian = laplacian_characteristic_polynomial(&graph)?;
    let both = (adjacency.coefficients(), laplacian.coefficients());
    writeln!(std::io::stdout(), "A and L: {both:?}")?;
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
    assert_eq!(chromatic.coefficients(), &[0, -3, 6, -4, 1]);
    let colourings = chromatic.evaluate(3)?; // 3 colours
    let minimum = chromatic_number(&graph);
    assert_eq!((colourings, minimum), (18, 2));
    let tutte = tutte_polynomial(&graph)?; // x^3 + x^2 + x + y
    let trees = tutte.evaluate(1, 1)?;
    let results = (chromatic.coefficients(), colourings, minimum, trees);
    writeln!(std::io::stdout(), "{results:?}")?;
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
    let counts = (matching.coefficients(), perfect);
    writeln!(std::io::stdout(), "matchings: {counts:?}")?;
    assert_eq!(matching.coefficients(), &[2, 0, -4, 0, 1]);
    assert_eq!(perfect, 2);
    let independent = independence_polynomial(&graph); // 1 + 4x + 2x^2
    let cliques = clique_polynomial(&graph); // 1 + 4x + 4x^2
    let sets = (independent.coefficients(), cliques.coefficients());
    writeln!(std::io::stdout(), "independent, cliques: {sets:?}")?;
    assert_eq!(independent.coefficients(), &[1, 4, 2]);
    assert_eq!(cliques.coefficients(), &[1, 4, 4]);
    let largest = (independence_number(&graph), clique_number(&graph));
    writeln!(std::io::stdout(), "largest sizes: {largest:?}")?;
    assert_eq!(largest, (2, 2));
    Ok(())
}

#[test]
fn count_graph_and_tree_families_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_graph_invariants::{
        connected_labeled_graph_count, labeled_graph_count, labeled_tree_count,
        unlabeled_graph_count, unlabeled_tree_count,
    };
    use std::io::Write;
    // Input: vertex count n = 4.
    let labeled = labeled_graph_count(4)?; // 2^6
    let connected = connected_labeled_graph_count(4)?;
    let trees = labeled_tree_count(5)?; // 5^3
    let unlabeled = unlabeled_graph_count(4)?;
    let unlabeled_trees = unlabeled_tree_count(6)?;
    writeln!(
        std::io::stdout(),
        "{labeled} {connected} {trees} {unlabeled} {unlabeled_trees}"
    )?;
    assert_eq!((labeled, connected, trees), (64, 38, 125));
    assert_eq!((unlabeled, unlabeled_trees), (11, 6));
    // n above the table limit is an error.
    assert!(labeled_graph_count(17).is_err());
    Ok(())
}

#[test]
fn compute_graph_distances_and_cycles_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_graph_invariants::{
        Graph, component_count, diameter, girth, radius, triangle_count, wiener_index,
    };
    use std::io::Write;
    // Input: a cycle on 6 vertices.
    let graph = Graph::cycle(6)?;
    let shape = (
        diameter(&graph)?,
        radius(&graph)?,
        wiener_index(&graph)?,
        girth(&graph)?,
    );
    writeln!(
        std::io::stdout(),
        "diameter, radius, Wiener, girth: {shape:?}"
    )?;
    assert_eq!(shape, (3, 3, 27, 6));
    assert_eq!(component_count(&graph), 1);
    assert_eq!(triangle_count(&Graph::complete(4)?), 4);
    // A path has no cycle, so girth has no value.
    assert!(girth(&Graph::path(4)?).is_err());
    Ok(())
}

#[test]
fn guide_and_readme_links_resolve() {
    // Given README and guide pages, when following relative links, then each target file exists.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    let entries = std::fs::read_dir(root.join("docs/guide")).expect("guide dir");
    let index = include_str!("../docs/guide/index.md");
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        // Given the index, then every guide page is linked from it.
        assert!(
            name == "index.md" || index.contains(&name),
            "index misses {name}"
        );
        pages.push(entry.path());
    }
    let mut checked = 0;
    for page in pages {
        let text = std::fs::read_to_string(&page).expect("read page");
        let dir = page.parent().expect("parent");
        for part in text.split("](").skip(1) {
            let target = part.split(')').next().unwrap_or_default();
            if target.starts_with("http") || target.starts_with('#') {
                continue;
            }
            let file = target.split('#').next().unwrap_or_default();
            assert!(
                dir.join(file).exists(),
                "broken link {target} in {}",
                page.display()
            );
            checked += 1;
        }
    }
    assert!(checked > 20);
}

#[test]
fn worked_examples_page_has_complete_examples_and_results() {
    // Given the worked examples page, when its examples are checked, then each has both language blocks and a result.
    let page = include_str!("../docs/pages/examples.md");
    assert!(page.starts_with("# Worked examples\n"));
    let examples: Vec<_> = page.split("\n## ").skip(1).collect();
    assert!(examples.len() >= 3);
    for example in examples {
        assert!(example.contains("```rust\n"), "missing Rust block");
        assert!(example.contains("```python\n"), "missing Python block");
        assert!(example.contains("```text\n"), "missing printed result");
        let result = example
            .split("```text\n")
            .nth(1)
            .and_then(|block| block.split("```").next())
            .unwrap_or_default()
            .trim();
        assert!(!result.is_empty(), "empty printed result");
        let meaning = example.split("```text").nth(1).unwrap_or_default();
        assert!(
            meaning
                .split("```")
                .nth(1)
                .is_some_and(|tail| !tail.trim().is_empty()),
            "missing meaning"
        );
    }
}

#[test]
fn worked_examples_rust_results_match_the_page() {
    use ricemath_graph_invariants::{
        Graph, adjacency_spectrum, chromatic_number, diameter, spanning_tree_count,
    };

    let outputs = [
        format!(
            "{} spanning trees",
            spanning_tree_count(&Graph::complete(4).unwrap()).unwrap()
        ),
        format!("{} channels", chromatic_number(&Graph::cycle(4).unwrap())),
        format!("{} links", diameter(&Graph::cycle(6).unwrap()).unwrap()),
    ];
    let graph = Graph::path(3).unwrap();
    let mut values = [0.0_f64; 3];
    adjacency_spectrum(&graph, &mut values).unwrap();
    let spectrum = format!("{values:.3?}");
    let page = include_str!("../docs/pages/examples.md");
    let expected: Vec<_> = page
        .split("```text\n")
        .skip(1)
        .map(|block| block.split("```").next().unwrap_or_default().trim())
        .collect();
    assert_eq!(expected.len(), 4);
    for (got, want) in outputs.iter().chain([&spectrum]).zip(expected) {
        assert_eq!(got, want);
    }
}

// ---- README examples: each block is run here and its printed text is compared with the block after it. ----

thread_local! {
    static OUT: core::cell::RefCell<String> = const { core::cell::RefCell::new(String::new()) };
}

/// Gives the `nth` `text` block that follows the line `heading` in README.md.
fn readme_output(heading: &str, nth: usize) -> String {
    let readme = include_str!("../README.md");
    let at = readme.find(heading).expect("heading in README");
    let rest = readme.get(at..).unwrap_or_default();
    let block = rest.split("```text\n").nth(nth + 1).expect("text block");
    block
        .split("```")
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// Takes the text that an example printed.
fn printed() -> String {
    OUT.with(core::cell::RefCell::take).trim().to_owned()
}

/// Compares the printed text with the README block.
fn check_example(heading: &str, nth: usize) {
    let got = printed();
    assert_eq!(got, readme_output(heading, nth), "{heading}");
}

#[test]
fn readme_quick_start_result() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    use ricemath_graph_invariants::{Graph, diameter, spanning_tree_count};
    fn main() -> Result<(), ricemath_graph_invariants::Error> {
        // Construct an unweighted path from vertex pairs.
        let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3]])?;
        let trees = spanning_tree_count(&graph)?;
        let longest_distance = diameter(&graph)?; // Distances count edges.
        println!("{trees} spanning tree, diameter {longest_distance}");
        Ok(())
    }
    main()?;
    check_example("## Quick start", 0);
    Ok(())
}

#[test]
fn readme_quick_start_error() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    use ricemath_graph_invariants::{Graph, diameter};
    fn main() -> Result<(), ricemath_graph_invariants::Error> {
        let graph = Graph::empty(3)?;
        match diameter(&graph) {
            Ok(value) => println!("diameter {value}"),
            Err(error) => println!("error: {error}"),
        }
        Ok(())
    }
    main()?;
    check_example("## Quick start", 1);
    Ok(())
}

#[test]
fn readme_example_graph_empty() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::Graph;
        let graph = Graph::empty(5)?;
        println!("{} vertices, {} edges", graph.order(), graph.size());
        Ok(())
    })()?;
    check_example("### `Graph::empty`", 0);
    Ok(())
}

#[test]
fn readme_example_graph_from_edges() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::Graph;
        let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3]])?;
        println!("{} vertices, {} edges", graph.order(), graph.size());
        println!("degree of vertex 1: {}", graph.degree(1));
        Ok(())
    })()?;
    check_example("### `Graph::from_edges`", 0);
    Ok(())
}

#[test]
fn readme_example_adjacency_spectrum() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, adjacency_spectrum};
        let graph = Graph::from_edges(3, &[[0, 1], [1, 2]])?;
        let mut values = [0.0_f64; 3];
        let count = adjacency_spectrum(&graph, &mut values)?;
        println!("{count} values: {values:.3?}");
        Ok(())
    })()?;
    check_example("### `adjacency_spectrum`", 0);
    Ok(())
}

#[test]
fn readme_example_laplacian_spectrum() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, laplacian_spectrum};
        let graph = Graph::from_edges(3, &[[0, 1], [1, 2]])?;
        let mut values = [0.0_f64; 3];
        let count = laplacian_spectrum(&graph, &mut values)?;
        println!("{count} values: {values:.3?}");
        Ok(())
    })()?;
    check_example("### `laplacian_spectrum`", 0);
    Ok(())
}

#[test]
fn readme_example_signless_laplacian_spectrum() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, signless_laplacian_spectrum};
        let graph = Graph::from_edges(3, &[[0, 1], [1, 2]])?;
        let mut values = [0.0_f64; 3];
        let count = signless_laplacian_spectrum(&graph, &mut values)?;
        println!("{count} values: {values:.3?}");
        Ok(())
    })()?;
    check_example("### `signless_laplacian_spectrum`", 0);
    Ok(())
}

#[test]
fn readme_example_normalized_laplacian_spectrum() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, normalized_laplacian_spectrum};
        let graph = Graph::from_edges(3, &[[0, 1], [1, 2]])?;
        let mut values = [0.0_f64; 3];
        let count = normalized_laplacian_spectrum(&graph, &mut values)?;
        println!("{count} values: {values:.3?}");
        Ok(())
    })()?;
    check_example("### `normalized_laplacian_spectrum`", 0);
    Ok(())
}

#[test]
fn readme_example_spanning_tree_count() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, spanning_tree_count};
        let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
        let trees = spanning_tree_count(&graph)?;
        println!("{trees}");
        Ok(())
    })()?;
    check_example("### `spanning_tree_count`", 0);
    Ok(())
}

#[test]
fn readme_example_characteristic_polynomial() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, characteristic_polynomial};
        let graph = Graph::from_edges(3, &[[0, 1], [1, 2], [2, 0]])?;
        let poly = characteristic_polynomial(&graph)?;
        println!("{:?}", poly.coefficients());
        Ok(())
    })()?;
    check_example("### `characteristic_polynomial`", 0);
    Ok(())
}

#[test]
fn readme_example_laplacian_characteristic_polynomial()
-> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    #[rustfmt::skip]
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{
            Graph, laplacian_characteristic_polynomial,
        };
        let graph = Graph::from_edges(3, &[[0, 1], [1, 2], [2, 0]])?;
        let poly = laplacian_characteristic_polynomial(&graph)?;
        println!("{:?}", poly.coefficients());
        Ok(())
    })()?;
    check_example("### `laplacian_characteristic_polynomial`", 0);
    Ok(())
}

#[test]
fn readme_example_chromatic_polynomial() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, chromatic_polynomial};
        let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
        let poly = chromatic_polynomial(&graph);
        println!("{:?}", poly.coefficients());
        println!("{}", poly.evaluate(3)?);
        Ok(())
    })()?;
    check_example("### `chromatic_polynomial`", 0);
    Ok(())
}

#[test]
fn readme_example_chromatic_number() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, chromatic_number};
        let graph = Graph::from_edges(3, &[[0, 1], [1, 2], [2, 0]])?;
        let colours = chromatic_number(&graph);
        println!("{colours}");
        Ok(())
    })()?;
    check_example("### `chromatic_number`", 0);
    Ok(())
}

#[test]
fn readme_example_tutte_polynomial() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, tutte_polynomial};
        let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
        let poly = tutte_polynomial(&graph)?;
        println!("{}", poly.coefficient(3, 0));
        println!("{}", poly.evaluate(1, 1)?);
        Ok(())
    })()?;
    check_example("### `tutte_polynomial`", 0);
    Ok(())
}

#[test]
fn readme_example_matching_polynomial() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, matching_polynomial};
        let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3]])?;
        let poly = matching_polynomial(&graph);
        println!("{:?}", poly.coefficients());
        Ok(())
    })()?;
    check_example("### `matching_polynomial`", 0);
    Ok(())
}

#[test]
fn readme_example_perfect_matching_count() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, perfect_matching_count};
        let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
        let count = perfect_matching_count(&graph);
        println!("{count}");
        Ok(())
    })()?;
    check_example("### `perfect_matching_count`", 0);
    Ok(())
}

#[test]
fn readme_example_independence_polynomial() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, independence_polynomial};
        let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
        let poly = independence_polynomial(&graph);
        println!("{:?}", poly.coefficients());
        Ok(())
    })()?;
    check_example("### `independence_polynomial`", 0);
    Ok(())
}

#[test]
fn readme_example_clique_polynomial() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, clique_polynomial};
        let graph = Graph::from_edges(3, &[[0, 1], [1, 2], [2, 0]])?;
        let poly = clique_polynomial(&graph);
        println!("{:?}", poly.coefficients());
        Ok(())
    })()?;
    check_example("### `clique_polynomial`", 0);
    Ok(())
}

#[test]
fn readme_example_independence_number() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, independence_number};
        let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
        let size = independence_number(&graph);
        println!("{size}");
        Ok(())
    })()?;
    check_example("### `independence_number`", 0);
    Ok(())
}

#[test]
fn readme_example_clique_number() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, clique_number};
        let graph = Graph::from_edges(3, &[[0, 1], [1, 2], [2, 0]])?;
        let size = clique_number(&graph);
        println!("{size}");
        Ok(())
    })()?;
    check_example("### `clique_number`", 0);
    Ok(())
}

#[test]
fn readme_example_labeled_graph_count() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::labeled_graph_count;
        let count = labeled_graph_count(4)?;
        println!("{count}");
        Ok(())
    })()?;
    check_example("### `labeled_graph_count`", 0);
    Ok(())
}

#[test]
fn readme_example_connected_labeled_graph_count() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::connected_labeled_graph_count;
        let count = connected_labeled_graph_count(4)?;
        println!("{count}");
        Ok(())
    })()?;
    check_example("### `connected_labeled_graph_count`", 0);
    Ok(())
}

#[test]
fn readme_example_labeled_tree_count() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::labeled_tree_count;
        let count = labeled_tree_count(5)?;
        println!("{count}");
        Ok(())
    })()?;
    check_example("### `labeled_tree_count`", 0);
    Ok(())
}

#[test]
fn readme_example_unlabeled_graph_count() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::unlabeled_graph_count;
        let count = unlabeled_graph_count(5)?;
        println!("{count}");
        Ok(())
    })()?;
    check_example("### `unlabeled_graph_count`", 0);
    Ok(())
}

#[test]
fn readme_example_unlabeled_tree_count() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::unlabeled_tree_count;
        let count = unlabeled_tree_count(7)?;
        println!("{count}");
        Ok(())
    })()?;
    check_example("### `unlabeled_tree_count`", 0);
    Ok(())
}

#[test]
fn readme_example_component_count() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, component_count};
        let graph = Graph::from_edges(5, &[[0, 1], [2, 3]])?;
        let pieces = component_count(&graph);
        println!("{pieces}");
        Ok(())
    })()?;
    check_example("### `component_count`", 0);
    Ok(())
}

#[test]
fn readme_example_diameter() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, diameter};
        let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3]])?;
        let value = diameter(&graph)?;
        println!("{value}");
        Ok(())
    })()?;
    check_example("### `diameter`", 0);
    Ok(())
}

#[test]
fn readme_example_radius() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, radius};
        let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3]])?;
        let value = radius(&graph)?;
        println!("{value}");
        Ok(())
    })()?;
    check_example("### `radius`", 0);
    Ok(())
}

#[test]
fn readme_example_wiener_index() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, wiener_index};
        let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3]])?;
        let value = wiener_index(&graph)?;
        println!("{value}");
        Ok(())
    })()?;
    check_example("### `wiener_index`", 0);
    Ok(())
}

#[test]
fn readme_example_girth() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, girth};
        let graph = Graph::from_edges(4, &[[0, 1], [1, 2], [2, 3], [3, 0]])?;
        let value = girth(&graph)?;
        println!("{value}");
        Ok(())
    })()?;
    check_example("### `girth`", 0);
    Ok(())
}

#[test]
fn readme_example_triangle_count() -> Result<(), ricemath_graph_invariants::Error> {
    macro_rules! println {
        ($($arg:tt)*) => {
            {
                let text = format!($($arg)*);
                OUT.with(|out| {
                    out.borrow_mut().push_str(&text);
                    out.borrow_mut().push('\n');
                });
            }
        };
    }
    #[rustfmt::skip]
    (|| -> Result<(), ricemath_graph_invariants::Error> {
        use ricemath_graph_invariants::{Graph, triangle_count};
        let graph = Graph::from_edges(
            4,
            &[[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]],
        )?;
        let count = triangle_count(&graph);
        println!("{count}");
        Ok(())
    })()?;
    check_example("### `triangle_count`", 0);
    Ok(())
}

#[test]
fn exact_number_types_example() {
    use ricemath_graph_invariants::{ExactNumber, Fraction};

    let pair = (1_i64, 3_i64).to_fraction();
    let fraction = Fraction::new(1, 3).and_then(ExactNumber::to_fraction);
    assert_eq!(pair, fraction);
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
}
