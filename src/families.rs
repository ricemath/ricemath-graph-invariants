//! The numbers of graphs and trees on `n` vertices, labeled and unlabeled.
//!
//! Status: implemented. Row `GRAPH-FAMILY-COUNTS` wrote this module and its test file `tests/families.rs`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn labeled_graph_count(n: usize) -> Result<u128, Error>
//! pub fn connected_labeled_graph_count(n: usize) -> Result<u128, Error>
//! pub fn labeled_tree_count(n: usize) -> Result<u128, Error>
//! pub fn unlabeled_graph_count(n: usize) -> Result<u128, Error>
//! pub fn unlabeled_tree_count(n: usize) -> Result<u128, Error>
//! ```
//!
//! Inputs and output: `n` vertices, `n = 0` gives 1 in every function (as in the OEIS
//! sequences A006125, A001187, A000272, A000088, A000055). The largest `n` of each function is
//! fixed (the result and every intermediate value of the method below fit `u128`):
//! `labeled_graph_count` 16, `connected_labeled_graph_count` 16, `labeled_tree_count` 28,
//! `unlabeled_graph_count` 16, `unlabeled_tree_count` 84. A larger `n` is
//! `Error::InvalidInput` with the name `"n"`.
//!
//! Method (checked `u128` arithmetic; an overflow cannot happen inside the limits):
//!
//! ```text
//! labeled_graph_count:            g_n = 2^(n (n-1) / 2)
//! connected_labeled_graph_count:  c_n = g_n - sum_{k=1}^{n-1} C(n-1, k-1) c_k g_(n-k)
//! labeled_tree_count:             n^(n-2) (1 for n = 0, 1)
//! unlabeled_graph_count:          (sum over the partitions lambda of n of
//!                                   (n! / z_lambda) 2^(e(lambda))) / n!,
//!     z_lambda = prod_k k^(m_k) m_k!, e(lambda) = sum_i floor(l_i / 2) + sum_{i<j} gcd(l_i, l_j)
//!     (partitions in decreasing lexicographic order; the running sum stays below 2^128 for n <= 16)
//! unlabeled_tree_count:           rooted trees r_1 = 1,
//!     r_(m+1) = (sum_{k=1}^{m} (sum_{d | k} d r_d) r_(m-k+1)) / m;
//!     t_n = r_n - (sum_{i=1}^{n-1} r_i r_(n-i) - [n even] r_(n/2)) / 2
//! ```
//!
//! Use stack arrays for `c`, `r` and the partition (no allocation).

use crate::error::{Error, invalid, overflow};

/// Checks that `n` is at most `max`.
fn check_n(n: usize, max: usize) -> Result<(), Error> {
    if n > max {
        Err(invalid(
            "n",
            "n is above the largest value of this function",
        ))
    } else {
        Ok(())
    }
}

/// The entry `i` of `a`, or the overflow error when `i` is outside.
fn at(a: &[u128], i: usize) -> Result<u128, Error> {
    a.get(i).copied().ok_or_else(overflow)
}

/// Sets the entry `i` of `a`.
fn put(a: &mut [u128], i: usize, v: u128) -> Result<(), Error> {
    *a.get_mut(i).ok_or_else(overflow)? = v;
    Ok(())
}

/// The binomial coefficient `C(n, k)` with checked arithmetic.
fn binomial(n: usize, k: usize) -> Result<u128, Error> {
    let k = k.min(n.saturating_sub(k));
    let mut r: u128 = 1;
    for i in 0..k {
        let num = u128::try_from(n - i).map_err(|_| overflow())?;
        let den = u128::try_from(i + 1).map_err(|_| overflow())?;
        r = r.checked_mul(num).ok_or_else(overflow)? / den;
    }
    Ok(r)
}

