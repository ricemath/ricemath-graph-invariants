//! The replay helpers accept the oracle and reject wrong results: each `should_panic` test
//! gives a helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helpers the fixture values themselves (no function of the crate), so
//! they prove that the fixtures are consistent with the helpers, for every function of the
//! plan.

#[cfg(test)]
mod common;

use std::collections::HashMap;

use common::Table;
use ricemath_graph_invariants::spectrum::adjacency_spectrum;
use ricemath_graph_invariants::trees::spanning_tree_count;
use ricemath_graph_invariants::{Error, Float, Graph};

#[test]
#[should_panic(expected = "failed rows")]
fn float_replay_rejects_a_value_off_by_a_small_factor() {
    common::replay_float::<f64, _>("adjacency_spectrum", |g, i| {
        let v = common::spectrum(g, i, adjacency_spectrum::<f64>)?;
        Ok(v.iter().map(|x| x * (1.0 + 1e-12)).collect())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn float_replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay_float::<f32, _>("adjacency_spectrum", |g, i| {
        let v = common::spectrum(g, i, adjacency_spectrum::<f32>)?;
        Ok(v.iter().map(|x| x * (1.0 + 1e-5)).collect())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn float_replay_rejects_a_missing_input_check() {
    common::replay_float::<f64, _>("adjacency_spectrum", |g, _| {
        common::spectrum(g, &[g.order()], adjacency_spectrum::<f64>)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn float_replay_rejects_a_result_of_the_wrong_length() {
    common::replay_float::<f64, _>("adjacency_spectrum", |g, i| {
        let mut v = common::spectrum(g, i, adjacency_spectrum::<f64>)?;
        v.push(0.0);
        Ok(v)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn exact_replay_rejects_an_off_by_one_count() {
    common::replay_exact("spanning_tree_count", |g, _| {
        spanning_tree_count(g).map(|v| common::one(v + 1))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn exact_replay_rejects_a_value_for_an_error_row() {
    common::replay_exact("spanning_tree_count", |g, _| {
        Ok(common::one(spanning_tree_count(g).unwrap_or(0)))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn exact_replay_rejects_a_wrong_error_name() {
    common::replay_exact("tutte_polynomial", |_, _| {
        Err(Error::InvalidInput {
            name: "edges",
            reason: "test",
        })
    });
}

type Key = (String, String, String);

/// The fixture result of each row, by (function, graph, ints).
struct Oracle {
    map: HashMap<Key, Result<Vec<String>, String>>,
}

impl Oracle {
    fn new(t: &Table) -> Self {
        let (f, g, i, e, o) = (
            t.col("function"),
            t.col("graph"),
            t.col("ints"),
            t.col("error"),
            t.col("o"),
        );
        let mut map = HashMap::new();
        for r in &t.rows {
            let want = if r[e] == "-" {
                Ok(if r[o] == "-" {
                    Vec::new()
                } else {
                    r[o].split(';').map(str::to_string).collect()
                })
            } else {
                Err(r[e].clone())
            };
            map.insert((r[f].clone(), r[g].clone(), r[i].clone()), want);
        }
        Self { map }
    }

    fn get(&self, function: &str, g: &Graph, ints: &[usize]) -> Result<Vec<String>, Error> {
        let graph = if g.order() == 0 && function.ends_with("count") && !ints.is_empty() {
            "-".to_string()
        } else {
            let edges: Vec<String> = g.edges().map(|[u, v]| format!("{u}-{v}")).collect();
            format!("{}:{}", g.order(), edges.join(","))
        };
        let ints = if ints.is_empty() {
            "-".to_string()
        } else {
            ints.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(";")
        };
        match self
            .map
            .get(&(function.to_string(), graph.clone(), ints.clone()))
        {
            Some(Ok(x)) => Ok(x.clone()),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: Box::leak(name.to_string().into_boxed_str()),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("no fixture row {function} {graph} {ints}"),
        }
    }
}

fn names(t: &Table) -> Vec<String> {
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn exact_helper_accepts_the_oracle() {
    let t = Table::read_file("exact.tsv");
    let oracle = Oracle::new(&t);
    let mut rows = 0;
    for function in names(&t) {
        let r = common::replay_exact(&function, |g, i| {
            oracle
                .get(&function, g, i)
                .map(|v| v.iter().map(|s| s.parse().unwrap()).collect())
        });
        rows += r.rows;
    }
    assert_eq!(rows, t.rows.len());
}

fn float_helper_accepts_the_oracle<T: Float>() {
    let t = Table::read::<T>();
    let oracle = Oracle::new(&t);
    let mut rows = 0;
    for function in names(&t) {
        let r = common::replay_float::<T, _>(&function, |g, i| {
            oracle
                .get(&function, g, i)
                .map(|v| v.iter().map(|s| T::from_f64(common::num(s))).collect())
        });
        rows += r.rows;
        // The f64 file holds the oracle as f64 values; the rounding to f32 is half a unit.
        assert!(r.worst <= 0.5, "{function}: {}", r.worst);
    }
    assert_eq!(rows, t.rows.len());
}

#[test]
fn float_helper_accepts_the_f64_oracle() {
    float_helper_accepts_the_oracle::<f64>();
}

#[test]
fn float_helper_accepts_the_f32_oracle() {
    float_helper_accepts_the_oracle::<f32>();
}

/// Runs `f` and returns its panic message, or `None` when it does not panic.
fn panic_text<F: FnOnce() + std::panic::UnwindSafe>(f: F) -> Option<String> {
    std::panic::catch_unwind(f).err().map(|e| {
        e.downcast_ref::<String>()
            .cloned()
            .or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_string()))
            .unwrap_or_default()
    })
}

/// The value rows of `function` in `t` with a value in the column `route`: (graph, ints, value).
fn route_rows(t: &Table, function: &str, route: &str) -> Vec<(String, String, String)> {
    let (f, g, i, e, c) = (
        t.col("function"),
        t.col("graph"),
        t.col("ints"),
        t.col("error"),
        t.col(route),
    );
    t.rows
        .iter()
        .filter(|r| r[f] == function && r[e] == "-" && r[c] != "-")
        .map(|r| (r[g].clone(), r[i].clone(), r[c].clone()))
        .collect()
}

/// The input key of a replay call: (graph, ints) as `common::graph` and `common::ints` read them.
fn key(g: &Graph, ints: &[usize]) -> (Vec<[usize; 2]>, usize, Vec<usize>) {
    (g.edges().collect(), g.order(), ints.to_vec())
}

/// For each function of `exact.tsv`, feeds `replay_exact` the oracle on every row but one; on
/// that row it feeds the route value with its first integer changed by 1. The replay must fail
/// on exactly that row and name the route.
fn exact_route_mutation_is_rejected(route: &str, label: &str, min: usize) {
    let t = Table::read_file("exact.tsv");
    let oracle = Oracle::new(&t);
    let mut checked = 0;
    for function in names(&t) {
        let Some((g, i, v)) = route_rows(&t, &function, route).into_iter().next() else {
            continue;
        };
        let target = key(&common::graph(&g), &common::ints(&i));
        let msg = panic_text(std::panic::AssertUnwindSafe(|| {
            common::replay_exact(&function, |g, ints| {
                if key(g, ints) == target {
                    let mut y = common::exact(&v);
                    match y.first_mut() {
                        Some(x) => *x = x.wrapping_add(1),
                        None => y.push(1),
                    }
                    return Ok(y);
                }
                oracle
                    .get(&function, g, ints)
                    .map(|v| v.iter().map(|s| s.parse().unwrap()).collect())
            });
        }))
        .unwrap_or_else(|| panic!("{function}: mutated route {route} accepted"));
        assert!(
            msg.contains(" failed rows") && msg.contains(label),
            "{function}: {msg}"
        );
        checked += 1;
    }
    assert!(checked >= min, "{checked} functions");
}

#[test]
fn exact_replay_rejects_each_mutated_route_o_value() {
    exact_route_mutation_is_rejected("o", "route O:", 20);
}

#[test]
fn exact_replay_rejects_each_mutated_route_x_value() {
    exact_route_mutation_is_rejected("x", "route X:", 10);
}

/// As [`exact_route_mutation_is_rejected`] for the spectra of `values.tsv` (f64): the first
/// value of the route moves by 1e-6 * (1 + |v|), far over every bound of the file.
fn float_route_mutation_is_rejected(route: &str, label: &str) {
    let t = Table::read::<f64>();
    let oracle = Oracle::new(&t);
    let mut checked = 0;
    for function in names(&t) {
        let Some((g, i, v)) = route_rows(&t, &function, route).into_iter().next() else {
            continue;
        };
        let target = key(&common::graph(&g), &common::ints(&i));
        let msg = panic_text(std::panic::AssertUnwindSafe(|| {
            common::replay_float::<f64, _>(&function, |g, ints| {
                if key(g, ints) == target {
                    let mut y = common::nums(&v);
                    if let Some(x) = y.first_mut() {
                        *x += 1e-6 * (1.0 + x.abs());
                    }
                    return Ok(y);
                }
                oracle
                    .get(&function, g, ints)
                    .map(|v| v.iter().map(|s| common::num(s)).collect())
            });
        }))
        .unwrap_or_else(|| panic!("{function}: mutated route {route} accepted"));
        assert!(
            msg.contains(" failed rows") && msg.contains(label),
            "{function}: {msg}"
        );
        checked += 1;
    }
    assert!(checked >= 4, "{checked} functions");
}

#[test]
fn float_replay_rejects_each_mutated_route_o_value() {
    float_route_mutation_is_rejected("o", "route O:");
}

#[test]
fn float_replay_rejects_each_mutated_route_x_value() {
    float_route_mutation_is_rejected("x", "route X:");
}

/// Route S replay: on each fresh row of `spanning_tree_count` and `adjacency_spectrum` with a
/// route S value, the crate result equals S (count) or is within 1e-9 * scale of S (spectrum).
/// `mutate` names the route S row whose value is changed before the comparison.
fn replay_route_s(mutate: Option<usize>) {
    let mut failures = Vec::new();
    let mut rows = 0;
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(3)
    {
        let c: Vec<&str> = line.split('\t').collect();
        if c[9] == "-" || c[4] != "-" {
            continue;
        }
        let hit = mutate == Some(rows);
        match c[0] {
            "spanning_tree_count" => {
                let mut s: u128 = c[9].parse().unwrap();
                if hit {
                    s += 1;
                }
                if spanning_tree_count(&common::graph(c[2])) != Ok(s) {
                    failures.push(format!("{} {}: route S: {}", c[0], c[1], c[9]));
                }
            }
            "adjacency_spectrum" => {
                let mut s = common::nums(c[9]);
                if hit {
                    if let Some(x) = s.first_mut() {
                        *x += 1e-6 * (1.0 + x.abs());
                    }
                }
                let g = common::graph(c[2]);
                let y = common::spectrum(&g, &[g.order()], adjacency_spectrum::<f64>).unwrap();
                let scale = s.iter().fold(1.0_f64, |a, b| a.max(b.abs()));
                let ok = y.len() == s.len()
                    && y.iter()
                        .zip(&s)
                        .all(|(a, b)| common::within((a - b).abs(), 1e-9 * scale));
                if !ok {
                    failures.push(format!("{} {}: route S: {}", c[0], c[1], c[9]));
                }
            }
            _ => continue,
        }
        rows += 1;
    }
    assert!(rows >= 6, "{rows} route S rows");
    if let Some(m) = mutate {
        assert!(m < rows, "no route S row {m}");
    }
    common::finish("fresh_points.tsv", &failures);
}

#[test]
fn route_s_replay_rejects_each_mutated_value() {
    replay_route_s(None);
    let mut m = 0;
    while let Some(msg) = panic_text(move || replay_route_s(Some(m))) {
        if msg.starts_with("no route S row") {
            break;
        }
        assert!(
            msg.contains(": 1 failed rows") && msg.contains("route S:"),
            "{msg}"
        );
        m += 1;
    }
    assert!(m >= 6, "{m} mutations");
}

/// Route P: the trace identities `sum l = 0` and `sum l^2 = 2 * size` of the adjacency
/// spectrum, on every full-length value row of `adjacency_spectrum` in `values.tsv`.
/// `mutate` names the row whose crate result is changed by 1e-6 before the check.
fn replay_route_p(mutate: Option<usize>) {
    let t = Table::read::<f64>();
    let mut failures = Vec::new();
    let mut rows = 0;
    for (g, i, _) in route_rows(&t, "adjacency_spectrum", "o") {
        let graph = common::graph(&g);
        let mut y =
            common::spectrum(&graph, &common::ints(&i), adjacency_spectrum::<f64>).unwrap();
        if y.is_empty() || y.len() != graph.order() {
            continue;
        }
        if mutate == Some(rows) {
            if let Some(x) = y.first_mut() {
                *x += 1e-6;
            }
        }
        let n = f64::from(u32::try_from(graph.order()).unwrap());
        let m = f64::from(u32::try_from(graph.size()).unwrap());
        let bound = 1e-12 * (1.0 + n) * (1.0 + m);
        let s1: f64 = y.iter().sum();
        let s2: f64 = y.iter().map(|x| x * x).sum();
        if !common::within(s1.abs(), bound) || !common::within((s2 - 2.0 * m).abs(), bound) {
            failures.push(format!("{g}: route P: sum {s1:e}, sum of squares {s2:e}"));
        }
        rows += 1;
    }
    assert!(rows >= 6, "{rows} route P rows");
    if let Some(m) = mutate {
        assert!(m < rows, "no route P row {m}");
    }
    common::finish("values.tsv", &failures);
}

#[test]
fn route_p_replay_rejects_each_mutated_value() {
    replay_route_p(None);
    let mut m = 0;
    while let Some(msg) = panic_text(move || replay_route_p(Some(m))) {
        if msg.starts_with("no route P row") {
            break;
        }
        assert!(
            msg.contains(": 1 failed rows") && msg.contains("route P:"),
            "{msg}"
        );
        m += 1;
    }
    assert!(m >= 6, "{m} mutations");
}
