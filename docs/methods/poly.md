# Methods of the module poly

Each section says what the code does. See docs/bibliography/README.md.

## IntPoly accessors

What they calculate: `IntPoly::coefficients` gives the coefficients from `x^0` up to the degree; `IntPoly::coefficient(k)` gives the coefficient of `x^k`; `IntPoly::degree` gives the degree.

Definition: an `IntPoly` is `c_0 + c_1 x + ... + c_d x^d` with `i128` coefficients, held in an array of `MAX_VERTICES + 1 = 33` places and a length `len`. The length is one more than the position of the last non-zero coefficient, and 1 for the zero polynomial. `coefficients()` is the first `len` places. `coefficient(k)` is the place `k`, and 0 when `k` is beyond the array. `degree()` is `len - 1`, so the zero polynomial has degree 0. The crate-internal setter `set` writes one place and finds `len` again, so two polynomials with the same coefficients are equal under `==`.

Range and errors: none of the three fails.

## IntPoly::from_coefficients

What it calculates: the polynomial with the given coefficients from `x^0` up.

Definition: the result `p` has `p.coefficient(k) = c[k]` for each `k < c.len()` and 0 above. The slice may end in zeros; they do not count in the degree.

Steps the code does: if `c.len() > 33` it returns `Error::InvalidInput` (name `c`). Otherwise it starts from the zero polynomial and calls `set(k, c[k])` for each `k`.

Range and errors: `Error::InvalidInput` when `c` has more than `MAX_VERTICES + 1` values.

## IntPoly::evaluate

What it calculates: the value `p(x)` for a whole number `x`.

Definition: `p(x) = c_0 + c_1 x + ... + c_d x^d`.

Steps the code does: Horner's rule over the coefficients from the highest to the lowest: `acc = 0`; for each `c` in that order, `acc = acc * x + c`. Each multiplication and addition is checked.

Range and errors: `Error::NoValue` (the helper `overflow`) when a step does not fit `i128`.

## TuttePoly accessors

What they calculate: `TuttePoly::coefficient(i, j)` gives the coefficient of `x^i y^j`; `TuttePoly::x_degree` and `TuttePoly::y_degree` give the degree in `x` and in `y`.

Definition: a `TuttePoly` is `sum t_ij x^i y^j` with `u64` coefficients, held in a `25 x 25` array (`MAX_TUTTE_EDGES + 1` places on each side) with the two degrees `dx` and `dy`. The internal `add` raises a place and sets `dx` and `dy` to the largest `i` and `j` of a non-zero place. `coefficient(i, j)` is the place `(i, j)`, and 0 beyond the array. `x_degree()` is `dx` and `y_degree()` is `dy`; the zero polynomial has both 0.

Range and errors: none of the three fails.

## TuttePoly::from_coefficients

What it calculates: the polynomial with the given coefficients.

Definition: `c` holds the coefficients row by row: `c[i * (dy + 1) + j]` is the coefficient of `x^i y^j` for `0 <= i <= dx`, `0 <= j <= dy`.

Steps the code does: if `dx` or `dy` is above 24, or `c.len() != (dx + 1) * (dy + 1)`, it returns `Error::InvalidInput` (name `c`). Otherwise it calls `add(k / (dy + 1), k % (dy + 1), c[k])` for each `k`. The degrees of the result are those of the last non-zero coefficients, which can be less than `dx` and `dy`.

Range and errors: `Error::InvalidInput` for a wrong length or a degree above `MAX_TUTTE_EDGES`.

## TuttePoly::evaluate

What it calculates: the value `T(x, y)` for whole numbers `x` and `y`.

Definition: `T(x, y) = sum over i, j of t_ij x^i y^j`.

Steps the code does: Horner's rule in two levels. For `i` from `dx` down to 0 it forms `row = sum_j t_ij y^j` by Horner in `y` (from `dy` down to 0), then sets `acc = acc * x + row`. Each step is checked in `i128`.

Range and errors: `Error::NoValue` (the helper `overflow`) when a step does not fit `i128`.