/// The greatest common divisor.
fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// Tells you how many different graphs you can draw on `n` named vertices. Use it to count
/// all graphs when the names of the vertices matter.
///
/// The number of labeled graphs on `n` vertices, `2^(n (n-1) / 2)`; `n = 0` gives 1.
///
/// # Usage
///
/// Use this to count all simple undirected graphs on a fixed set of vertex labels.
/// `n` is a vertex count in `0..=16`; the result is exact.
/// Use [`unlabeled_graph_count`] when relabeling should count as the same graph,
/// or [`connected_labeled_graph_count`] for connected graphs.
/// The empty vertex set (`n = 0`) contributes one graph.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"n"` when `n` is above 16.
///
/// # Citation
///
/// Citation status from `spec/families.yaml` (copied; `read: none` means no source text was read):
/// - Harary, F. and Palmer, E. M., Graphical Enumeration (book; not read in the seed session); locator: `missing`; read: `none`.
/// - Otter, R., The number of trees (1948; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/families.md#labeled_graph_count`
/// - Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::labeled_graph_count;
///
/// let count = labeled_graph_count(4).unwrap();
/// assert_eq!(count, 64);
/// ```
///
/// # How it fits
///
/// The count is `2^(n (n-1) / 2)`. Call [`connected_labeled_graph_count`] for the connected
/// ones, [`unlabeled_graph_count`] to count each shape once, and [`labeled_tree_count`] for
/// the trees.
///
/// # See also
///
/// - [`connected_labeled_graph_count`]: restricts to connected graphs.
/// - [`unlabeled_graph_count`]: identifies graphs under relabeling.
/// - [`labeled_tree_count`]: restricts to trees.
pub fn labeled_graph_count(n: usize) -> Result<u128, Error> {
    check_n(n, 16)?;
    let e = n * n.saturating_sub(1) / 2;
    let e = u32::try_from(e).map_err(|_| overflow())?;
    2u128.checked_pow(e).ok_or_else(overflow)
}

/// Tells you how many of the graphs on `n` named vertices are in one piece. Use it to count
/// networks that stay joined.
///
/// The number of connected labeled graphs on `n` vertices,
/// `c_n = g_n - sum_{k=1}^{n-1} C(n-1, k-1) c_k g_(n-k)`; `n = 0` gives 1.
///
/// # Usage
///
/// Use this to count connected simple undirected graphs on fixed vertex labels;
/// use [`labeled_graph_count`] when disconnected graphs should also count.
/// `n` is a vertex count in `0..=16`; the result is exact.
/// By convention `n = 0` gives `1`; this counts a family rather than testing
/// connectivity of an individual graph.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"n"` when `n` is above 16.
///
/// # Citation
///
/// Citation status from `spec/families.yaml` (copied; `read: none` means no source text was read):
/// - Harary, F. and Palmer, E. M., Graphical Enumeration (book; not read in the seed session); locator: `missing`; read: `none`.
/// - Otter, R., The number of trees (1948; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/families.md#connected_labeled_graph_count`
/// - Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::connected_labeled_graph_count;
///
/// let count = connected_labeled_graph_count(4).unwrap();
/// assert_eq!(count, 38);
/// ```
///
/// # How it fits
///
/// Call [`labeled_graph_count`] for all graphs, [`labeled_tree_count`] for the connected
/// graphs with no cycle, and [`component_count`](crate::component_count) for the pieces of
/// one given graph.
///
/// # See also
///
/// - [`labeled_graph_count`]: includes disconnected graphs.
/// - [`labeled_tree_count`]: restricts to trees.
/// - [`component_count`](crate::component_count): counts components of a specific graph.
pub fn connected_labeled_graph_count(n: usize) -> Result<u128, Error> {
    check_n(n, 16)?;
    if n == 0 {
        return Ok(1);
    }
    let mut c = [0u128; 17];
    for m in 1..=n {
        let mut sum: u128 = 0;
        for k in 1..m {
            let term = binomial(m - 1, k - 1)?
                .checked_mul(at(&c, k)?)
                .and_then(|v| v.checked_mul(labeled_graph_count(m - k).ok()?))
                .ok_or_else(overflow)?;
            sum = sum.checked_add(term).ok_or_else(overflow)?;
        }
        let v = labeled_graph_count(m)?
            .checked_sub(sum)
            .ok_or_else(overflow)?;
        put(&mut c, m, v)?;
    }
    at(&c, n)
}

