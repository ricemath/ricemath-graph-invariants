//! Replay and closed forms for the chromatic polynomial and the chromatic number.
#[cfg(test)]
mod common;

use ricemath_graph_invariants::chromatic::{chromatic_number, chromatic_polynomial};
use ricemath_graph_invariants::{Error, Graph};

#[test]
fn replay_chromatic_polynomial() {
    let r = common::replay_exact("chromatic_polynomial", |g, _| {
        Ok(common::poly(&chromatic_polynomial(g)))
    });
    assert_eq!((r.rows, r.error_rows), (32, 0));
}

#[test]
fn replay_chromatic_number() {
    let r = common::replay_exact("chromatic_number", |g, _| {
        Ok(common::one(chromatic_number(g)))
    });
    assert_eq!((r.rows, r.error_rows), (32, 0));
}

/// `P` agrees with `at` at `k = 0, 1, ..., n`, which fixes a monic polynomial of degree `n`.
fn agrees(g: &Graph, at: impl Fn(i128) -> i128) -> Result<(), Error> {
    let p = chromatic_polynomial(g);
    let n = g.order();
    assert_eq!(p.degree(), n);
    assert_eq!(p.coefficient(n), 1);
    for k in 0..=n {
        let x = i128::try_from(k).unwrap();
        assert_eq!(p.evaluate(x)?, at(x));
    }
    Ok(())
}

fn complete_value(n: usize, k: i128) -> i128 {
    let mut value = 1_i128;
    for i in 0..n {
        let shift = i128::try_from(i).unwrap();
        value *= k - shift;
    }
    value
}

fn cycle_value(n: usize, k: i128) -> i128 {
    let base = k - 1;
    let mut pow = 1_i128;
    for _ in 0..n {
        pow *= base;
    }
    let sign = if n % 2 == 0 { 1 } else { -1 };
    pow + sign * base
}

fn path_value(n: usize, k: i128) -> i128 {
    let mut value = k;
    let base = k - 1;
    for _ in 1..n {
        value *= base;
    }
    value
}

#[test]
fn complete_is_falling_factorial() -> Result<(), Error> {
    for n in 1..=7 {
        let g = Graph::complete(n)?;
        agrees(&g, |k| complete_value(n, k))?;
    }
    Ok(())
}

#[test]
fn cycle_closed_form() -> Result<(), Error> {
    for n in 3..=9 {
        let g = Graph::cycle(n)?;
        agrees(&g, |k| cycle_value(n, k))?;
    }
    Ok(())
}

#[test]
fn path_is_tree_polynomial() -> Result<(), Error> {
    for n in 1..=10 {
        let g = Graph::path(n)?;
        agrees(&g, |k| path_value(n, k))?;
    }
    Ok(())
}

/// Proper colourings of `g` with `colours` colours, by enumerating every assignment.
fn proper_colourings(g: &Graph, colours: usize) -> i128 {
    let n = g.order();
    if colours == 0 {
        return if n == 0 { 1 } else { 0 };
    }
    let c = i128::try_from(colours).unwrap();
    let mut ways = 1_i128;
    for _ in 0..n {
        ways *= c;
    }
    let mut count = 0_i128;
    let mut mask = 0_i128;
    while mask < ways {
        let mut rest = mask;
        let mut color = [0_i128; 32];
        for slot in color.iter_mut().take(n) {
            *slot = rest % c;
            rest /= c;
        }
        let proper = g.edges().all(|[u, v]| color.get(u) != color.get(v));
        if proper {
            count += 1;
        }
        mask += 1;
    }
    count
}

#[test]
fn polynomial_matches_colouring_count() -> Result<(), Error> {
    let graphs = [
        Graph::path(4)?,
        Graph::cycle(5)?,
        Graph::path(4)?.with_edge(0, 2),
    ];
    for g in &graphs {
        let p = chromatic_polynomial(g);
        for k in 0..=4 {
            let x = i128::try_from(k).unwrap();
            assert_eq!(p.evaluate(x)?, proper_colourings(g, k));
        }
    }
    Ok(())
}

#[test]
fn chromatic_numbers_of_named_graphs() -> Result<(), Error> {
    assert_eq!(chromatic_number(&Graph::petersen()), 3);
    assert_eq!(chromatic_number(&Graph::wheel(6)?), 4);
    assert_eq!(chromatic_number(&Graph::complete_bipartite(3, 4)?), 2);
    assert_eq!(chromatic_number(&Graph::empty(5)?), 1);
    assert_eq!(chromatic_number(&Graph::empty(0)?), 0);
    Ok(())
}
