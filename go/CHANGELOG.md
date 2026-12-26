# Changelog

This file follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Each release is the git tag `go/v<version>`. The tag form is `go/vX.Y.Z`.
The Go version number is the version of the Rust crate that it ports.
Version v0 makes no stability promise.

## [0.2.0]

Not yet tagged. The release tag is `go/v0.2.0`.

### Changed

Receivers are now pointers (gocritic hugeParam; owner decision 2026-12-18):

- `Graph`: `Order`, `Size`, `HasEdge`, `Neighbors`, `Degree`, `VertexSet`, `Complement`, `Edges`, `WithoutEdge`, `WithEdge`, `WithoutVertex`, `Contract`. The editing methods still return a modified copy and leave the receiver unchanged.
- `IntPoly`: `Coefficients`, `Coefficient`, `Degree`, `Evaluate`.
- `TuttePoly`: `Coefficient`, `XDegree`, `YDegree`, `Evaluate`.

## [0.1.2]

### Added

- First Go release.
- Simple undirected graphs with at most 32 vertices, graph builders and edits.
- Adjacency, Laplacian, signless Laplacian and normalized Laplacian spectra
  in `float32` and `float64`.
- Characteristic polynomials for adjacency, Laplacian, signless Laplacian,
  distance and Seidel matrices, plus walk and closed walk counts.
- Chromatic polynomials and numbers, line graphs, chromatic indices,
  acyclic orientation counts and proper colouring counts.
- Labeled and unlabeled graph, tree and forest counts, including rooted trees,
  connected graphs, even graphs and bicoloured graphs.
- Independence, clique, domination and matching polynomials and numbers,
  independent domination, vertex and edge covers, perfect and maximum
  matchings, and the Hosoya index.
- Components, diameter, radius, Wiener index, girth, triangles, eccentricity,
  center, periphery, bipartiteness, odd girth, hyper-Wiener index,
  degree distance and Gutman index.
- Spanning tree counts and Tutte, flow and reliability polynomials.
- `Graph`, `Edges`, `Float`, `IntPoly`, `TuttePoly`, checked integer arithmetic,
  sentinel errors, detail errors, generated fixture tests and examples.
- Optional cgo tests in a repository clone with the `ricemath_capi` tag.

Release tag: `go/v0.1.2`.