/// Tells you how many trees you can build on `n` named vertices. Use it to count trees when
/// the names of the vertices matter.
///
/// The number of labeled trees on `n` vertices, `n^(n-2)` (1 for `n` = 0 and 1).
///
/// # Usage
///
/// Use this to count trees on a fixed set of vertex labels; use
/// [`unlabeled_tree_count`] when trees that differ only by relabeling count once.
/// `n` is a vertex count in `0..=28`; the result is exact.
/// For `n = 0` and `n = 1` the result is `1`; the formula `n^(n-2)` applies
/// only for `n >= 2`. This counts a family rather than spanning trees of a graph.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"n"` when `n` is above 28.
///
/// # Citation
///
/// Citation status from `spec/families.yaml` (copied; `read: none` means no source text was read):
/// - Harary, F. and Palmer, E. M., Graphical Enumeration (book; not read in the seed session); locator: `missing`; read: `none`.
/// - Otter, R., The number of trees (1948; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/families.md#labeled_tree_count`
/// - Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: formula
/// - Gap: no source was read (read: none); the method is named in Harary and Palmer; closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::labeled_tree_count;
///
/// let count = labeled_tree_count(5).unwrap();
/// assert_eq!(count, 125);
/// ```
///
/// # How it fits
///
/// The count is given by [Cayley's
/// formula](https://en.wikipedia.org/wiki/Cayley%27s_formula). Call
/// [`unlabeled_tree_count`] to count each shape once.
/// [`spanning_tree_count`](crate::spanning_tree_count) of a complete graph gives the same
/// number.
///
/// # See also
///
/// - [`unlabeled_tree_count`]: counts tree shapes without vertex labels.
/// - [`connected_labeled_graph_count`]: includes connected graphs with cycles.
/// - [`spanning_tree_count`](crate::spanning_tree_count): counts trees spanning a specific graph.
pub fn labeled_tree_count(n: usize) -> Result<u128, Error> {
    check_n(n, 28)?;
    if n < 2 {
        return Ok(1);
    }
    let base = u128::try_from(n).map_err(|_| overflow())?;
    let e = u32::try_from(n - 2).map_err(|_| overflow())?;
    base.checked_pow(e).ok_or_else(overflow)
}

/// Tells you how many graphs on `n` vertices are different when you ignore the names of the
/// vertices. Use it to count the shapes of graphs.
///
/// The number of unlabeled graphs on `n` vertices (Polya's count over the cycle types of
/// the symmetric group); `n = 0` gives 1.
///
/// # Usage
///
/// Use this to count simple undirected graphs up to isomorphism, so relabeling
/// vertices does not produce a new graph. Use [`labeled_graph_count`] when
/// vertex labels distinguish graphs. `n` is a vertex count in `0..=16`;
/// the result is exact and includes disconnected graphs.
/// The empty vertex set (`n = 0`) contributes one graph.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"n"` when `n` is above 16.
///
/// # Citation
///
/// Citation status from `spec/families.yaml` (copied; `read: none` means no source text was read):
/// - Harary, F. and Palmer, E. M., Graphical Enumeration (book; not read in the seed session); locator: `missing`; read: `none`.
/// - Otter, R., The number of trees (1948; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/families.md#unlabeled_graph_count`
/// - Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: formula
/// - Gap: no source was read (read: none); the method is named in Harary and Palmer; closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::unlabeled_graph_count;
///
/// let count = unlabeled_graph_count(4).unwrap();
/// assert_eq!(count, 11);
/// ```
///
/// # How it fits
///
/// The method is [Pólya's
/// counting](https://en.wikipedia.org/wiki/P%C3%B3lya_enumeration_theorem). Call
/// [`labeled_graph_count`] for the count with names, and [`unlabeled_tree_count`] for the
/// trees only.
///
/// # See also
///
/// - [`labeled_graph_count`]: distinguishes vertex labels.
/// - [`unlabeled_tree_count`]: restricts to trees.
pub fn unlabeled_graph_count(n: usize) -> Result<u128, Error> {
    check_n(n, 16)?;
    if n == 0 {
        return Ok(1);
    }
    let mut fact: u128 = 1;
    for i in 1..=n {
        fact = fact
            .checked_mul(u128::try_from(i).map_err(|_| overflow())?)
            .ok_or_else(overflow)?;
    }
    let mut parts = [0usize; 16];
    if let Some(first) = parts.first_mut() {
        *first = n;
    }
    let mut len = 1usize;
    let mut total: u128 = 0;
    loop {
        let active = parts.get(..len).ok_or_else(overflow)?;
        // z = prod k^(m_k) m_k!, built run by run (parts are in decreasing order).
        let mut z: u128 = 1;
        let mut run = 0u128;
        let mut previous = 0usize;
        for &l in active {
            if l == previous {
                run += 1;
            } else {
                run = 1;
                previous = l;
            }
            let factor = u128::try_from(l)
                .map_err(|_| overflow())?
                .checked_mul(run)
                .ok_or_else(overflow)?;
            z = z.checked_mul(factor).ok_or_else(overflow)?;
        }
        let mut e = 0usize;
        for (i, &a) in active.iter().enumerate() {
            e += a / 2;
            for &b in active.iter().skip(i + 1) {
                e += gcd(a, b);
            }
        }
        let e = u32::try_from(e).map_err(|_| overflow())?;
        let term = (fact / z)
            .checked_mul(2u128.checked_pow(e).ok_or_else(overflow)?)
            .ok_or_else(overflow)?;
        total = total.checked_add(term).ok_or_else(overflow)?;
        // Next partition in decreasing lexicographic order.
        let Some(i) = active.iter().rposition(|&p| p > 1) else {
            break;
        };
        let mut rem = len - i;
        let v = active.get(i).copied().ok_or_else(overflow)? - 1;
        len = i + 1;
        if let Some(slot) = parts.get_mut(i) {
            *slot = v;
        }
        while rem > 0 {
            let p = v.min(rem);
            if let Some(slot) = parts.get_mut(len) {
                *slot = p;
            } else {
                return Err(overflow());
            }
            len += 1;
            rem -= p;
        }
    }
    Ok(total / fact)
}

