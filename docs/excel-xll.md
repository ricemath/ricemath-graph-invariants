# Excel XLL

This page is the install and technical guide for the native XLL route. For the plain-word description of each function, the formula to type in a cell and the meaning of each error, see the [Excel page](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md). In plain words: the XLL is a file that you load into Excel for Windows. It adds the `GRAPHINV` formulas and needs no web server. The other route is the Office add-in, described on the Excel page.

## Status

The native XLL supports **64-bit Excel for Windows only**. It is not published.
It is not signed and will never be code-signed (owner decision D55).
The bridge in `excel-xll/` calls the Rust core through the C static library.

## Which route

Use the Office.js add-in, where it is available, for Excel on the web, Mac and
Windows. The XLL is for Windows desktop Excel and needs no web server. Its native
calls avoid the JavaScript/WebAssembly bridge and are intended to be faster on
large sheets; no comparative benchmark is provided. Expensive graph algorithms
still have exponential cost, so keep those graphs small.

Both routes use the same names, `GRAPHINV.<ID>`. **Load only one route at a time**
to avoid duplicate function names. The XLL does not run on Mac, Excel on the web,
or 32-bit Excel.

## Functions

`g` is a square range containing the adjacency matrix of a simple, undirected,
unweighted graph with at most 32 vertices. Use numeric 0 and 1 entries, a zero
diagonal and a symmetric matrix. Row and column positions identify vertices.
The adjacency entries are dimensionless. Text, blank and Boolean cells are not
numeric adjacency entries.

`n` is a nonnegative integer count of vertices. `k` is an integer walk length in
edges, from 0 to 128. `out` is a separate range with at least as many cells as
vertices; only its capacity is used. Spectrum functions return a horizontal
array rather than modifying `out`. Keep it separate from the formula's spill
range to avoid a circular reference. Arrays need room to spill in Excel versions
that support dynamic arrays; other versions require an array formula range.

The table gives every registered Excel function and its C implementation.
All C names include the `rm_graphinv_` prefix. No UDF takes an enum argument.

| Excel name | Arguments (units) | C function |
|---|---|---|
| `GRAPHINV.CHARACTERISTIC_POLYNOMIAL` | g (dimensionless adjacency) | `rm_graphinv_characteristic_polynomial` |
| `GRAPHINV.LAPLACIAN_CHARACTERISTIC_POLYNOMIAL` | g (dimensionless adjacency) | `rm_graphinv_laplacian_characteristic_polynomial` |
| `GRAPHINV.SIGNLESS_LAPLACIAN_CHARACTERISTIC_POLYNOMIAL` | g (dimensionless adjacency) | `rm_graphinv_signless_laplacian_characteristic_polynomial` |
| `GRAPHINV.DISTANCE_CHARACTERISTIC_POLYNOMIAL` | g (dimensionless adjacency) | `rm_graphinv_distance_characteristic_polynomial` |
| `GRAPHINV.SEIDEL_CHARACTERISTIC_POLYNOMIAL` | g (dimensionless adjacency) | `rm_graphinv_seidel_characteristic_polynomial` |
| `GRAPHINV.WALK_COUNT` | g; k (edges) | `rm_graphinv_walk_count` |
| `GRAPHINV.CLOSED_WALK_COUNT` | g; k (edges) | `rm_graphinv_closed_walk_count` |
| `GRAPHINV.CHROMATIC_POLYNOMIAL` | g (dimensionless adjacency) | `rm_graphinv_chromatic_polynomial` |
| `GRAPHINV.CHROMATIC_NUMBER` | g (dimensionless adjacency) | `rm_graphinv_chromatic_number` |
| `GRAPHINV.LABELED_GRAPH_COUNT` | n (vertices) | `rm_graphinv_labeled_graph_count` |
| `GRAPHINV.CONNECTED_LABELED_GRAPH_COUNT` | n (vertices) | `rm_graphinv_connected_labeled_graph_count` |
| `GRAPHINV.LABELED_TREE_COUNT` | n (vertices) | `rm_graphinv_labeled_tree_count` |
| `GRAPHINV.UNLABELED_GRAPH_COUNT` | n (vertices) | `rm_graphinv_unlabeled_graph_count` |
| `GRAPHINV.UNLABELED_TREE_COUNT` | n (vertices) | `rm_graphinv_unlabeled_tree_count` |
| `GRAPHINV.INDEPENDENCE_POLYNOMIAL` | g (dimensionless adjacency) | `rm_graphinv_independence_polynomial` |
| `GRAPHINV.CLIQUE_POLYNOMIAL` | g (dimensionless adjacency) | `rm_graphinv_clique_polynomial` |
| `GRAPHINV.MATCHING_POLYNOMIAL` | g (dimensionless adjacency) | `rm_graphinv_matching_polynomial` |
| `GRAPHINV.INDEPENDENCE_NUMBER` | g (dimensionless adjacency) | `rm_graphinv_independence_number` |
| `GRAPHINV.CLIQUE_NUMBER` | g (dimensionless adjacency) | `rm_graphinv_clique_number` |
| `GRAPHINV.COMPONENT_COUNT` | g (dimensionless adjacency) | `rm_graphinv_component_count` |
| `GRAPHINV.DIAMETER` | g (dimensionless adjacency) | `rm_graphinv_diameter` |
| `GRAPHINV.RADIUS` | g (dimensionless adjacency) | `rm_graphinv_radius` |
| `GRAPHINV.GIRTH` | g (dimensionless adjacency) | `rm_graphinv_girth` |
| `GRAPHINV.PERFECT_MATCHING_COUNT` | g (dimensionless adjacency) | `rm_graphinv_perfect_matching_count` |
| `GRAPHINV.SPANNING_TREE_COUNT` | g (dimensionless adjacency) | `rm_graphinv_spanning_tree_count` |
| `GRAPHINV.WIENER_INDEX` | g (dimensionless adjacency) | `rm_graphinv_wiener_index` |
| `GRAPHINV.TRIANGLE_COUNT` | g (dimensionless adjacency) | `rm_graphinv_triangle_count` |
| `GRAPHINV.ADJACENCY_SPECTRUM` | g; out (capacity in cells) | `rm_graphinv_adjacency_spectrum` |
| `GRAPHINV.LAPLACIAN_SPECTRUM` | g; out (capacity in cells) | `rm_graphinv_laplacian_spectrum` |
| `GRAPHINV.SIGNLESS_LAPLACIAN_SPECTRUM` | g; out (capacity in cells) | `rm_graphinv_signless_laplacian_spectrum` |
| `GRAPHINV.NORMALIZED_LAPLACIAN_SPECTRUM` | g; out (capacity in cells) | `rm_graphinv_normalized_laplacian_spectrum` |
| `GRAPHINV.TUTTE_POLYNOMIAL` | g (dimensionless adjacency) | `rm_graphinv_tutte_polynomial` |

