# Install pyrmathgraphinvariants

## Install from PyPI

Run this command:

```sh
pip install pyrmathgraphinvariants
```

The package needs Python 3.11 or later.
It has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One wheel works with Python 3.11 and with later versions on the same platform.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathgraphinvariants
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathgraphinvariants
```

## Check the install

Run this code.
It uses the example of the package README.

```python
import pyrmathgraphinvariants as gi

graph = gi.petersen()
print("spanning_tree_count:", gi.spanning_tree_count(graph))
```

It prints this line:

```text
spanning_tree_count: 2000
```

## Build from source

Use this procedure when no wheel matches your platform.
The steps are for Linux.

1. Install the Rust version that `rust-toolchain.toml` names (the `stable` channel).
2. Install `maturin` 1.9 or later and before 2.
3. Build the C library in the root folder of the repository:

   ```sh
   cargo build --release --locked -p ricemath-graph-invariants-capi
   ```

4. Copy the C library into the package:

   ```sh
   mkdir -p python/pyrmathgraphinvariants/_lib
   cp target/release/libricemath_graph_invariants_capi.so python/pyrmathgraphinvariants/_lib/
   ```

5. Build the wheel with the command of `tools/gate.sh`:

   ```sh
   cd python
   maturin build --release --offline --locked -j 2 -o ../target/wheels
   ```

6. Install the wheel:

   ```sh
   pip install ../target/wheels/pyrmathgraphinvariants-*.whl
   ```

The option `--offline` stops network use.
Fetch the Rust crates before you run the command.
On macOS, copy `libricemath_graph_invariants_capi.dylib`.
On Windows, copy `ricemath_graph_invariants_capi.dll`.

## Use your own C library

The package loads a C library through `ctypes`.
It looks in this order:

1. The file that the environment variable `RICEMATH_GRAPH_INVARIANTS_LIB` names.
2. The folder `_lib/` next to `_native.py` (an installed wheel).
3. The folder `target/release/` of the repository.

When `RICEMATH_GRAPH_INVARIANTS_LIB` is set, the package tries only that file.
Set it to the path of a library that you built:

```sh
RICEMATH_GRAPH_INVARIANTS_LIB=target/release/libricemath_graph_invariants_capi.so python3 -c "import pyrmathgraphinvariants"
```

## Error when no library is found

When no library loads, `import pyrmathgraphinvariants` raises `LibraryNotFoundError`.
This error is a subclass of `OSError`.
The message names the value of `RICEMATH_GRAPH_INVARIANTS_LIB`, the wheel library, the repository library and the file that the package tried.
It has this form:

```text
RICEMATH_GRAPH_INVARIANTS_LIB=None; wheel library: <path>; repository library: <path>; tried: <path>
```

## Uninstall

Run this command:

```sh
pip uninstall pyrmathgraphinvariants
```