/// Rooted-tree counts through `n`, shared with the free-tree formula.
fn rooted_counts(n: usize) -> Result<[u128; 85], Error> {
    let mut r = [0u128; 85];
    // s[k] = sum over d | k of d r_d.
    let mut s = [0u128; 85];
    put(&mut r, 1, 1)?;
    for m in 1..n {
        let mut sk: u128 = 0;
        for d in 1..=m {
            if m % d == 0 {
                let dd = u128::try_from(d).map_err(|_| overflow())?;
                sk = sk
                    .checked_add(dd.checked_mul(at(&r, d)?).ok_or_else(overflow)?)
                    .ok_or_else(overflow)?;
            }
        }
        put(&mut s, m, sk)?;
        let mut sum: u128 = 0;
        for k in 1..=m {
            let term = at(&s, k)?
                .checked_mul(at(&r, m - k + 1)?)
                .ok_or_else(overflow)?;
            sum = sum.checked_add(term).ok_or_else(overflow)?;
        }
        let mm = u128::try_from(m).map_err(|_| overflow())?;
        if sum % mm != 0 {
            return Err(overflow());
        }
        put(&mut r, m + 1, sum / mm)?;
    }
    Ok(r)
}

/// Tells you how many trees on `n` vertices are different when you ignore the names of the
/// vertices. Use it to count the shapes of trees.
///
/// The number of unlabeled (free) trees on `n` vertices (Otter's formula from the rooted
/// tree recursion); `n = 0` gives 1.
///
/// # Usage
///
/// Use this to count tree shapes up to isomorphism, without a distinguished root.
/// Use [`labeled_tree_count`] when vertex labels distinguish trees.
/// `n` is a vertex count in `0..=84`; the result is exact.
/// The empty tree (`n = 0`) contributes `1` by convention. These are free trees;
/// the rooted trees used internally by the recurrence are a different family.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"n"` when `n` is above 84.
///
/// # Citation
///
/// Citation status from `spec/families.yaml` (copied; `read: none` means no source text was read):
/// - Harary, F. and Palmer, E. M., Graphical Enumeration (book; not read in the seed session); locator: `missing`; read: `none`.
/// - Otter, R., The number of trees (1948; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/families.md#unlabeled_tree_count`
/// - Otter (1948), The Number of Trees: locator missing; read: none; role: formula
/// - Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: formula
/// - Gap: no source was read (read: none); the method is named in Harary and Palmer and Otter (1948); closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::unlabeled_tree_count;
///
/// let count = unlabeled_tree_count(7).unwrap();
/// assert_eq!(count, 11);
/// ```
///
/// # How it fits
///
/// Call [`labeled_tree_count`] for the count with names, and [`unlabeled_graph_count`] for
/// all graphs, not only trees.
///
/// # See also
///
/// - [`labeled_tree_count`]: distinguishes vertex labels.
/// - [`unlabeled_graph_count`]: includes graphs with cycles or multiple components.
pub fn unlabeled_tree_count(n: usize) -> Result<u128, Error> {
    check_n(n, 84)?;
    if n < 3 {
        return Ok(1);
    }
    let r = rooted_counts(n)?;
    let mut pairs: u128 = 0;
    for i in 1..n {
        let term = at(&r, i)?
            .checked_mul(at(&r, n - i)?)
            .ok_or_else(overflow)?;
        pairs = pairs.checked_add(term).ok_or_else(overflow)?;
    }
    if n % 2 == 0 {
        pairs = pairs.checked_sub(at(&r, n / 2)?).ok_or_else(overflow)?;
    }
    at(&r, n)?.checked_sub(pairs / 2).ok_or_else(overflow)
}

