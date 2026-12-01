# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy, scipy and sympy (the system Python of the
seed machine has them). The gate does not run them; it checks their output with
`tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The oracle: route O (exact methods in Python integers and fractions; mpmath `eigsy` at 60 digits for the spectra), route S (brute force over subsets, colourings and permutations, other recurrences, mpmath `eighe` and eigenvalue products at 90 digits) and route X helpers (sympy, scipy `csgraph`, numpy). The enumeration limits `LIMITS`. |
| `mirror.py` | A float64 and float32 mirror (numpy scalars) of the matrix builders and the Jacobi method of the crate, operation by operation. It sets the tolerance factor `k` of each spectrum row. It is not code under test. |
| `gen_fixtures.py` | The graphs (families, seeded random graphs), the rows of every function, the error rows, the overflow rows and the bounds. Writes `exact.tsv`, `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when route S or X differs from route O, or when the mirror gives no value. |

Run from the repository root (about 40 seconds):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
