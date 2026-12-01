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