/// The number of labeled rooted trees on `n` vertices, `n^(n-1)`; `n = 0` gives 0.
///
/// # Usage
///
/// Pass a vertex count from 0 through 27 to count trees with distinct vertex
/// labels and one distinguished root.
///
/// # Errors
/// [`Error::InvalidInput`] with the name `"n"` when `n` is above 27.
/// # Citation
///
/// Citation status from `spec/families_more.yaml` (copied; `read: none` means no source text was read):
/// - Harary, F. and Palmer, E. M., Graphical Enumeration; locator: `missing`; read: `none`.
/// - Otter, R., The number of trees (1948); locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/families.md#labeled_rooted_tree_count`
/// - Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: formula
/// - Gap: no source was read (read: none); the method is named in Harary and Palmer; closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_graph_invariants::families::labeled_rooted_tree_count(3), Ok(9));
/// ```
///
/// # See also
///
/// - [`labeled_tree_count`]: labeled trees without a distinguished root.
/// - [`unlabeled_rooted_tree_count`]: rooted trees without vertex labels.
pub fn labeled_rooted_tree_count(n: usize) -> Result<u128, Error> {
    check_n(n, 27)?;
    if n == 0 {
        return Ok(0);
    }
    let base = u128::try_from(n).map_err(|_| overflow())?;
    let exponent = u32::try_from(n - 1).map_err(|_| overflow())?;
    base.checked_pow(exponent).ok_or_else(overflow)
}

/// The number of labeled forests on `n` vertices; `n = 0` gives 1.
///
/// # Usage
///
/// Pass a vertex count from 0 through 28 to count acyclic graphs with distinct
/// vertex labels, including disconnected forests.
///
/// # Errors
/// [`Error::InvalidInput`] with the name `"n"` when `n` is above 28.
/// # Citation
///
/// Citation status from `spec/families_more.yaml` (copied; `read: none` means no source text was read):
/// - Harary, F. and Palmer, E. M., Graphical Enumeration; locator: `missing`; read: `none`.
/// - Otter, R., The number of trees (1948); locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/families.md#labeled_forest_count`
/// - Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: formula
/// - Gap: no source was read (read: none); the method is named in Harary and Palmer; closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_graph_invariants::families::labeled_forest_count(3), Ok(7));
/// ```
///
/// # See also
///
/// - [`labeled_tree_count`]: the connected labeled forests.
/// - [`labeled_graph_count`]: all labeled simple graphs.
pub fn labeled_forest_count(n: usize) -> Result<u128, Error> {
    check_n(n, 28)?;
    let mut forests = [0u128; 29];
    put(&mut forests, 0, 1)?;
    for m in 1..=n {
        let mut sum = 0u128;
        for k in 1..=m {
            let term = binomial(m - 1, k - 1)?
                .checked_mul(labeled_tree_count(k)?)
                .and_then(|v| v.checked_mul(at(&forests, m - k).ok()?))
                .ok_or_else(overflow)?;
            sum = sum.checked_add(term).ok_or_else(overflow)?;
        }
        put(&mut forests, m, sum)?;
    }
    at(&forests, n)
}

