# pyrmathgraphinvariants: notes for Python users

## Number types

Every integer argument is a Python `int`.
It must be at least 0 and fit the C type `size_t`.
Another value raises `OverflowError`, for example `-1` or `1.5`.
No function takes a float argument.
Every exact result is a Python `int`, also a 128-bit count or a polynomial coefficient.
Spectrum functions return a tuple of Python floats in ascending order.
The functions with the suffix `_f32` use single precision.
They exist for the four spectrum functions.
The `_f32` values are widened to Python floats.

```python
import pyrmathgraphinvariants as gi

graph = gi.path(3)
print(gi.adjacency_spectrum(graph))
print(gi.adjacency_spectrum_f32(graph))
print(gi.spanning_tree_count(gi.complete(10)))
```

## Graphs

A `Graph` is a frozen dataclass with the fields `n` and `adjacency`.
`adjacency` is a sequence of 32 integers.
Bit `v` of `adjacency[u]` is the edge between `u` and `v`.
A graph has at most 32 vertices.
A function checks a graph when you pass it to the function.
A graph that is not valid raises `InvalidInputError`.
You cannot change a field of a `Graph`.

```python
import pyrmathgraphinvariants as gi

graph = gi.from_edges(3, [(0, 1), (1, 2)])
print(graph.n, graph.adjacency[:3])
```

## Sequences and buffers

`from_edges(n, edges)` takes any sequence of pairs.
A list of tuples and a list of lists both work.
A pair with a length other than 2 raises `ValueError`.
A graph with an `adjacency` of a length other than 32 raises `ValueError`.
The package does not use NumPy.
The results are tuples, not lists.

```python
import pyrmathgraphinvariants as gi

print(gi.from_edges(3, [(0, 1), (1, 2)]) == gi.from_edges(3, [[0, 1], [1, 2]]))
```

## Polynomials

A polynomial is a tuple of integer coefficients.
The first coefficient is the constant term.
`tutte_polynomial` returns a frozen `Tutte` value.
`Tutte.coefficients[i][j]` is the coefficient of `x**i * y**j`.
`Tutte` also has the fields `x_degree` and `y_degree`.
`tutte_polynomial` accepts at most 24 edges.

```python
import pyrmathgraphinvariants as gi

print(gi.chromatic_polynomial(gi.cycle(3)))
print(gi.tutte_polynomial(gi.cycle(3)).coefficients)
```

## Errors

Every error from the core is a subclass of `GraphInvariantsError`.
The class depends on the error kind of the C status.

| Rust error | C status kind | Python class | Also a |
|---|---|---|---|
| `InvalidInput` | 1 `invalid_input` | `InvalidInputError` | `ValueError` |
| `NoValue` | 2 `no_value` | `NoValueError` | `ArithmeticError` |
| (C library only) | 3 `null_pointer` | `NullPointerError` | none |
| (C library only) | 4 `panic`, 5 `unknown_error` | `GraphInvariantsError` | none |

An error has the fields `code`, `kind`, `kind_name`, `position`, `field` and `reason`.
It also has the fields `expected`, `found`, `index`, `expected_value` and `found_value`.
These five fields are `None` when the library does not set them.
For a named input, `code` adds 256 times the position plus 1 to the kind.
`position` is the zero-based position of the argument, or `None`.
`field` names the input of the core.
`NoValueError` is the error for a result that does not exist or does not fit its type.
Python can raise `TypeError`, `ValueError` or `OverflowError` before the core runs.

```python
import pyrmathgraphinvariants as gi

try:
    gi.path(40)
except gi.InvalidInputError as error:
    print(error.kind_name, error.field, error.position)
    print(isinstance(error, ValueError))

try:
    gi.diameter(gi.empty(0))
except gi.NoValueError as error:
    print(error.kind_name, error.reason)
```

## Keyword arguments

Each argument has the name of the C function argument.
You can give an argument by position or by keyword.

```python
import pyrmathgraphinvariants as gi

print(gi.complete_bipartite(a=2, b=3).n)
print(gi.path(n=4).n)
```

## Threads and the GIL

The compiled module releases the GIL while it runs the Rust code.
The ctypes layer calls the C library through `ctypes`, which also releases the GIL.
The C library keeps no state between calls.
Each call has its own output buffers and error detail.
`python/tests/test_threads.py` runs every fixture row in 8 threads.
The results are the same as the results of serial calls.

## Compiled module or ctypes layer

The wheel has a compiled pyo3 module and a ctypes layer.
The package uses the compiled module when it can import it.
Otherwise it uses the ctypes layer.
Both give the same names, error classes and results.
`pyrmathgraphinvariants.BACKEND` names the layer in use.

```python
import pyrmathgraphinvariants as gi

print(gi.BACKEND)
```

The value is `"pyo3"` or `"ctypes"`.
The package loads the C library in both cases.
So `RICEMATH_GRAPH_INVARIANTS_LIB` applies to both.

## Differences from the Rust API

- The Python name of a function is the name of the Rust function.
- The Rust spectrum functions fill an output slice and return the count. The Python functions return a tuple.
- Rust has one generic function for f32 and f64. Python has a `_f32` function for each spectrum.
- Rust `Graph` has methods, for example `with_edge` and `neighbors`. The Python `Graph` has only the fields `n` and `adjacency`.
- A Rust `Error` is one of the classes of the table above.
- An integer result of Rust has the type `u128`, `u64` or `usize`. Python gives an `int`.

## Source package and free-threaded wheels

The workflow `wheels.yml` builds a source package with `maturin sdist`; it holds no built C library, because the pyo3 module keeps the C exports (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`) and the ctypes layer loads the module file as its last choice. Free-threaded wheels for Python 3.14t use `--no-default-features --features free-threaded`, so the module has no abi3 limit and does not turn the GIL on. The artifacts of both have names that start with `extra-`; the job `publish` takes only `wheels-*`.
