//! The fixture reader and the replay helpers, shared by every test file (`mod common;`).
//!
//! [`replay_exact`] runs one exact function over all its rows of `tests/fixtures/exact.tsv`
//! and asks for equality. [`replay_float`] runs one spectrum function over all its rows of
//! `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32) with the bound of each row. The
//! rules of the routes O and X are written in the header of each fixture file and in the docs
//! of the two helpers. A helper collects every failed check and panics at the end with the
//! text `failed rows` and the list. `tests/replay_guard.rs` proves that the helpers reject
//! wrong results.
//!
//! A function under test is given as a closure `|g, ints|` that returns the result as a
//! vector: `g` is the graph of the row (the graph with no vertex when the field is `-`) and
//! `ints` the integer arguments. Helpers turn results into vectors: [`poly`] (an `IntPoly`
//! as its coefficients), [`tutte`] (a `TuttePoly` as `dx; dy; coefficients row-major`),
//! [`one`] (one count), [`spectrum`] (calls a spectrum function with an output slice of
//! `ints[0]` values). Examples:
//! `|g, _| ricemath_graph_invariants::trees::spanning_tree_count(g).map(common::one)`,
//! `|g, i| common::spectrum(g, i, ricemath_graph_invariants::spectrum::adjacency_spectrum::<T>)`.
//!
//! Each test file includes this module with `#[cfg(test)] mod common;`. The test
//! `common_helpers_are_used` below names every helper, so no helper is dead code in a test
//! file that uses only some of them.

use std::fs;
use std::path::PathBuf;

use ricemath_graph_invariants::{Error, Float, Graph, IntPoly, TuttePoly};

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub(crate) name: String,
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
    pub(crate) fn read<T: Float>() -> Self {
        if T::MANTISSA_DIGITS == 53 {
            Self::read_file("values.tsv")
        } else {
            Self::read_file("values_f32.tsv")
        }
    }

    /// Reads `tests/fixtures/<name>`.
    pub(crate) fn read_file(name: &str) -> Self {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("{name}: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("{}: no column {column}", self.name))
    }
}

/// A number field (shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// The numbers of a field with `;` between them (`-` is none).
pub(crate) fn nums(field: &str) -> Vec<f64> {
    if field == "-" {
        return Vec::new();
    }
    field.split(';').map(num).collect()
}

/// The exact integers of a field with `;` between them (`-` is none).
pub(crate) fn exact(field: &str) -> Vec<i128> {
    if field == "-" {
        return Vec::new();
    }
    field
        .split(';')
        .map(|v| {
            v.parse()
                .unwrap_or_else(|e| panic!("bad integer {v:?}: {e}"))
        })
        .collect()
}

/// The integer arguments of the field `ints` (`-` is none).
pub(crate) fn ints(field: &str) -> Vec<usize> {
    exact(field)
        .into_iter()
        .map(|v| usize::try_from(v).unwrap_or_else(|e| panic!("bad argument {v}: {e}")))
        .collect()
}

/// The graph of a field `n:u-v,u-v,...` (`-`: the graph with no vertex).
pub(crate) fn graph(field: &str) -> Graph {
    if field == "-" {
        return Graph::empty(0).unwrap();
    }
    let (n, edges) = field
        .split_once(':')
        .unwrap_or_else(|| panic!("bad graph {field:?}"));
    let pairs: Vec<[usize; 2]> = edges
        .split(',')
        .filter(|e| !e.is_empty())
        .map(|e| {
            let (u, v) = e
                .split_once('-')
                .unwrap_or_else(|| panic!("bad edge {e:?}"));
            [u.parse().unwrap(), v.parse().unwrap()]
        })
        .collect();
    Graph::from_edges(n.parse().unwrap(), &pairs).unwrap_or_else(|e| panic!("{field}: {e}"))
}

/// `err <= bound` (false for NaN): the form of every bound check of the helpers.
pub(crate) fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// The machine epsilon of `T` as `f64`.
pub(crate) fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

/// The coefficients of an `IntPoly`, from `x^0` up.
pub(crate) fn poly(p: &IntPoly) -> Vec<i128> {
    p.coefficients().to_vec()
}

/// A `TuttePoly` as `dx; dy;` then the coefficients row-major (the layout of the fixtures).
pub(crate) fn tutte(t: &TuttePoly) -> Vec<i128> {
    let (dx, dy) = (t.x_degree(), t.y_degree());
    let mut v = vec![i128::try_from(dx).unwrap(), i128::try_from(dy).unwrap()];
    for i in 0..=dx {
        for j in 0..=dy {
            v.push(i128::from(t.coefficient(i, j)));
        }
    }
    v
}

/// One count as a vector.
pub(crate) fn one<V: TryInto<i128>>(v: V) -> Vec<i128> {
    vec![
        v.try_into()
            .unwrap_or_else(|_| panic!("a count above i128")),
    ]
}