/// The number of unlabeled rooted trees on `n` vertices; `n = 0` gives 0.
///
/// # Usage
///
/// Pass a vertex count from 0 through 84 to count rooted trees up to
/// isomorphism preserving the distinguished root.
///
/// # Errors
/// [`Error::InvalidInput`] with the name `"n"` when `n` is above 84.
/// # Citation
///
/// Citation status from `spec/families_more.yaml` (copied; `read: none` means no source text was read):
/// - Harary, F. and Palmer, E. M., Graphical Enumeration; locator: `missing`; read: `none`.
/// - Otter, R., The number of trees (1948); locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/families.md#unlabeled_rooted_tree_count`
/// - Otter (1948), The Number of Trees: locator missing; read: none; role: formula
/// - Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: formula
/// - Gap: no source was read (read: none); the method is named in Harary and Palmer and Otter (1948); closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_graph_invariants::families::unlabeled_rooted_tree_count(4), Ok(4));
/// ```
///
/// # See also
///
/// - [`unlabeled_tree_count`]: unlabeled trees without a distinguished root.
/// - [`labeled_rooted_tree_count`]: rooted trees with distinct vertex labels.
pub fn unlabeled_rooted_tree_count(n: usize) -> Result<u128, Error> {
    check_n(n, 84)?;
    at(&rooted_counts(n)?, n)
}

/// A checked product for the Euler-transform counts.
fn times(a: u128, b: u128) -> Result<u128, Error> {
    a.checked_mul(b).ok_or_else(overflow)
}

/// Connected unlabeled graphs, obtained by the inverse Euler transform; `n = 0` gives 1.
/// # Usage
/// Count connected graph shapes on 0 through 16 vertices, ignoring vertex labels.
/// # Errors
/// [`Error::InvalidInput`] named `"n"` above 16; [`Error::NoValue`] on arithmetic overflow.
/// # Citation
///
/// Citation status from `spec/families_euler.yaml` (copied; `read: none` means no source text was read):
/// - Harary, F. and Palmer, E. M., Graphical Enumeration; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/families.md#unlabeled_connected_graph_count`
/// - Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: formula
/// - Gap: no source was read (read: none); the method is named in Harary and Palmer; closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_graph_invariants::families::unlabeled_connected_graph_count(3), Ok(2));
/// ```
/// # See also
/// [`unlabeled_graph_count`] includes disconnected graphs.
pub fn unlabeled_connected_graph_count(n: usize) -> Result<u128, Error> {
    check_n(n, 16)?;
    let mut graphs = [1u128; 17];
    let mut logarithm = [0u128; 17];
    let mut connected = [1u128; 17];
    for m in 1..=n {
        put(&mut graphs, m, unlabeled_graph_count(m)?)?;
        let mm = u128::try_from(m).map_err(|_| overflow())?;
        let mut a = times(mm, at(&graphs, m)?)?;
        for k in 1..m {
            let term = times(at(&logarithm, k)?, at(&graphs, m - k)?)?;
            a = a.checked_sub(term).ok_or_else(overflow)?;
        }
        put(&mut logarithm, m, a)?;
        for d in 1..m {
            if m % d == 0 {
                let dd = u128::try_from(d).map_err(|_| overflow())?;
                let term = times(dd, at(&connected, d)?)?;
                a = a.checked_sub(term).ok_or_else(overflow)?;
            }
        }
        put(&mut connected, m, a / mm)?;
    }
    at(&connected, n)
}

