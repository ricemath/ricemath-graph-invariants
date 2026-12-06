//! Deterministic release validation against every exact and spectrum fixture row.

#[expect(
    dead_code,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::print_stderr,
    reason = "shared test helper reused by the validation report example"
)]
#[path = "../tests/common/mod.rs"]
mod common;

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::process::ExitCode;

use ricemath_graph_invariants::{
    Error, Float, Graph, adjacency_spectrum, characteristic_polynomial, chromatic_number,
    chromatic_polynomial, clique_number, clique_polynomial, component_count,
    connected_labeled_graph_count, diameter, girth, independence_number, independence_polynomial,
    labeled_graph_count, labeled_tree_count, laplacian_characteristic_polynomial,
    laplacian_spectrum, matching_polynomial, normalized_laplacian_spectrum, perfect_matching_count,
    radius, signless_laplacian_spectrum, spanning_tree_count, triangle_count, tutte_polynomial,
    unlabeled_graph_count, unlabeled_tree_count, wiener_index,
};

type Entries = BTreeMap<String, String>;
type Spectrum<T> = fn(&Graph, &mut [T]) -> Result<usize, Error>;

fn exact(
    entries: &mut Entries,
    name: &str,
    f: impl Fn(&Graph, &[usize]) -> Result<Vec<i128>, Error>,
) {
    let r = common::replay_exact(name, f);
    entries.insert(
        name.to_string(),
        format!(
            "{{\"equal_o_rows\": {}, \"error_rows\": {}, \"rows\": {}, \"x_rows\": {}}}",
            r.rows - r.error_rows,
            r.error_rows,
            r.rows,
            r.x_rows
        ),
    );
}

fn spectra<T: Float>(entries: &mut Entries, kind: &str) {
    let functions: [(&str, Spectrum<T>); 4] = [
        ("adjacency_spectrum", adjacency_spectrum::<T>),
        ("laplacian_spectrum", laplacian_spectrum::<T>),
        (
            "normalized_laplacian_spectrum",
            normalized_laplacian_spectrum::<T>,
        ),
        (
            "signless_laplacian_spectrum",
            signless_laplacian_spectrum::<T>,
        ),
    ];
    let table = common::Table::read::<T>();
    let (cf, ck) = (table.col("function"), table.col("k"));
    for (name, f) in functions {
        let r = common::replay_float::<T, _>(name, |g, i| common::spectrum(g, i, f));
        let k = table
            .rows
            .iter()
            .filter(|row| row.get(cf).is_some_and(|value| value == name))
            .filter_map(|row| row.get(ck))
            .filter(|value| *value != "-")
            .map(|value| common::num(value))
            .fold(0.0_f64, f64::max);
        entries.insert(
            format!("{name}_{kind}"),
            format!(
                "{{\"error_rows\": {}, \"max_k\": {k:.3}, \"max_o_error_eps_scale\": {:.3}, \"rows\": {}, \"x_rows\": {}}}",
                r.error_rows, r.worst, r.rows, r.x_rows
            ),
        );
    }
}

fn write_report() -> io::Result<()> {
    let mut entries = Entries::new();
    exact(&mut entries, "characteristic_polynomial", |g, _| {
        characteristic_polynomial(g).map(|p| common::poly(&p))
    });
    exact(
        &mut entries,
        "laplacian_characteristic_polynomial",
        |g, _| laplacian_characteristic_polynomial(g).map(|p| common::poly(&p)),
    );
    exact(&mut entries, "chromatic_polynomial", |g, _| {
        Ok(common::poly(&chromatic_polynomial(g)))
    });
    exact(&mut entries, "chromatic_number", |g, _| {
        Ok(common::one(chromatic_number(g)))
    });
    exact(&mut entries, "tutte_polynomial", |g, _| {
        tutte_polynomial(g).map(|t| common::tutte(&t))
    });
    exact(&mut entries, "matching_polynomial", |g, _| {
        Ok(common::poly(&matching_polynomial(g)))
    });
    exact(&mut entries, "perfect_matching_count", |g, _| {
        Ok(common::one(perfect_matching_count(g)))
    });
    exact(&mut entries, "independence_polynomial", |g, _| {
        Ok(common::poly(&independence_polynomial(g)))
    });
    exact(&mut entries, "clique_polynomial", |g, _| {
        Ok(common::poly(&clique_polynomial(g)))
    });
    exact(&mut entries, "independence_number", |g, _| {
        Ok(common::one(independence_number(g)))
    });
    exact(&mut entries, "clique_number", |g, _| {
        Ok(common::one(clique_number(g)))
    });
    exact(&mut entries, "labeled_graph_count", |_, i| {
        labeled_graph_count(i.first().copied().unwrap_or(0)).map(common::one)
    });
    exact(&mut entries, "connected_labeled_graph_count", |_, i| {
        connected_labeled_graph_count(i.first().copied().unwrap_or(0)).map(common::one)
    });
    exact(&mut entries, "labeled_tree_count", |_, i| {
        labeled_tree_count(i.first().copied().unwrap_or(0)).map(common::one)
    });
    exact(&mut entries, "unlabeled_graph_count", |_, i| {
        unlabeled_graph_count(i.first().copied().unwrap_or(0)).map(common::one)
    });
    exact(&mut entries, "unlabeled_tree_count", |_, i| {
        unlabeled_tree_count(i.first().copied().unwrap_or(0)).map(common::one)
    });
    exact(&mut entries, "component_count", |g, _| {
        Ok(common::one(component_count(g)))
    });
    exact(&mut entries, "diameter", |g, _| {
        diameter(g).map(common::one)
    });
    exact(&mut entries, "radius", |g, _| radius(g).map(common::one));
    exact(&mut entries, "wiener_index", |g, _| {
        wiener_index(g).map(common::one)
    });
    exact(&mut entries, "girth", |g, _| girth(g).map(common::one));
    exact(&mut entries, "triangle_count", |g, _| {
        Ok(common::one(triangle_count(g)))
    });
    exact(&mut entries, "spanning_tree_count", |g, _| {
        spanning_tree_count(g).map(common::one)
    });
    spectra::<f32>(&mut entries, "f32");
    spectra::<f64>(&mut entries, "f64");

    let mut out = io::stdout().lock();
    writeln!(out, "{{")?;
    let mut remaining = entries.len();
    for (name, value) in entries {
        remaining -= 1;
        let comma = if remaining == 0 { "" } else { "," };
        writeln!(out, "  \"{name}\": {value}{comma}")?;
    }
    writeln!(out, "}}")
}

fn main() -> ExitCode {
    // Replay helpers print the failed rows before panicking. Convert that failure to exit 1.
    match std::panic::catch_unwind(write_report) {
        Ok(Ok(())) => ExitCode::SUCCESS,
        Ok(Err(error)) => {
            let _ = writeln!(io::stderr().lock(), "validation report: {error}");
            ExitCode::FAILURE
        }
        Err(_) => ExitCode::FAILURE,
    }
}

#[cfg(test)]
mod tests {
    use super::common;

    #[test]
    fn malformed_fixture_fields_return_errors() {
        assert!(common::parse_numbers::<usize>("not-a-number").is_err());
        assert!(common::graph("3:0-4").is_err());
        assert!(common::graph("bad-graph").is_err());
    }

    #[test]
    fn absent_fields_and_failed_replays_return_errors() {
        let table = common::Table::read_file("exact.tsv").unwrap();
        assert!(table.col("missing-column").is_err());
        assert!(common::replay_exact("missing-function", |_, _| Ok(vec![])).is_err());
        assert!(common::replay_exact("component_count", |_, _| Ok(vec![-1])).is_err());
    }
}