/// Calls a spectrum function with an output slice of `ints[0]` values and returns the
/// values it wrote.
pub(crate) fn spectrum<T: Float>(
    g: &Graph,
    ints: &[usize],
    f: fn(&Graph, &mut [T]) -> Result<usize, Error>,
) -> Result<Vec<T>, Error> {
    let mut out = vec![T::ZERO; ints.first().copied().unwrap_or(0)];
    let n = f(g, &mut out)?;
    out.truncate(n);
    Ok(out)
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (float rows only).
    pub(crate) worst: f64,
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
pub(crate) fn replay_exact<F: Fn(&Graph, &[usize]) -> Result<Vec<i128>, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read_file("exact.tsv");
    let (cf, cc, cg, ci) = (
        t.col("function"),
        t.col("case"),
        t.col("graph"),
        t.col("ints"),
    );
    let (ce, co, cx) = (t.col("error"), t.col("o"), t.col("x"));
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        report.rows += 1;
        let at = format!("{} {function} case={} ints={}", t.name, r[cc], r[ci]);
        let got = f(&graph(&r[cg]), &ints(&r[ci]));
        if r[ce] != "-" {
            report.error_rows += 1;
            if !error_ok(&r[ce], &got) {
                failures.push(format!("{at}: expected {}, got {got:?}", r[ce]));
            }
            continue;
        }
        match got {
            Ok(y) => {
                if y != exact(&r[co]) {
                    failures.push(format!("{at}: route O: got {y:?}, oracle {}", r[co]));
                }
                if r[cx] != "-" {
                    report.x_rows += 1;
                    if y != exact(&r[cx]) {
                        failures.push(format!("{at}: route X: got {y:?}, x {}", r[cx]));
                    }
                }
            }
            Err(err) => failures.push(format!("{at}: expected a value, got the error {err:?}")),
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    eprintln!("{} {function}: {report:?}", t.name);
    report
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
pub(crate) fn replay_float<T: Float, F: Fn(&Graph, &[usize]) -> Result<Vec<T>, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>();
    let (cf, cc, cg, ci) = (
        t.col("function"),
        t.col("case"),
        t.col("graph"),
        t.col("ints"),
    );
    let (ce, co, cs, ck, cx) = (
        t.col("error"),
        t.col("o"),
        t.col("scale"),
        t.col("k"),
        t.col("x"),
    );
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        report.rows += 1;
        let at = format!("{} {function} case={} ints={}", t.name, r[cc], r[ci]);
        let got = f(&graph(&r[cg]), &ints(&r[ci]));
        if r[ce] != "-" {
            report.error_rows += 1;
            if !error_ok(&r[ce], &got) {
                failures.push(format!("{at}: expected {}, got {got:?}", r[ce]));
            }
            continue;
        }
        let o = nums(&r[co]);
        let y: Vec<f64> = match got {
            Ok(y) => y.iter().map(|v| v.to_f64()).collect(),
            Err(err) => {
                failures.push(format!("{at}: expected a value, got the error {err:?}"));
                continue;
            }
        };
        let unit = eps::<T>() * num(&r[cs]);
        let bound = num(&r[ck]) * unit;
        let err = max_diff(&y, &o);
        report.worst = report.worst.max(err / unit);
        if !within(err, bound) {
            failures.push(format!(
                "{at}: route O: error {err:e}, bound {bound:e} ({} values, oracle {})",
                y.len(),
                o.len()
            ));
        }
        if r[cx] != "-" {
            let x = nums(&r[cx]);
            report.x_rows += 1;
            if !within(max_diff(&y, &x), bound + max_diff(&x, &o)) {
                failures.push(format!("{at}: route X: error {:e}", max_diff(&y, &x)));
            }
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    eprintln!("{} {function}: {report:?}", t.name);
    report
}

/// `|a - b| <= k * eps * max(1, |b|)` in the type `T` (a helper for the route P tests).
pub(crate) fn close<T: Float>(a: T, b: T, k: f64) -> bool {
    within(
        (a.to_f64() - b.to_f64()).abs(),
        k * eps::<T>() * b.to_f64().abs().max(1.0),
    )
}

/// Names every helper, so that none is dead code in a test file that uses only some.
#[test]
fn common_helpers_are_used() {
    let t = Table::read::<f64>();
    assert!(t.rows.len() > 100);
    assert!(Table::read::<f32>().rows.len() > 100);
    assert!(Table::read_file("exact.tsv").rows.len() > 500);
    assert!(within(num("1.5"), 2.0) && eps::<f32>() > eps::<f64>());
    assert_eq!(nums("-").len() + ints("-").len() + exact("-").len(), 0);
    assert_eq!(ints("2;3"), vec![2, 3]);
    assert_eq!(
        exact("-4;170141183460469231731687303715884105727"),
        vec![-4, i128::MAX]
    );
    let g = graph("3:0-1,1-2");
    assert_eq!(
        (g.order(), g.size(), graph("-").order(), graph("2:").size()),
        (3, 2, 0, 0)
    );
    let p = IntPoly::from_coefficients(&[1, 2]).unwrap();
    assert_eq!(poly(&p), vec![1, 2]);
    let tp = TuttePoly::from_coefficients(1, 1, &[0, 1, 1, 0]).unwrap();
    assert_eq!(tutte(&tp), vec![1, 1, 0, 1, 1, 0]);
    assert_eq!(one(7_u64), vec![7]);
    assert!(close(1.0_f64, 1.0, 0.0));
    finish("none", &[]);
    let r = replay_float::<f64, _>("adjacency_spectrum", |g, i| {
        spectrum(
            g,
            i,
            ricemath_graph_invariants::spectrum::adjacency_spectrum::<f64>,
        )
    });
    assert!(r.rows > 0 && r.worst >= 0.0);
    let e = replay_exact("spanning_tree_count", |g, _| {
        ricemath_graph_invariants::trees::spanning_tree_count(g).map(one)
    });
    assert!(e.rows > 0);
    assert_eq!(Report::default().rows, 0);
    assert!(max_diff(&[1.0], &[]).is_infinite());
    assert!(error_ok::<()>(
        "NoValue",
        &Err(Error::NoValue { reason: "x" })
    ));
}
