//! Deterministic release validation against every exact and spectrum fixture row.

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

// Report replay returns errors instead of importing panic-based test helpers.
mod common {
    use std::fs;
    use std::io::{self, Write};
    use std::path::PathBuf;

    use ricemath_graph_invariants::{Error, Float, Graph, IntPoly, TuttePoly};

    /// One fixture file: the column names and the data rows (the header lines `#` are skipped).
    pub(super) struct Table {
        pub(super) name: String,
        pub(super) columns: Vec<String>,
        pub(super) rows: Vec<Vec<String>>,
    }

    impl Table {
        /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
        pub(super) fn read<T: Float>() -> io::Result<Self> {
            if T::MANTISSA_DIGITS == 53 {
                Self::read_file("values.tsv")
            } else {
                Self::read_file("values_f32.tsv")
            }
        }

        /// Reads `tests/fixtures/<name>`.
        pub(super) fn read_file(name: &str) -> io::Result<Self> {
            let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
                .iter()
                .collect();
            let text = fs::read_to_string(&path)?;
            Self::parse(name, &text)
        }

        pub(super) fn parse(name: &str, text: &str) -> io::Result<Self> {
            let mut lines = text.lines().filter(|l| !l.starts_with('#'));
            let columns: Vec<String> = lines
                .next()
                .ok_or_else(|| invalid("no column line"))?
                .split('\t')
                .map(str::to_string)
                .collect();
            let rows = lines
                .map(|line| {
                    let fields: Vec<String> = line.split('\t').map(str::to_string).collect();
                    if fields.len() != columns.len() {
                        return Err(invalid(format!("{name}: bad row {line:?}")));
                    }
                    Ok(fields)
                })
                .collect::<io::Result<Vec<_>>>()?;
            Ok(Self {
                name: name.to_string(),
                columns,
                rows,
            })
        }

        /// The index of a column.
        pub(super) fn col(&self, column: &str) -> io::Result<usize> {
            self.columns
                .iter()
                .position(|c| c == column)
                .ok_or_else(|| invalid(format!("{}: no column {column}", self.name)))
        }
    }

    fn invalid(message: impl core::fmt::Display) -> io::Error {
        io::Error::new(io::ErrorKind::InvalidData, message.to_string())
    }

    pub(super) fn num(field: &str) -> io::Result<f64> {
        field.parse().map_err(invalid)
    }

    fn values<V: core::str::FromStr>(field: &str) -> io::Result<Vec<V>>
    where
        V::Err: core::fmt::Display,
    {
        if field == "-" {
            return Ok(Vec::new());
        }
        field
            .split(';')
            .map(|v| v.parse().map_err(invalid))
            .collect()
    }

    pub(super) fn ints(field: &str) -> io::Result<Vec<usize>> {
        values::<i128>(field)?
            .into_iter()
            .map(|v| usize::try_from(v).map_err(invalid))
            .collect()
    }

    pub(super) fn graph(field: &str) -> io::Result<Graph> {
        if field == "-" {
            return Graph::empty(0).map_err(invalid);
        }
        let (n, edges) = field
            .split_once(':')
            .ok_or_else(|| invalid(format!("bad graph {field:?}")))?;
        let pairs = edges
            .split(',')
            .filter(|e| !e.is_empty())
            .map(|e| {
                let (u, v) = e
                    .split_once('-')
                    .ok_or_else(|| invalid(format!("bad edge {e:?}")))?;
                Ok([u.parse().map_err(invalid)?, v.parse().map_err(invalid)?])
            })
            .collect::<io::Result<Vec<_>>>()?;
        Graph::from_edges(n.parse().map_err(invalid)?, &pairs).map_err(invalid)
    }

    fn field(row: &[String], column: usize) -> io::Result<&str> {
        row.get(column)
            .map(String::as_str)
            .ok_or_else(|| invalid("missing field"))
    }

    /// `err <= bound` (false for NaN): the form of every bound check of the helpers.
    pub(super) fn within(err: f64, bound: f64) -> bool {
        err <= bound
    }

    /// The machine epsilon of `T` as `f64`.
    pub(super) fn eps<T: Float>() -> f64 {
        T::EPSILON.to_f64()
    }

    /// The coefficients of an `IntPoly`, from `x^0` up.
    pub(super) fn poly(p: &IntPoly) -> Vec<i128> {
        p.coefficients().to_vec()
    }

