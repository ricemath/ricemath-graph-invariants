//! Tests of the four spectra (seed): the replay of every fixture row with the routes O and X,
//! and the route P properties.

#[cfg(test)]
mod common;

use ricemath_graph_invariants::spectrum::{
    adjacency_spectrum, laplacian_spectrum, normalized_laplacian_spectrum,
    signless_laplacian_spectrum,
};
use ricemath_graph_invariants::{Error, Float, Graph};

fn replay_all<T: Float>() -> [(usize, usize); 4] {
    let r = [
        common::replay_float::<T, _>("adjacency_spectrum", |g, i| {
            common::spectrum(g, i, adjacency_spectrum::<T>)
        }),
        common::replay_float::<T, _>("laplacian_spectrum", |g, i| {
            common::spectrum(g, i, laplacian_spectrum::<T>)
        }),
        common::replay_float::<T, _>("signless_laplacian_spectrum", |g, i| {
            common::spectrum(g, i, signless_laplacian_spectrum::<T>)
        }),
        common::replay_float::<T, _>("normalized_laplacian_spectrum", |g, i| {
            common::spectrum(g, i, normalized_laplacian_spectrum::<T>)
        }),
    ];
    r.map(|x| (x.rows, x.error_rows))
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(53, 2); 4]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(53, 2); 4]);
}

fn spec(f: fn(&Graph, &mut [f64]) -> Result<usize, Error>, g: &Graph) -> Vec<f64> {
    common::spectrum(g, &[g.order()], f).unwrap()
}

/// Route P: the trace and the sum of squares of the adjacency spectrum; the Petersen
/// spectrum; a bipartite spectrum is symmetric about 0; the cycle gives `2 cos(2 pi k / n)`.
#[test]
fn adjacency_properties() {
    for g in [
        Graph::petersen(),
        Graph::hypercube(4).unwrap(),
        Graph::grid(3, 5).unwrap(),
        Graph::wheel(9).unwrap(),
    ] {
        let ev = spec(adjacency_spectrum, &g);
        let sum: f64 = ev.iter().sum();
        let sq: f64 = ev.iter().map(|x| x * x).sum();
        assert!(sum.abs() < 1e-12, "{g:?}");
        let m = f64::from(u32::try_from(g.size()).unwrap());
        assert!(common::close(sq, 2.0 * m, 256.0), "{g:?}");
    }
    let p = spec(adjacency_spectrum, &Graph::petersen());
    let want = [-2.0, -2.0, -2.0, -2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 3.0];
    assert!(p.iter().zip(want).all(|(a, b)| common::close(*a, b, 64.0)));
    let b = spec(adjacency_spectrum, &Graph::grid(4, 4).unwrap());
    assert!(
        b.iter()
            .zip(b.iter().rev())
            .all(|(x, y)| (x + y).abs() < 1e-13)
    );
    let n = 9;
    let c = spec(adjacency_spectrum, &Graph::cycle(n).unwrap());
    let mut want: Vec<f64> = (0..n)
        .map(|k| {
            let k = f64::from(u32::try_from(k).unwrap());
            2.0 * (2.0 * core::f64::consts::PI * k / 9.0).cos()
        })
        .collect();
    want.sort_by(f64::total_cmp);
    assert!(c.iter().zip(&want).all(|(a, b)| (a - b).abs() < 1e-14));
}

/// Route P: Laplacian zero multiplicity is the component count; L and Q agree on a bipartite
/// graph; the normalized spectrum lies in `[0, 2]`; the matrix-tree theorem.
#[test]
fn laplacian_properties() {
    let g = Graph::from_edges(7, &[[0, 1], [1, 2], [3, 4], [4, 5], [5, 3]]).unwrap();
    let l = spec(laplacian_spectrum, &g);
    assert_eq!(l.iter().filter(|x| x.abs() < 1e-12).count(), 3);
    let q = Graph::hypercube(3).unwrap();
    let (lq, sq) = (
        spec(laplacian_spectrum, &q),
        spec(signless_laplacian_spectrum, &q),
    );
    assert!(lq.iter().zip(&sq).all(|(a, b)| (a - b).abs() < 1e-13));
    for g in [
        Graph::petersen(),
        Graph::star(7).unwrap(),
        Graph::cycle(5).unwrap(),
        g,
    ] {
        let nl = spec(normalized_laplacian_spectrum, &g);
        assert!(nl.iter().all(|x| *x > -1e-14 && *x < 2.0 + 1e-14), "{g:?}");
    }
    let p = spec(laplacian_spectrum, &Graph::petersen());
    let trees: f64 = p.iter().skip(1).product::<f64>() / 10.0;
    assert!((trees - 2000.0).abs() < 1e-9);
    let f = spec(laplacian_spectrum, &Graph::complete(5).unwrap());
    assert!(f.iter().skip(1).all(|x| (x - 5.0).abs() < 1e-14));
}

/// Route P: f32 agrees with f64; a short output slice is an error; extra room is untouched.
#[test]
fn types_and_slices() {
    let g = Graph::petersen();
    let mut a = [0.0_f32; 10];
    let mut b = [0.0_f64; 10];
    assert_eq!(laplacian_spectrum(&g, &mut a), Ok(10));
    assert_eq!(laplacian_spectrum(&g, &mut b), Ok(10));
    assert!(
        a.iter()
            .zip(&b)
            .all(|(x, y)| (f64::from(*x) - y).abs() < 1e-5)
    );
    let mut short = [0.0_f64; 9];
    assert!(matches!(
        adjacency_spectrum(&g, &mut short),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let mut long = [7.0_f64; 12];
    assert_eq!(adjacency_spectrum(&g, &mut long), Ok(10));
    assert!(common::close(long[11], 7.0, 0.0));
}