Polynomial functions return one horizontal row of coefficients in ascending
powers, starting with the constant term. Tutte returns a row beginning with
`x_degree, y_degree`, followed by coefficients in increasing x exponent, and
within each x exponent increasing y exponent. There is no padded stride in the
Excel result. Spectra return dimensionless eigenvalues in ascending order.

Diameter, radius and girth count edges; Wiener index sums distances in edges.
Independence and clique numbers count vertices, chromatic number counts colours,
and component count counts components. Other scalar results are dimensionless
counts. All Excel numbers are doubles: exact core integers can lose precision
when converted to Excel numbers above 2^53, including polynomial coefficients.
Use the [C library](c-api.md) when exact integer words are needed.

Family limits are n <= 16 for labeled graphs, connected labeled graphs and
unlabeled graphs; n <= 28 for labeled trees; n <= 84 for unlabeled trees.
Tutte accepts at most 24 edges. Diameter, radius and Wiener index require a
nonempty connected graph; girth requires a cycle. Distance characteristic
polynomials require a connected graph. See the [function index](../README.md)
for core limits and costs.

The bridge's enum numbers are pinned in `excel-xll/src/xll_abi.h`:

| Enum | Number |
|---|---:|
| `xltypeNum` | 1 |
| `xltypeStr` | 2 |
| `xltypeErr` | 16 |
| `xltypeMulti` | 64 |
| `xltypeInt` | 2048 |
| `xlerrValue` | 15 |
| `xlerrNum` | 36 |
| `xlretSuccess` | 0 |
| `xlSpecial` | 16384 |
| `xlFree` | 16384 |
| `xlCoerce` | 16386 |
| `xlGetName` | 16393 |
| `xlfRegister` | 149 |

## Errors

`#NUM!` means invalid numeric or graph input, a core limit exceeded, an undefined
result, overflow or failure to converge. For example, a loop, nonsquare range,
walk length 129, disconnected diameter or family count outside its limit gives
`#NUM!`. The bridge maps both C `invalid_input` and `no_value` to this error.

`#VALUE!` means Excel could not coerce a range, or another C/bridge error occurred
(including a caught panic). The XLL does not expose the C error-detail record
as a worksheet result.

## Build

Run from the repository root on a host with Rust target
`x86_64-pc-windows-gnu`, mingw-w64 (`x86_64-w64-mingw32-gcc`) and Wine installed:

```sh
nice -n 10 tools/gate.sh
```