    /// A `TuttePoly` as `dx; dy;` then the coefficients row-major (the layout of the fixtures).
    pub(super) fn tutte(t: &TuttePoly) -> Result<Vec<i128>, Error> {
        let (dx, dy) = (t.x_degree(), t.y_degree());
        let mut v = vec![count(dx)?, count(dy)?];
        for i in 0..=dx {
            for j in 0..=dy {
                v.push(i128::from(t.coefficient(i, j)));
            }
        }
        Ok(v)
    }

    /// One count as a vector.
    fn count<V: TryInto<i128>>(v: V) -> Result<i128, Error> {
        v.try_into().map_err(|_| Error::NoValue {
            reason: "a count above i128",
        })
    }

    pub(super) fn one<V: TryInto<i128>>(v: V) -> Result<Vec<i128>, Error> {
        Ok(vec![count(v)?])
    }

    /// Calls a spectrum function with an output slice of `ints[0]` values and returns the
    /// values it wrote.
    pub(super) fn spectrum<T: Float>(
        g: &Graph,
        ints: &[usize],
        f: fn(&Graph, &mut [T]) -> Result<usize, Error>,
    ) -> Result<Vec<T>, Error> {
        let mut out = vec![T::ZERO; ints.first().copied().unwrap_or(0)];
        let n = f(g, &mut out)?;
        out.truncate(n);
        Ok(out)
    }

    /// Returns the list of failures as an error, if there is one.
    fn finish(file: &str, failures: &[String]) -> io::Result<()> {
        if failures.is_empty() {
            return Ok(());
        }
        Err(invalid(format!(
            "{file}: {} failed rows:\n{}",
            failures.len(),
            failures.join("\n")
        )))
    }

