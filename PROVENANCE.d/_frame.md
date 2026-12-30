# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle of the spectra (routes O and S) and the route S polynomials, imported by `tools/oracle/formulas.py` |
| sympy | 1.14.0 | BSD-3-Clause | documentation | route X values: `Matrix.charpoly`, `Matrix.det(method="bareiss")` |
| numpy | 2.3.5 | BSD-3-Clause | documentation | route X values (`linalg.eigvalsh`, `trace`), seeded random graphs, the float64 and float32 mirror of the Jacobi method (tolerance factors) |
| scipy | 1.16.3 | BSD-3-Clause | documentation | route X values: `sparse.csgraph.connected_components`, `sparse.csgraph.shortest_path` |
| Biggs, Algebraic Graph Theory; Godsil, Algebraic Combinatorics; Bondy and Murty, Graph Theory; Harary and Palmer, Graphical Enumeration; Golub and Van Loan, Matrix Computations | as published | books (cite) | text | the invariants, the counting formulas, the Jacobi method; not read for the seed (`read: none`) |
| Tutte (1954); Otter (1948) | as published | papers (cite) | text | the Tutte polynomial, the count of unlabeled trees; not read for the seed (`read: none`) |
| NetworkX | not installed | BSD-3-Clause | documentation | named by the plan as the oracle; not installed on the machine of the seed (checked 2026-12-01), not called, not read |
| petgraph, igraph, SageMath | not read | MIT OR Apache-2.0, GPL-2.0, GPL-2.0+ | nothing (petgraph: documentation) | named as other graph libraries (PLAN.md, overlap note); their code was not read; igraph and SageMath are GPL: do not read |
<!-- parts -->

The Rust code is written new from the mathematical definitions. The method details (the bitset graph,
the stop rule of the Jacobi method, the modular determinant with three primes, the overflow rules and
the limits of the enumerations) were written in the seed session and checked against the oracle and the
float mirror.

The Python packages were called for values with the system Python of the seed machine (3.14.4). Their
source was not read to write the Rust code or the mirror. The oracle environment `ricemath-oracles`
was not used: it has no sympy.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any
other GPL or LGPL code (also igraph and SageMath). Their existence may be named; their text and code may
not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library,
of Numerical Recipes, of NetworkX, of igraph, of SageMath or of petgraph while writing this repository.
Nothing was downloaded. Books and papers are cited with `read: none`.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
