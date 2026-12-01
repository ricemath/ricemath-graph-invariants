//! Checks of the fixture files themselves: the files hold every function of the plan, the
//! tolerance factors have their floor, value rows and error rows have the right fields, and
//! the hard cases of `PLAN.md` have rows.

#[cfg(test)]
mod common;

use common::{Table, exact, num, nums};

const EXACT: [&str; 22] = [
    "characteristic_polynomial",
    "chromatic_number",
    "chromatic_polynomial",
    "clique_number",
    "clique_polynomial",
    "component_count",
    "connected_labeled_graph_count",
    "diameter",
    "girth",
    "independence_number",
    "independence_polynomial",
    "labeled_graph_count",
    "labeled_tree_count",
    "laplacian_characteristic_polynomial",
    "matching_polynomial",
    "perfect_matching_count",
    "radius",
    "spanning_tree_count",
    "triangle_count",
    "tutte_polynomial",
    "unlabeled_graph_count",
    "unlabeled_tree_count",
];

const SPECTRA: [&str; 4] = [
    "adjacency_spectrum",
    "laplacian_spectrum",
    "normalized_laplacian_spectrum",
    "signless_laplacian_spectrum",
];

fn names(t: &Table) -> Vec<String> {
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn the_files_hold_the_plan() {
    let mut want: Vec<&str> = EXACT.to_vec();
    want.push("wiener_index");
    assert_eq!(names(&Table::read_file("exact.tsv")), want);
    assert_eq!(names(&Table::read_file("values.tsv")), SPECTRA);
    assert_eq!(names(&Table::read_file("values_f32.tsv")), SPECTRA);
}

#[test]
fn float_rows_have_a_bound_and_error_rows_have_none() {
    for name in ["values.tsv", "values_f32.tsv"] {
        let t = Table::read_file(name);
        let (e, o, s, k) = (t.col("error"), t.col("o"), t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 32.0, "{name}: {r:?}");
                let top = nums(&r[o]).iter().fold(1.0_f64, |m, v| m.max(v.abs()));
                assert!(num(&r[s]) >= top, "{name}: {r:?}");
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{name}: {r:?}");
                assert_eq!(r[e], "InvalidInput:out", "{name}");
            }
        }
    }
}

#[test]
fn exact_rows_have_values_and_error_rows_have_none() {
    let t = Table::read_file("exact.tsv");
    let (e, o, x) = (t.col("error"), t.col("o"), t.col("x"));
    for r in &t.rows {
        if r[e] == "-" {
            assert!(!exact(&r[o]).is_empty(), "{r:?}");
            assert!(r[x] == "-" || r[x] == r[o], "{r:?}");
        } else {
            assert!(r[o] == "-" && r[x] == "-", "{r:?}");
            assert!(
                r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                "{r:?}"
            );
        }
    }
}

/// True when `function` has a row of `case` with the error field `error`.
fn has(t: &Table, function: &str, case: &str, error: &str) -> bool {
    let (f, c, e) = (t.col("function"), t.col("case"), t.col("error"));
    t.rows
        .iter()
        .any(|r| r[f] == function && r[c] == case && r[e] == error)
}

/// The hard cases of `PLAN.md` have rows: the graph with no vertex, `K_32` and `K_16,16`
/// (32 vertices), graphs that are not connected, the limits of the enumerations, the edge
/// limit of the Tutte polynomial and the overflow rows.
#[test]
fn the_hard_cases_have_rows() {
    let t = Table::read_file("exact.tsv");
    let families = [
        "labeled_graph_count",
        "connected_labeled_graph_count",
        "labeled_tree_count",
        "unlabeled_graph_count",
        "unlabeled_tree_count",
    ];
    for f in EXACT.iter().filter(|f| !families.contains(f)) {
        assert!(
            has(&t, f, "null", "-") || has(&t, f, "null", "NoValue"),
            "{f}"
        );
    }
    assert!(has(&t, "spanning_tree_count", "k32", "NoValue"));
    assert!(has(&t, "spanning_tree_count", "k1616", "-"));
    assert!(has(
        &t,
        "laplacian_characteristic_polynomial",
        "k32",
        "NoValue"
    ));
    assert!(has(&t, "tutte_polynomial", "k8", "InvalidInput:g"));
    for f in ["diameter", "radius", "wiener_index"] {
        assert!(has(&t, f, "k3p3", "NoValue"), "{f}");
    }
    assert!(has(&t, "girth", "tree32", "NoValue"));
    for f in families {
        assert!(has(&t, f, "limit", "InvalidInput:n"), "{f}");
        assert!(has(&t, f, "n0", "-"), "{f}");
    }
    for name in ["values.tsv", "values_f32.tsv"] {
        let v = Table::read_file(name);
        for f in SPECTRA {
            for case in ["null", "k32", "k1616", "p32", "isolated", "petersen"] {
                assert!(has(&v, f, case, "-"), "{name} {f} {case}");
            }
            assert!(has(&v, f, "error", "InvalidInput:out"), "{name} {f}");
        }
    }
}