    /// What a replay did. A test compares the counts with the numbers of the fixture.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub(super) struct Report {
        /// The rows of the function.
        pub(super) rows: usize,
        /// The rows that must give an error (`NoValue` or `InvalidInput`).
        pub(super) error_rows: usize,
        /// The rows with a route X value.
        pub(super) x_rows: usize,
        /// The largest error of route O, in units of `eps * scale` of its row (float rows only).
        pub(super) worst: f64,
    }

    /// Checks an error row: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
    /// `Error::InvalidInput` with that name.
    fn error_ok<V>(want: &str, got: &Result<V, Error>) -> bool {
        match want.strip_prefix("InvalidInput:") {
            Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
            None => matches!(got, Err(Error::NoValue { .. })),
        }
    }

    /// Replays every row of the exact function `function` of `exact.tsv` through `f(g, ints)`.
    ///
    /// - Column `error`: as in [`error_ok`].
    /// - Route O, other rows: the result equals `o` (the same length, every integer equal).
    /// - Route X: the result equals `x` where the row has `x` (the generator checked `x == o`).
    pub(super) fn replay_exact<F: Fn(&Graph, &[usize]) -> Result<Vec<i128>, Error>>(
        function: &str,
        f: F,
    ) -> io::Result<Report> {
        let t = Table::read_file("exact.tsv")?;
        let (cf, cc, cg, ci) = (
            t.col("function")?,
            t.col("case")?,
            t.col("graph")?,
            t.col("ints")?,
        );
        let (ce, co, cx) = (t.col("error")?, t.col("o")?, t.col("x")?);
        let mut report = Report::default();
        let mut failures = Vec::new();
        for r in &t.rows {
            if field(r, cf)? != function {
                continue;
            }
            report.rows += 1;
            let at = format!(
                "{} {function} case={} ints={}",
                t.name,
                field(r, cc)?,
                field(r, ci)?
            );
            let got = f(&graph(field(r, cg)?)?, &ints(field(r, ci)?)?);
            if field(r, ce)? != "-" {
                report.error_rows += 1;
                if !error_ok(field(r, ce)?, &got) {
                    failures.push(format!("{at}: expected {}, got {got:?}", field(r, ce)?));
                }
                continue;
            }
            match got {
                Ok(y) => {
                    if y != values::<i128>(field(r, co)?)? {
                        failures.push(format!(
                            "{at}: route O: got {y:?}, oracle {}",
                            field(r, co)?
                        ));
                    }
                    if field(r, cx)? != "-" {
                        report.x_rows += 1;
                        if y != values::<i128>(field(r, cx)?)? {
                            failures.push(format!("{at}: route X: got {y:?}, x {}", field(r, cx)?));
                        }
                    }
                }
                Err(err) => failures.push(format!("{at}: expected a value, got the error {err:?}")),
            }
        }
        if report.rows == 0 {
            return Err(invalid(format!("{}: no rows of {function}", t.name)));
        }
        finish(&t.name, &failures)?;
        let _ = writeln!(io::stderr().lock(), "{} {function}: {report:?}", t.name);
        Ok(report)
    }

    /// The largest `|a_i - b_i|` (infinite for different lengths).
    fn max_diff(a: &[f64], b: &[f64]) -> f64 {
        if a.len() != b.len() {
            return f64::INFINITY;
        }
        a.iter()
            .zip(b)
            .fold(0.0, |m: f64, (x, y)| m.max((x - y).abs()))
    }

    /// Replays every row of the spectrum function `function` through `f(g, ints)`.
    ///
    /// - Column `error`: as in [`error_ok`].
    /// - Route O, other rows: the result has as many values as `o`, and
    ///   `max_i |y_i - o_i| <= k * eps * scale`.
    /// - Route X: `max_i |y_i - x_i| <= k * eps * scale + max_i |x_i - o_i|` where the row has `x`.
    pub(super) fn replay_float<T: Float, F: Fn(&Graph, &[usize]) -> Result<Vec<T>, Error>>(
        function: &str,
        f: F,
    ) -> io::Result<Report> {
        let t = Table::read::<T>()?;
        let (cf, cc, cg, ci) = (
            t.col("function")?,
            t.col("case")?,
            t.col("graph")?,
            t.col("ints")?,
        );
        let (ce, co, cs, ck, cx) = (
            t.col("error")?,
            t.col("o")?,
            t.col("scale")?,
            t.col("k")?,
            t.col("x")?,
        );
        let mut report = Report::default();
        let mut failures = Vec::new();
        for r in &t.rows {
            if field(r, cf)? != function {
                continue;
            }
            report.rows += 1;
            let at = format!(
                "{} {function} case={} ints={}",
                t.name,
                field(r, cc)?,
                field(r, ci)?
            );
            let got = f(&graph(field(r, cg)?)?, &ints(field(r, ci)?)?);
            if field(r, ce)? != "-" {
                report.error_rows += 1;
                if !error_ok(field(r, ce)?, &got) {
                    failures.push(format!("{at}: expected {}, got {got:?}", field(r, ce)?));
                }
                continue;
            }
            let o = values::<f64>(field(r, co)?)?;
            let y: Vec<f64> = match got {
                Ok(y) => y.iter().map(|v| v.to_f64()).collect(),
                Err(err) => {
                    failures.push(format!("{at}: expected a value, got the error {err:?}"));
                    continue;
                }
            };
            let unit = eps::<T>() * num(field(r, cs)?)?;
            let bound = num(field(r, ck)?)? * unit;
            let err = max_diff(&y, &o);
            report.worst = report.worst.max(err / unit);
            if !within(err, bound) {
                failures.push(format!(
                    "{at}: route O: error {err:e}, bound {bound:e} ({} values, oracle {})",
                    y.len(),
                    o.len()
                ));
            }
            if field(r, cx)? != "-" {
                let x = values::<f64>(field(r, cx)?)?;
                report.x_rows += 1;
                if !within(max_diff(&y, &x), bound + max_diff(&x, &o)) {
                    failures.push(format!("{at}: route X: error {:e}", max_diff(&y, &x)));
                }
            }
        }
        if report.rows == 0 {
            return Err(invalid(format!("{}: no rows of {function}", t.name)));
        }
        finish(&t.name, &failures)?;
        let _ = writeln!(io::stderr().lock(), "{} {function}: {report:?}", t.name);
        Ok(report)
    }
}

type Entries = BTreeMap<String, String>;
type Spectrum<T> = fn(&Graph, &mut [T]) -> Result<usize, Error>;

fn exact(
    entries: &mut Entries,
    name: &str,
    f: impl Fn(&Graph, &[usize]) -> Result<Vec<i128>, Error>,
) -> io::Result<()> {
    let r = common::replay_exact(name, f)?;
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
    Ok(())
}

fn spectra<T: Float>(entries: &mut Entries, kind: &str) -> io::Result<()> {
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
    let table = common::Table::read::<T>()?;
    let (cf, ck) = (table.col("function")?, table.col("k")?);
    for (name, f) in functions {
        let r = common::replay_float::<T, _>(name, |g, i| common::spectrum(g, i, f))?;
        let k = table
            .rows
            .iter()
            .filter(|row| row.get(cf).is_some_and(|value| value == name))
            .filter_map(|row| row.get(ck))
            .filter(|value| *value != "-")
            .map(|value| common::num(value))
            .try_fold(0.0_f64, |max, value| value.map(|v| max.max(v)))?;
        entries.insert(
            format!("{name}_{kind}"),
            format!(
                "{{\"error_rows\": {}, \"max_k\": {k:.3}, \"max_o_error_eps_scale\": {:.3}, \"rows\": {}, \"x_rows\": {}}}",
                r.error_rows, r.worst, r.rows, r.x_rows
            ),
        );
    }
    Ok(())
}