The gate builds the C static library with:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-graph-invariants-capi
```

It obtains the native link libraries with `cargo rustc --print native-static-libs`
for the same package, release profile and target. It then links `excel-xll/src/xll.c`
with that static library using MinGW `-shared`, and builds
`excel-xll/tests/harness.c` with `-Wl,--export-all-symbols` so the harness supplies
Excel's callback. The outputs are:

- `target/xll/ricemath_graphinvariants.xll`
- `target/xll/harness.exe`

The authoritative commands are in `tools/gate.sh`. Missing tools or the Rust
Windows target cause those gate steps to be skipped; a green gate with skips
does not establish Windows execution. There is no signing step or certificate
placeholder in the build.

## Install and unblock (owner steps)

These are manual owner steps on Windows, after building or receiving the XLL:

1. Copy `ricemath_graphinvariants.xll` to a trusted local folder you control.
2. For a downloaded file, right-click that XLL, select **Properties**, tick
   **Unblock** on the General tab, then select **Apply** and **OK**. If Windows
   did not mark the file as downloaded, the Unblock box may be absent.
3. In 64-bit Excel, select **File > Options > Add-ins**. In **Manage**, choose
   **Excel Add-ins**, select **Go**, then **Browse** to the copied XLL. Select it
   and tick its entry in the Add-ins dialog.
4. Load only this route or the Office.js route. Enter a `GRAPHINV` formula using
   a numeric adjacency range and leave space for array results.

The add-in is **never signed** (D55). Windows SmartScreen or Excel may warn about
an unsigned add-in. Unblocking removes the downloaded-file mark; it does not
sign the file, establish its trustworthiness or override organizational policy.
Follow the owner's security policy before loading it. Do not change global
macro security to install it. To disable it, clear its entry in Excel Add-ins.

## The declarations

`excel-xll/src/xll_abi.h` contains the project's own small declarations of the
public Excel C interface, expressed in the project's own text. It is covered by
the project's **MIT OR Apache-2.0** licence. No Microsoft SDK file is in the tree,
fetched by the build, or required as an Excel header. MinGW supplies Windows
platform headers; those are separate from the Excel declarations.

Compile-time size checks pin 64-bit pointers to 8 bytes, `XLOPER12` to 32 bytes
and its type field offset to 24 bytes. The union reserves 24 bytes and uses
16-bit `XCHAR` string units. These checks pin the supported layout; the harness
checks registration, callback use and returned values. No Microsoft SDK code or
licence text is copied here.

## Lint and tests

The cross build uses `-std=c11 -O2 -static-libgcc` and these GCC checks:

```text
-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2
-Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

`-static-libgcc` keeps the thread-local storage runtime inside the XLL.
The gate runs clang-tidy with `excel-xll/.clang-tidy` and the MinGW Windows
headers, and cppcheck with `--platform=win64`, `--std=c11`,
`--enable=warning,style,performance,portability`, `--error-exitcode=1` and
`--inline-suppr`. Exceptions use only `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>` on the smallest relevant item.

The harness includes `replay.c` and `docs.c` in its single translation unit.
It checks every registration and exported UDF, input errors, and every
registered f64/exact fixture row against native C results. f32 and functions
without a registered XLL UDF are counted as skipped. It also checks that each
registered Excel ID occurs exactly once in the guide's function table and
compares the example below line by line, printing the first differing line.
A missing guide, marker or result line fails the harness.

The gate produces native result rows with the wasm package's `fixture_results`
example and runs the harness from the repository root:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_graphinvariants.xll target/xll/fixture_results.tsv tests/fixtures
```

The isolated Wine prefix is `target/xll/wine`; it can be fresh or retained.
The DLL overrides disable Mono and HTML integration during these tests. Wine
supplies the host for the harness, which supplies Excel callbacks; this checks
the bridge without starting Excel. Manual installation in real Excel remains
an owner step. A successful full gate ends with `GATE GREEN`.

## Example

Put the four-vertex path P4 adjacency matrix in `A1:D4`:

```text
0 1 0 0
1 0 1 0
0 1 0 1
0 0 1 0
```

Evaluate `=GRAPHINV.SPANNING_TREE_COUNT(A1:D4)`,
`=GRAPHINV.DIAMETER(A1:D4)` and `=GRAPHINV.INDEPENDENCE_NUMBER(A1:D4)` in separate
cells. `=GRAPHINV.LABELED_GRAPH_COUNT(17)` demonstrates an invalid family size.
The harness calls these exported UDFs, printing numbers with 12 significant
digits (`%.12g`); integers therefore need no trailing zeroes.

<!-- expected output of the XLL harness example -->
```text
GRAPHINV.SPANNING_TREE_COUNT(P4): 1
GRAPHINV.DIAMETER(P4): 3
GRAPHINV.INDEPENDENCE_NUMBER(P4): 2
GRAPHINV.LABELED_GRAPH_COUNT(17): #NUM!
```