/// Unlabeled forests, the Euler transform of free-tree counts; `n = 0` gives 1.
/// # Usage
/// Count acyclic graph shapes on 0 through 84 vertices, including isolated vertices.
/// Uses `b_k = sum_{d|k} d t_d` and `f_n = sum_{k=1}^n b_k f_(n-k) / n`.
/// # Errors
/// [`Error::InvalidInput`] named `"n"` above 84; [`Error::NoValue`] on arithmetic overflow.
/// # Citation
///
/// Citation status from `spec/families_euler.yaml` (copied; `read: none` means no source text was read):
/// - Harary, F. and Palmer, E. M., Graphical Enumeration; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/families.md#unlabeled_forest_count`
/// - Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: formula
/// - Gap: no source was read (read: none); the method is named in Harary and Palmer; closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_graph_invariants::families::unlabeled_forest_count(3), Ok(3));
/// ```
/// # See also
/// [`unlabeled_tree_count`] counts connected forests.
pub fn unlabeled_forest_count(n: usize) -> Result<u128, Error> {
    check_n(n, 84)?;
    let mut trees = [0u128; 85];
    let mut b = [0u128; 85];
    let mut forests = [1u128; 85];
    for m in 1..=n {
        put(&mut trees, m, unlabeled_tree_count(m)?)?;
        let mut divisor_sum = 0u128;
        for d in 1..=m {
            if m % d == 0 {
                let dd = u128::try_from(d).map_err(|_| overflow())?;
                let term = times(dd, at(&trees, d)?)?;
                divisor_sum = divisor_sum.checked_add(term).ok_or_else(overflow)?;
            }
        }
        put(&mut b, m, divisor_sum)?;
        let mut sum = 0u128;
        for k in 1..=m {
            let term = times(at(&b, k)?, at(&forests, m - k)?)?;
            sum = sum.checked_add(term).ok_or_else(overflow)?;
        }
        let mm = u128::try_from(m).map_err(|_| overflow())?;
        put(&mut forests, m, sum / mm)?;
    }
    at(&forests, n)
}

/// Labeled graphs with every vertex degree even; `n = 0` gives 1.
/// # Usage
/// For 1 through 17 vertices, returns `2^((n-1)(n-2)/2)`, including disconnected graphs.
/// # Errors
/// [`Error::InvalidInput`] named `"n"` above 17; [`Error::NoValue`] on arithmetic overflow.
/// # Citation
///
/// Citation status from `spec/families_euler.yaml` (copied; `read: none` means no source text was read):
/// - Harary, F. and Palmer, E. M., Graphical Enumeration; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/families.md#labeled_even_graph_count`
/// - Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_graph_invariants::families::labeled_even_graph_count(3), Ok(2));
/// ```
/// # See also
/// [`labeled_graph_count`] counts all labeled graphs.
pub fn labeled_even_graph_count(n: usize) -> Result<u128, Error> {
    check_n(n, 17)?;
    let exponent = n.saturating_sub(1) * n.saturating_sub(2) / 2;
    let exponent = u32::try_from(exponent).map_err(|_| overflow())?;
    2u128.checked_pow(exponent).ok_or_else(overflow)
}

/// Labeled graphs with a chosen proper two-colouring; `n = 0` gives 1.
/// # Usage
/// For 0 through 20 vertices, sums `C(n,k) 2^(k(n-k))` over the first colour class size.
/// The two colours are distinguished; one graph can contribute several colourings.
/// # Errors
/// [`Error::InvalidInput`] named `"n"` above 20; [`Error::NoValue`] on arithmetic overflow.
/// # Citation
///
/// Citation status from `spec/families_euler.yaml` (copied; `read: none` means no source text was read):
/// - Harary, F. and Palmer, E. M., Graphical Enumeration; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/families.md#labeled_bicoloured_graph_count`
/// - Harary and Palmer, Graphical Enumeration: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_graph_invariants::families::labeled_bicoloured_graph_count(2), Ok(6));
/// ```
/// # See also
/// [`labeled_graph_count`] counts graphs without chosen colours.
pub fn labeled_bicoloured_graph_count(n: usize) -> Result<u128, Error> {
    check_n(n, 20)?;
    let mut sum = 0u128;
    for k in 0..=n {
        let exponent = u32::try_from(k * (n - k)).map_err(|_| overflow())?;
        let power = 2u128.checked_pow(exponent).ok_or_else(overflow)?;
        let term = times(binomial(n, k)?, power)?;
        sum = sum.checked_add(term).ok_or_else(overflow)?;
    }
    Ok(sum)
}