fn report_entries() -> io::Result<Entries> {
    let mut entries = Entries::new();
    exact(&mut entries, "characteristic_polynomial", |g, _| {
        characteristic_polynomial(g).map(|p| common::poly(&p))
    })?;
    exact(
        &mut entries,
        "laplacian_characteristic_polynomial",
        |g, _| laplacian_characteristic_polynomial(g).map(|p| common::poly(&p)),
    )?;
    exact(&mut entries, "chromatic_polynomial", |g, _| {
        Ok(common::poly(&chromatic_polynomial(g)))
    })?;
    exact(&mut entries, "chromatic_number", |g, _| {
        common::one(chromatic_number(g))
    })?;
    exact(&mut entries, "tutte_polynomial", |g, _| {
        tutte_polynomial(g).and_then(|t| common::tutte(&t))
    })?;
    exact(&mut entries, "matching_polynomial", |g, _| {
        Ok(common::poly(&matching_polynomial(g)))
    })?;
    exact(&mut entries, "perfect_matching_count", |g, _| {
        common::one(perfect_matching_count(g))
    })?;
    exact(&mut entries, "independence_polynomial", |g, _| {
        Ok(common::poly(&independence_polynomial(g)))
    })?;
    exact(&mut entries, "clique_polynomial", |g, _| {
        Ok(common::poly(&clique_polynomial(g)))
    })?;
    exact(&mut entries, "independence_number", |g, _| {
        common::one(independence_number(g))
    })?;
    exact(&mut entries, "clique_number", |g, _| {
        common::one(clique_number(g))
    })?;
    exact(&mut entries, "labeled_graph_count", |_, i| {
        labeled_graph_count(i.first().copied().unwrap_or(0)).and_then(common::one)
    })?;
    exact(&mut entries, "connected_labeled_graph_count", |_, i| {
        connected_labeled_graph_count(i.first().copied().unwrap_or(0)).and_then(common::one)
    })?;
    exact(&mut entries, "labeled_tree_count", |_, i| {
        labeled_tree_count(i.first().copied().unwrap_or(0)).and_then(common::one)
    })?;
    exact(&mut entries, "unlabeled_graph_count", |_, i| {
        unlabeled_graph_count(i.first().copied().unwrap_or(0)).and_then(common::one)
    })?;
    exact(&mut entries, "unlabeled_tree_count", |_, i| {
        unlabeled_tree_count(i.first().copied().unwrap_or(0)).and_then(common::one)
    })?;
    exact(&mut entries, "component_count", |g, _| {
        common::one(component_count(g))
    })?;
    exact(&mut entries, "diameter", |g, _| {
        diameter(g).and_then(common::one)
    })?;
    exact(&mut entries, "radius", |g, _| {
        radius(g).and_then(common::one)
    })?;
    exact(&mut entries, "wiener_index", |g, _| {
        wiener_index(g).and_then(common::one)
    })?;
    exact(&mut entries, "girth", |g, _| girth(g).and_then(common::one))?;
    exact(&mut entries, "triangle_count", |g, _| {
        common::one(triangle_count(g))
    })?;
    exact(&mut entries, "spanning_tree_count", |g, _| {
        spanning_tree_count(g).and_then(common::one)
    })?;
    spectra::<f32>(&mut entries, "f32")?;
    spectra::<f64>(&mut entries, "f64")?;

    Ok(entries)
}

fn write_report() -> io::Result<()> {
    let entries = report_entries()?;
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
    // Also convert any unexpected replay panic to exit 1.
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
    fn malformed_fixture_data_returns_errors() {
        assert!(common::Table::parse("broken.tsv", "function\tcase\na\tb\tc").is_err());
        assert!(common::Table::parse("empty.tsv", "# comment").is_err());
        assert!(common::graph("bad").is_err());
        assert!(common::graph("2:0-2").is_err());
        assert!(common::ints("-1").is_err());
        assert!(common::num("bad").is_err());
        assert!(common::one(u128::MAX).is_err());
    }

    #[test]
    fn replay_rejects_wrong_results_and_missing_functions() {
        assert!(common::replay_exact("spanning_tree_count", |_, _| common::one(0)).is_err());
        assert!(common::replay_exact("missing", |_, _| common::one(0)).is_err());
        assert!(
            common::replay_float::<f64, _>("adjacency_spectrum", |_, _| Ok(Vec::new())).is_err()
        );
    }
}
