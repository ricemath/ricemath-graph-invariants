//! Exact replay and family identities for distance and cycle invariants.
#[cfg(test)]
mod common;

use ricemath_graph_invariants::metric::{
    component_count, diameter, girth, radius, triangle_count, wiener_index,
};
use ricemath_graph_invariants::{Error, Graph};

#[test]
fn replay_components() {
    let r = common::replay_exact("component_count", |g, _| {
        Ok(common::one(component_count(g)))
    });
    assert_eq!((r.rows, r.error_rows), (51, 0));
}

#[test]
fn replay_diameter() {
    let r = common::replay_exact("diameter", |g, _| diameter(g).map(common::one));
    assert_eq!((r.rows, r.error_rows), (51, 6));
}

#[test]
fn replay_radius() {
    let r = common::replay_exact("radius", |g, _| radius(g).map(common::one));
    assert_eq!((r.rows, r.error_rows), (51, 6));
}

#[test]
fn replay_wiener() {
    let r = common::replay_exact("wiener_index", |g, _| wiener_index(g).map(common::one));
    assert_eq!((r.rows, r.error_rows), (51, 6));
}

#[test]
fn replay_girth() {
    let r = common::replay_exact("girth", |g, _| girth(g).map(common::one));
    assert_eq!((r.rows, r.error_rows), (51, 13));
}

#[test]
fn replay_triangles() {
    let r = common::replay_exact("triangle_count", |g, _| Ok(common::one(triangle_count(g))));
    assert_eq!((r.rows, r.error_rows), (51, 0));
}

#[test]
fn path_identities() -> Result<(), Error> {
    for n in 1..=32 {
        let g = Graph::path(n)?;
        let k = u64::try_from(n).unwrap();
        assert_eq!(diameter(&g)?, n - 1);
        assert_eq!(radius(&g)?, n / 2);
        assert_eq!(wiener_index(&g)?, (k * k * k - k) / 6);
        assert_eq!(component_count(&g), 1);
        assert_eq!(triangle_count(&g), 0);
        assert!(matches!(girth(&g), Err(Error::NoValue { .. })));
    }
    Ok(())
}

#[test]
fn cycle_and_complete_identities() -> Result<(), Error> {
    for n in 3..=32 {
        let cycle = Graph::cycle(n)?;
        assert_eq!(girth(&cycle)?, n);
        assert_eq!(diameter(&cycle)?, n / 2);
        let complete = Graph::complete(n)?;
        let k = u64::try_from(n).unwrap();
        assert_eq!(triangle_count(&complete), k * (k - 1) * (k - 2) / 6);
        assert_eq!(girth(&complete)?, 3);
    }
    let p = Graph::petersen();
    assert_eq!(girth(&p)?, 5);
    assert_eq!(diameter(&p)?, 2);
    assert_eq!(triangle_count(&p), 0);
    Ok(())
}

#[test]
fn eccentricity_bounds() -> Result<(), Error> {
    for g in [
        Graph::path(32)?,
        Graph::cycle(9)?,
        Graph::star(12)?,
        Graph::complete(8)?,
        Graph::petersen(),
    ] {
        let r = radius(&g)?;
        let d = diameter(&g)?;
        assert!(r <= d && d <= 2 * r);
    }
    Ok(())
}

#[test]
fn empty_and_disconnected_graphs() -> Result<(), Error> {
    for n in [0, 2, 32] {
        let g = Graph::empty(n)?;
        assert_eq!(component_count(&g), n);
        assert_eq!(triangle_count(&g), 0);
        assert!(matches!(diameter(&g), Err(Error::NoValue { .. })));
        assert!(matches!(radius(&g), Err(Error::NoValue { .. })));
        assert!(matches!(wiener_index(&g), Err(Error::NoValue { .. })));
        assert!(matches!(girth(&g), Err(Error::NoValue { .. })));
    }
    let g = Graph::cycle(5)?.with_edge(0, 2);
    assert_eq!(girth(&g)?, 3);
    let g = Graph::empty(8)?
        .with_edge(0, 1)
        .with_edge(4, 5)
        .with_edge(5, 6)
        .with_edge(4, 6);
    assert_eq!(component_count(&g), 5);
    assert_eq!(girth(&g)?, 3);
    assert_eq!(triangle_count(&g), 1);
    assert!(matches!(diameter(&g), Err(Error::NoValue { .. })));
    Ok(())
}
