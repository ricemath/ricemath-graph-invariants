# Math::RiceMath::GraphInvariants, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)

This library answers questions about networks. A network is a set of points with links between some of them. Mathematicians call it a graph. Roads and towns, computers and cables, or people and friendships are all graphs. The library counts and measures things in a graph. Engineers, scientists and students use it. Most answers are exact whole numbers, with no rounding. Here is one example. Take 4 towns in a ring, joined by 4 roads. The library tells you that there are 4 ways to keep all towns joined with only 3 roads. It also tells you that the two farthest towns are 2 roads apart.

## Words to know

- **Graph:** a set of points (vertices) and links (edges) between some pairs of them.
- **Vertex:** one point of a graph. This library numbers the vertices 0, 1, 2, and so on.
- **Edge:** a link between two vertices.
- **Degree:** the number of edges at a vertex.
- **Connected:** you can go from each vertex to each other vertex along edges.
- **Cycle:** a path along edges that comes back to its start.
- **Tree:** a connected graph with no cycle.
- **Spanning tree:** a tree that uses all vertices of a graph and some of its edges.
- **Matrix:** a table of numbers.
- **Adjacency matrix:** a table with 1 where two vertices are joined and 0 where they are not.
- **Laplacian matrix:** the adjacency table with the degrees on the diagonal and with minus signs for the joins.
- **Eigenvalue:** a special number that a matrix gives. The list of them is the spectrum.
- **Polynomial:** a sum of powers of a variable, each with a number in front. The numbers in front are the coefficients.
- **Matching:** a set of edges that share no vertex.
- **Independent set:** a set of vertices with no edge between any two of them.
- **Clique:** a set of vertices that are all joined to each other.
- **Colouring:** a colour for each vertex, so that joined vertices have different colours.
- **Exact:** the result is a whole number or a whole-number polynomial, with no rounding.

Each function In this page, a polynomial is a list of whole-number coefficients from the constant term upward.

## Install

Install the module from CPAN with `cpanm Math::RiceMath::GraphInvariants`. See [the module page on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::GraphInvariants).

The module is pure Perl, so it needs no compiler and no other module.

- **Perl version:** Perl 5.20 or newer, on any platform that runs Perl.
- **Version of the module:** 0.1.2.

To use it without installing, run this from the root of the clone:

```sh
perl -Iperl/lib perl/examples/example.pl
```

To install it, run these commands inside a clean copy of the `perl/` folder. `make install` writes into the prefix that you choose. Then add `lib/perl5` of that prefix to `PERL5LIB`.

```sh
perl Makefile.PL INSTALL_BASE="$HOME/perl5"
make
make install
```

Nothing is imported by default. Name each function that you need:

```perl
use Math::RiceMath::GraphInvariants qw(spanning_tree_count diameter);
use Math::RiceMath::GraphInvariants::Graph ();
```

## Quick start

This program gets four results for a ring of 4 towns. At the end, it catches an error: the diameter of a graph with no vertices has no value. The program is the file [`perl/examples/example.pl`](https://github.com/ricemath/ricemath-graph-invariants/blob/main/perl/examples/example.pl).

```perl
package main;
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(
    spanning_tree_count chromatic_polynomial independence_number labeled_tree_count diameter
);
use Math::RiceMath::GraphInvariants::Graph ();

my $graph = Math::RiceMath::GraphInvariants::Graph->cycle(4);
printf "spanning_tree_count: %s\n",    spanning_tree_count($graph);
printf "chromatic_polynomial: %s\n",   join q{ }, @{ chromatic_polynomial($graph)->coefficients };
printf "independence_number: %s\n",    independence_number($graph);
printf "labeled_tree_count(10): %s\n", labeled_tree_count(10);
printf "diameter: %s\n",               diameter($graph);

my $error;
eval { diameter( Math::RiceMath::GraphInvariants::Graph->empty(0) ); 1; } or $error = $@;
if ( ref $error && $error->isa('Math::RiceMath::GraphInvariants::Error::NoValue') ) {
    printf "diameter(empty): %s %s\n", $error->kind, $error->reason;
}
else {
    die "Expected a NoValue error\n";
}
1;
```

<!-- expected output of perl/examples/example.pl -->
```text
spanning_tree_count: 4
chromatic_polynomial: 0 -3 6 -4 1
independence_number: 2
labeled_tree_count(10): 100000000
diameter: 2
diameter(empty): NoValue the graph has no vertices
```

## Functions

A graph has at most 32 vertices. This table is the index. Each name links to its section.

| Function | What it gives |
|---|---|
| [`adjacency_spectrum`](#adjacency_spectrum) | Gives the eigenvalues of the adjacency matrix. |
| [`laplacian_spectrum`](#laplacian_spectrum) | Gives the eigenvalues of the Laplacian matrix. |
| [`signless_laplacian_spectrum`](#signless_laplacian_spectrum) | Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). |
| [`normalized_laplacian_spectrum`](#normalized_laplacian_spectrum) | Gives the eigenvalues of the normalized Laplacian matrix. |
| [`spanning_tree_count`](#spanning_tree_count) | Tells you how many different spanning trees a graph has. |
| [`characteristic_polynomial`](#characteristic_polynomial) | Gives the exact polynomial whose roots are the adjacency eigenvalues. |
| [`laplacian_characteristic_polynomial`](#laplacian_characteristic_polynomial) | Gives the exact polynomial whose roots are the Laplacian eigenvalues. |
| [`chromatic_polynomial`](#chromatic_polynomial) | Tells you, for each number of colours, how many proper colourings the graph has. |
| [`chromatic_number`](#chromatic_number) | Tells you the fewest colours that colour the graph properly. |
| [`tutte_polynomial`](#tutte_polynomial) | Gives the Tutte polynomial of a graph. |
| [`matching_polynomial`](#matching_polynomial) | Counts the matchings of each size and gives them as one polynomial. |
| [`perfect_matching_count`](#perfect_matching_count) | Tells you how many ways you can pair all vertices so that each vertex is in one pair. |
| [`independence_polynomial`](#independence_polynomial) | Counts the independent sets of each size and gives them as one polynomial. |
| [`clique_polynomial`](#clique_polynomial) | Counts the cliques of each size and gives them as one polynomial. |
| [`independence_number`](#independence_number) | Tells you the size of the largest independent set. |
| [`clique_number`](#clique_number) | Tells you the size of the largest clique. |
| [`labeled_graph_count`](#labeled_graph_count) | Tells you how many different graphs you can draw on `n` named vertices. |
| [`connected_labeled_graph_count`](#connected_labeled_graph_count) | Tells you how many of the graphs on `n` named vertices are in one piece. |
| [`labeled_tree_count`](#labeled_tree_count) | Tells you how many trees you can build on `n` named vertices. |
| [`unlabeled_graph_count`](#unlabeled_graph_count) | Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices. |
| [`unlabeled_tree_count`](#unlabeled_tree_count) | Tells you how many trees on `n` vertices are different when you ignore the names of the vertices. |
| [`component_count`](#component_count) | Tells you how many separate pieces the graph has. |
| [`diameter`](#diameter) | Tells you the longest of all the shortest trips between two vertices. |
| [`radius`](#radius) | Tells you how far the best-placed vertex is from the vertex that is farthest from it. |
| [`wiener_index`](#wiener_index) | Adds up the shortest distances of all pairs of vertices. |
| [`girth`](#girth) | Tells you the length of the shortest cycle. |
| [`triangle_count`](#triangle_count) | Tells you how many triangles the graph has. |

Build a graph first with a constructor of the class `Math::RiceMath::GraphInvariants::Graph`, for example `Math::RiceMath::GraphInvariants::Graph->cycle(4)`. Pass the graph object to a function.

### `adjacency_spectrum`

- **In plain words:** Gives the eigenvalues of the adjacency matrix. Use it to study how the edges of a graph are laid out.

- **Call:** `adjacency_spectrum($g, \@out)`, after `use Math::RiceMath::GraphInvariants qw(adjacency_spectrum);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 1 to 32 vertices | 1 to 32 vertices |
  | `out` | array reference of numbers | none | the array that gets the eigenvalues | at least as many slots as vertices |

- **Result:** integer, unit: none. The number of values written, which is the number of vertices. The values are in `out`, from low to high. Perl has no single-precision mode: all values are double-precision numbers.

- **Errors:**
  - `InvalidInput`: `out` is too short. Pass an array with at least as many slots as vertices.
  - `NoValue`: the method does not settle after 64 sweeps. The graph gives no result. Try a different graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(adjacency_spectrum);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->complete(3);
my @out = (0) x $g->order;
my $count = adjacency_spectrum( $g, \@out );
print "$count values: ", join( q{ }, map { sprintf '%.4f', $_ } @out ), "\n";
```

```text
3 values: -1.0000 -1.0000 2.0000
```

- **Method:** Cyclic Jacobi iteration.

### `laplacian_spectrum`

- **In plain words:** Gives the eigenvalues of the Laplacian matrix. The number of zero values is the number of separate pieces of the graph. Use it for questions about connection and flow.

- **Call:** `laplacian_spectrum($g, \@out)`, after `use Math::RiceMath::GraphInvariants qw(laplacian_spectrum);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 1 to 32 vertices | 1 to 32 vertices |
  | `out` | array reference of numbers | none | the array that gets the eigenvalues | at least as many slots as vertices |

- **Result:** integer, unit: none. The number of values written. The values are in `out`, from low to high. Perl has no single-precision mode: all values are double-precision numbers.

- **Errors:**
  - `InvalidInput`: `out` is too short. Pass an array with at least as many slots as vertices.
  - `NoValue`: the method does not settle after 64 sweeps. The graph gives no result. Try a different graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(laplacian_spectrum);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->complete(4);
my @out = (0) x $g->order;
my $count = laplacian_spectrum( $g, \@out );
printf "%d values, the largest is %.4f\n", $count, $out[-1];
```

```text
4 values, the largest is 4.0000
```

- **Method:** Cyclic Jacobi iteration.

### `signless_laplacian_spectrum`

- **In plain words:** Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency). Use it to study the bipartite pieces of a graph.

- **Call:** `signless_laplacian_spectrum($g, \@out)`, after `use Math::RiceMath::GraphInvariants qw(signless_laplacian_spectrum);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 1 to 32 vertices | 1 to 32 vertices |
  | `out` | array reference of numbers | none | the array that gets the eigenvalues | at least as many slots as vertices |

- **Result:** integer, unit: none. The number of values written. The values are in `out`, from low to high. Perl has no single-precision mode: all values are double-precision numbers.

- **Errors:**
  - `InvalidInput`: `out` is too short. Pass an array with at least as many slots as vertices.
  - `NoValue`: the method does not settle after 64 sweeps. The graph gives no result. Try a different graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(signless_laplacian_spectrum);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->complete(3);
my @out = (0) x $g->order;
my $count = signless_laplacian_spectrum( $g, \@out );
print "$count values: ", join( q{ }, map { sprintf '%.4f', $_ } @out ), "\n";
```

```text
3 values: 1.0000 1.0000 4.0000
```

- **Method:** Cyclic Jacobi iteration.

### `normalized_laplacian_spectrum`

- **In plain words:** Gives the eigenvalues of the normalized Laplacian matrix. All values are between 0 and 2. Use it to compare graphs of different sizes.

- **Call:** `normalized_laplacian_spectrum($g, \@out)`, after `use Math::RiceMath::GraphInvariants qw(normalized_laplacian_spectrum);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 1 to 32 vertices | 1 to 32 vertices |
  | `out` | array reference of numbers | none | the array that gets the eigenvalues | at least as many slots as vertices |

- **Result:** integer, unit: none. The number of values written. The values are in `out`, from low to high. Perl has no single-precision mode: all values are double-precision numbers.

- **Errors:**
  - `InvalidInput`: `out` is too short. Pass an array with at least as many slots as vertices.
  - `NoValue`: the method does not settle after 64 sweeps. The graph gives no result. Try a different graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(normalized_laplacian_spectrum);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->complete(3);
my @out = (0) x $g->order;
my $count = normalized_laplacian_spectrum( $g, \@out );
printf "%d values, the largest is %.4f\n", $count, $out[-1];
```

```text
3 values, the largest is 1.5000
```

- **Method:** Cyclic Jacobi iteration.

### `spanning_tree_count`

- **In plain words:** Tells you how many different spanning trees a graph has. Use it to count the ways a network can keep every point joined with the fewest links.

- **Call:** `spanning_tree_count($g)`, after `use Math::RiceMath::GraphInvariants qw(spanning_tree_count);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** exact integer, unit: spanning trees. A whole number. A graph with no vertices gives 0.

- **Errors:**
  - `NoValue`: the result does not fit in a 128-bit whole number. Use a smaller graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(spanning_tree_count);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print spanning_tree_count($g), "\n";
```

```text
4
```

- **Method:** Determinant of a reduced Laplacian matrix, with three prime moduli (the matrix-tree theorem).

### `characteristic_polynomial`

- **In plain words:** Gives the exact polynomial whose roots are the adjacency eigenvalues. Use it when you need exact whole-number coefficients, not rounded decimals.

- **Call:** `characteristic_polynomial($g)`, after `use Math::RiceMath::GraphInvariants qw(characteristic_polynomial);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `IntPoly` object, unit: none. A polynomial with whole-number coefficients. The coefficients run from the constant term upward. `IntPoly` has the methods `coefficients` (an array reference of decimal strings), `coefficient($k)`, `degree` and `evaluate($x)`.

- **Errors:**
  - `NoValue`: the result does not fit in a 128-bit whole number. Use a smaller graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(characteristic_polynomial);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print join( q{ }, @{ characteristic_polynomial($g)->coefficients } ), "\n";
```

```text
0 0 -4 0 1
```

- **Method:** Faddeev-LeVerrier recursion.

### `laplacian_characteristic_polynomial`

- **In plain words:** Gives the exact polynomial whose roots are the Laplacian eigenvalues. Use it for exact work on the Laplacian spectrum.

- **Call:** `laplacian_characteristic_polynomial($g)`, after `use Math::RiceMath::GraphInvariants qw(laplacian_characteristic_polynomial);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `IntPoly` object, unit: none. A polynomial with whole-number coefficients. The coefficients run from the constant term upward. `IntPoly` has the methods `coefficients` (an array reference of decimal strings), `coefficient($k)`, `degree` and `evaluate($x)`.

- **Errors:**
  - `NoValue`: the result does not fit in a 128-bit whole number. Use a smaller graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(laplacian_characteristic_polynomial);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->complete(3);
print join( q{ }, @{ laplacian_characteristic_polynomial($g)->coefficients } ), "\n";
```

```text
0 9 -6 1
```

- **Method:** Faddeev-LeVerrier recursion.

### `chromatic_polynomial`

- **In plain words:** Tells you, for each number of colours, how many proper colourings the graph has. Use it for timetable and map-colour questions.

- **Call:** `chromatic_polynomial($g)`, after `use Math::RiceMath::GraphInvariants qw(chromatic_polynomial);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `IntPoly` object, unit: none. A polynomial in the number of colours, with whole-number coefficients. The coefficients run from the constant term upward. `IntPoly` has the methods `coefficients` (an array reference of decimal strings), `coefficient($k)`, `degree` and `evaluate($x)`.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(chromatic_polynomial);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print join( q{ }, @{ chromatic_polynomial($g)->coefficients } ), "\n";
```

```text
0 -3 6 -4 1
```

- **Method:** Deletion and contraction of edges.

### `chromatic_number`

- **In plain words:** Tells you the fewest colours that colour the graph properly. Use it to find how many time slots or radio channels you need.

- **Call:** `chromatic_number($g)`, after `use Math::RiceMath::GraphInvariants qw(chromatic_number);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** integer, unit: colours. A whole number of colours.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(chromatic_number);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print chromatic_number($g), "\n";
```

```text
2
```

- **Method:** Search for the smallest number of colours that works.

### `tutte_polynomial`

- **In plain words:** Gives the Tutte polynomial of a graph. You can read counts from it, such as the number of spanning trees. Use it when you want many facts from one result.

- **Call:** `tutte_polynomial($g)`, after `use Math::RiceMath::GraphInvariants qw(tutte_polynomial);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph with 0 to 24 edges and at most 32 vertices | 0 to 24 edges |

- **Result:** `TuttePoly` object, unit: none. A polynomial in two variables, with whole-number coefficients. `TuttePoly` has the methods `coefficient($i, $j)` (the coefficient of x^i y^j), `x_degree` and `y_degree`.

- **Errors:**
  - `InvalidInput`: the graph has more than 24 edges. Use a graph with at most 24 edges.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(tutte_polynomial);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->complete(3);
my $p = tutte_polynomial($g);
for my $i ( 0 .. $p->x_degree ) {
    for my $j ( 0 .. $p->y_degree ) {
        my $c = $p->coefficient( $i, $j );
        print "$c * x^$i * y^$j\n" if $c;
    }
}
```

```text
1 * x^0 * y^1
1 * x^1 * y^0
1 * x^2 * y^0
```

- **Method:** Deletion and contraction of edges.

### `matching_polynomial`

- **In plain words:** Counts the matchings of each size and gives them as one polynomial. Use it for pairing problems, such as pairing workers with tasks.

- **Call:** `matching_polynomial($g)`, after `use Math::RiceMath::GraphInvariants qw(matching_polynomial);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `IntPoly` object, unit: none. A polynomial with whole-number coefficients. The coefficients run from the constant term upward. `IntPoly` has the methods `coefficients` (an array reference of decimal strings), `coefficient($k)`, `degree` and `evaluate($x)`.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(matching_polynomial);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print join( q{ }, @{ matching_polynomial($g)->coefficients } ), "\n";
```

```text
2 0 -4 0 1
```

- **Method:** Recursion on edges and vertices.

### `perfect_matching_count`

- **In plain words:** Tells you how many ways you can pair all vertices so that each vertex is in one pair. It gives 0 when no such pairing exists.

- **Call:** `perfect_matching_count($g)`, after `use Math::RiceMath::GraphInvariants qw(perfect_matching_count);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** exact integer, unit: perfect matchings. A whole number.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(perfect_matching_count);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print perfect_matching_count($g), "\n";
```

```text
2
```

- **Method:** Recursion on sets of vertices.

### `independence_polynomial`

- **In plain words:** Counts the independent sets of each size and gives them as one polynomial. Use it when you pick items that must not touch.

- **Call:** `independence_polynomial($g)`, after `use Math::RiceMath::GraphInvariants qw(independence_polynomial);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `IntPoly` object, unit: none. A polynomial with whole-number coefficients. The coefficients run from the constant term upward. `IntPoly` has the methods `coefficients` (an array reference of decimal strings), `coefficient($k)`, `degree` and `evaluate($x)`.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(independence_polynomial);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print join( q{ }, @{ independence_polynomial($g)->coefficients } ), "\n";
```

```text
1 4 2
```

- **Method:** Recursion on vertices.

### `clique_polynomial`

- **In plain words:** Counts the cliques of each size and gives them as one polynomial. Use it to study tight groups in a network.

- **Call:** `clique_polynomial($g)`, after `use Math::RiceMath::GraphInvariants qw(clique_polynomial);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** `IntPoly` object, unit: none. A polynomial with whole-number coefficients. The coefficients run from the constant term upward. `IntPoly` has the methods `coefficients` (an array reference of decimal strings), `coefficient($k)`, `degree` and `evaluate($x)`.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(clique_polynomial);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->complete(3);
print join( q{ }, @{ clique_polynomial($g)->coefficients } ), "\n";
```

```text
1 3 3 1
```

- **Method:** Recursion on vertices.

### `independence_number`

- **In plain words:** Tells you the size of the largest independent set. Use it to find the most items you can pick when no two may touch.

- **Call:** `independence_number($g)`, after `use Math::RiceMath::GraphInvariants qw(independence_number);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** integer, unit: vertices. A whole number of vertices.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(independence_number);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print independence_number($g), "\n";
```

```text
2
```

- **Method:** Search over sets of vertices.

### `clique_number`

- **In plain words:** Tells you the size of the largest clique. Use it to find the biggest group in which everyone knows everyone.

- **Call:** `clique_number($g)`, after `use Math::RiceMath::GraphInvariants qw(clique_number);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** integer, unit: vertices. A whole number of vertices.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(clique_number);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->complete(4);
print clique_number($g), "\n";
```

```text
4
```

- **Method:** Search over sets of vertices.

### `labeled_graph_count`

- **In plain words:** Tells you how many different graphs you can draw on `n` named vertices.

- **Call:** `labeled_graph_count($n)`, after `use Math::RiceMath::GraphInvariants qw(labeled_graph_count);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | vertices | the number of vertices | from 0 to 16 |

- **Result:** exact integer (`Math::BigInt` when large), unit: graphs. A whole number.

- **Errors:**
  - `InvalidInput`: `n` is above 16. Use `n` from 0 to 16.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(labeled_graph_count);

print labeled_graph_count(4), "\n";
```

```text
64
```

- **Method:** The formula 2 to the power of n(n-1)/2.

### `connected_labeled_graph_count`

- **In plain words:** Tells you how many of the graphs on `n` named vertices are in one piece.

- **Call:** `connected_labeled_graph_count($n)`, after `use Math::RiceMath::GraphInvariants qw(connected_labeled_graph_count);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | vertices | the number of vertices | from 0 to 16 |

- **Result:** exact integer (`Math::BigInt` when large), unit: graphs. A whole number.

- **Errors:**
  - `InvalidInput`: `n` is above 16. Use `n` from 0 to 16.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(connected_labeled_graph_count);

print connected_labeled_graph_count(4), "\n";
```

```text
38
```

- **Method:** A recurrence over the sizes of the pieces.

### `labeled_tree_count`

- **In plain words:** Tells you how many trees you can build on `n` named vertices.

- **Call:** `labeled_tree_count($n)`, after `use Math::RiceMath::GraphInvariants qw(labeled_tree_count);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | vertices | the number of vertices | from 0 to 28 |

- **Result:** exact integer (`Math::BigInt` when large), unit: trees. A whole number.

- **Errors:**
  - `InvalidInput`: `n` is above 28. Use `n` from 0 to 28.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(labeled_tree_count);

print labeled_tree_count(5), "\n";
```

```text
125
```

- **Method:** Cayley's formula: n to the power of n-2.

### `unlabeled_graph_count`

- **In plain words:** Tells you how many graphs on `n` vertices are different when you ignore the names of the vertices.

- **Call:** `unlabeled_graph_count($n)`, after `use Math::RiceMath::GraphInvariants qw(unlabeled_graph_count);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | vertices | the number of vertices | from 0 to 16 |

- **Result:** exact integer (`Math::BigInt` when large), unit: graphs. A whole number.

- **Errors:**
  - `InvalidInput`: `n` is above 16. Use `n` from 0 to 16.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(unlabeled_graph_count);

print unlabeled_graph_count(5), "\n";
```

```text
34
```

- **Method:** Counting by the cycle types of the renamings of vertices.

### `unlabeled_tree_count`

- **In plain words:** Tells you how many trees on `n` vertices are different when you ignore the names of the vertices.

- **Call:** `unlabeled_tree_count($n)`, after `use Math::RiceMath::GraphInvariants qw(unlabeled_tree_count);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | vertices | the number of vertices | from 0 to 84 |

- **Result:** exact integer (`Math::BigInt` when large), unit: trees. A whole number.

- **Errors:**
  - `InvalidInput`: `n` is above 84. Use `n` from 0 to 84.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(unlabeled_tree_count);

print unlabeled_tree_count(10), "\n";
```

```text
106
```

- **Method:** Counting of rooted trees, then a correction for the root.

### `component_count`

- **In plain words:** Tells you how many separate pieces the graph has. Use it to check that a network is in one piece.

- **Call:** `component_count($g)`, after `use Math::RiceMath::GraphInvariants qw(component_count);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** integer, unit: components. A whole number. A graph with no vertices gives 0.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(component_count);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->from_edges(4, [[0,1],[2,3]]);
print component_count($g), "\n";
```

```text
2
```

- **Method:** Search from each vertex that is not yet reached.

### `diameter`

- **In plain words:** Tells you the longest of all the shortest trips between two vertices. Use it to find the worst case for a message that crosses a network.

- **Call:** `diameter($g)`, after `use Math::RiceMath::GraphInvariants qw(diameter);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a connected graph, 1 to 32 vertices | 1 to 32 vertices |

- **Result:** integer, unit: edges. A whole number of edges.

- **Errors:**
  - `NoValue`: the graph has no vertices, or the graph is not connected. Use a graph that is not empty and is connected.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(diameter);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->path(4);
print diameter($g), "\n";
```

```text
3
```

- **Method:** Breadth-first search from each vertex.

### `radius`

- **In plain words:** Tells you how far the best-placed vertex is from the vertex that is farthest from it. Use it to find how well one hub can reach all points.

- **Call:** `radius($g)`, after `use Math::RiceMath::GraphInvariants qw(radius);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a connected graph, 1 to 32 vertices | 1 to 32 vertices |

- **Result:** integer, unit: edges. A whole number of edges.

- **Errors:**
  - `NoValue`: the graph has no vertices, or the graph is not connected. Use a graph that is not empty and is connected.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(radius);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->path(4);
print radius($g), "\n";
```

```text
2
```

- **Method:** Breadth-first search from each vertex.

### `wiener_index`

- **In plain words:** Adds up the shortest distances of all pairs of vertices. Use it as one number for how spread out a network is.

- **Call:** `wiener_index($g)`, after `use Math::RiceMath::GraphInvariants qw(wiener_index);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a connected graph, 1 to 32 vertices | 1 to 32 vertices |

- **Result:** integer, unit: edges, summed over pairs. A whole number.

- **Errors:**
  - `NoValue`: the graph has no vertices, or the graph is not connected. Use a graph that is not empty and is connected.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(wiener_index);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->path(4);
print wiener_index($g), "\n";
```

```text
10
```

- **Method:** Breadth-first search from each vertex.

### `girth`

- **In plain words:** Tells you the length of the shortest cycle. Use it to find the tightest loop in a network.

- **Call:** `girth($g)`, after `use Math::RiceMath::GraphInvariants qw(girth);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** integer, unit: edges. A whole number of edges.

- **Errors:**
  - `NoValue`: the graph has no cycle. Use a graph that has a cycle.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(girth);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->cycle(4);
print girth($g), "\n";
```

```text
4
```

- **Method:** Breadth-first search from each vertex.

### `triangle_count`

- **In plain words:** Tells you how many triangles the graph has. A triangle is three vertices that are all joined. Use it to measure how tightly a network groups.

- **Call:** `triangle_count($g)`, after `use Math::RiceMath::GraphInvariants qw(triangle_count);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `Graph` object | none | a graph, 0 to 32 vertices | 0 to 32 vertices |

- **Result:** integer, unit: triangles. A whole number.

- **Errors:** This function gives no error for a valid graph.

- **Example:**

```perl
use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(triangle_count);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->complete(4);
print triangle_count($g), "\n";
```

```text
4
```

- **Method:** Count of shared neighbours on each edge.

## Errors

Fallible calls throw an object. Its class derives from `Math::RiceMath::GraphInvariants::Error`. Catch it with `eval`, and read `$@` at once. Test the class with `ref` and `->isa`. The object turns into its message text when you print it.

| Class | Fields | Cause and correction |
|---|---|---|
| `Math::RiceMath::GraphInvariants::Error::InvalidInput` | `kind` (`InvalidInput`), `message`, `name`, `reason` | An argument is wrong: a bad size, a loop, a repeated edge, or an output array that is too short. Correct the argument. |
| `Math::RiceMath::GraphInvariants::Error::NoValue` | `kind` (`NoValue`), `message`, `reason` | The answer does not exist or does not fit: a missing distance or cycle, an integer overflow, or a Jacobi run that does not settle in 64 sweeps. Change the graph. |

```perl
my $graph = Math::RiceMath::GraphInvariants::Graph->empty(0);
my $ok    = eval { diameter($graph); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::GraphInvariants::Error::NoValue') ) {
        print 'No value: ', $error->reason, "\n";
    }
}
```

The Quick start has a complete program that catches an error. The empty graph has characteristic, independence and matching polynomial 1, and spanning tree count 0.

## Number types

- **Exact counts:** Perl scalars, or `Math::BigInt` objects when the number is large. Print them with `"$value"` or `%s` to keep all digits. Do not turn them into floats.
- **Polynomials:** `IntPoly` has signed 128-bit coefficients, from the constant term upward. `coefficients` gives decimal strings. `TuttePoly` has coefficients up to 64 bits.
- **Spectra:** Perl floating-point numbers (double precision). Perl has no single-precision mode.
- **Graphs:** at most 32 vertices. Bitsets use bit v for vertex v.

## Accuracy

- **Exact results** keep the 128-bit limits of the reference code. The tests compare them with reference values from other tools. They must be equal.
- **Spectra** use Perl floating-point arithmetic and square roots. The tests compare the reference code with values from high-precision tools. The largest error was 5.201 in units of machine epsilon times the size of the matrix values. The test limit is 64 of these units. Compare Perl spectra with a bound, not with `==`.

## Release notes

Newest first. This list shows what a Perl user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-graph-invariants/blob/main/CHANGELOG.md).

- **Unreleased:** the module `Math::RiceMath::GraphInvariants` 0.1.2 is in the repository. It is pure Perl and has all the functions, the graph builders, `IntPoly` and `TuttePoly`, and the two error classes. Build it from a checkout. CPAN does not have it.

## Help

To report a fault or ask a question, use the [issues page](https://github.com/ricemath/ricemath-graph-invariants/issues).

## Technical notes

This part is for people who work on the module. Users do not need it.

### Why this route

This port implements the mathematics in Perl rather than calling the C library.
It needs no compiler, Rust installation, shared library, or runtime module outside
Perl core. Core Math::BigInt preserves exact integer arithmetic; the port keeps
the Rust integer bounds and reports overflow rather than wrapping. Spectra use
Perl floating-point arithmetic and square roots, so compare with a numerical
bound rather than expecting Rust/libm bits on every platform.

### API of the other functions and the graph class

Import functions explicitly with `use Math::RiceMath::GraphInvariants qw(...)`;
nothing is exported by default. Each row below names one optional export.
`g` is a Graph object, `n` a nonnegative vertex count, `v` a zero-based vertex,
`k` an integer, and `out` an array reference. Counts are exact scalars, sometimes
Math::BigInt objects; stringify them with `"$value"` or `%s` to preserve digits.
Avoid coercing large exact values to floating point.

Graphs are simple, undirected and unweighted, with at most 32 vertices.
Limits describe supported inputs, not practical running times. Colouring,
Tutte, matching, independence and domination routines can take exponential time.

#### Graph constructors and methods

Use `Math::RiceMath::GraphInvariants::Graph` as the class (abbreviated `G` here).
Prefer checked constructors over `new(n => n, adj => ARRAY)`, which constructs
raw fields without validation. Endpoints must be in range, without loops or
repeated undirected edges. Graph edits return a new graph.

| Method | Arguments | Result |
|---|---|---|
| `G->empty`, `G->complete` | n, 0..32 | Graph |
| `G->path` | n, 0..32 | Graph |
| `G->star` | n, 1..32 | Graph |
| `G->cycle` | n, 3..32 | Graph |
| `G->wheel` | n, 4..32 | Graph |
| `G->from_edges` | n, `[[u,v], ...]` | Graph |
| `G->complete_bipartite` | a, b; a+b <= 32 | Graph |
| `G->hypercube` | d, 0..5 | Graph with 2^d vertices |
| `G->grid` | r, c; nonnegative, r*c <= 32 | Graph |
| `G->petersen` | none | Graph on 10 vertices |
| `G->new` | `n => n, adj => ARRAY` | Raw Graph |
| `order`, `size` | none | Vertex count, edge count |
| `has_edge` | u, v | Boolean |
| `neighbors`, `degree` | v | Neighbor bitset, degree |
| `vertex_set` | none | Vertex bitset |
| `complement`, `copy` | none | Graph |
| `equals` | other Graph | Boolean |
| `with_edge`, `without_edge` | u, v | Graph |
| `without_vertex` | v | Graph with remaining vertices renumbered |
| `contract` | u, v | Graph with vertices contracted |
| `edges` | none | Iterator; `next_edge` returns `[u,v]`, then undef |

Bitsets use bit v for vertex v. The package functions `Graph::bit(v)`,
`Graph::low_bits(n)` and `Graph::lowest(bits)` provide bit helpers;
`lowest(0)` returns 32. `G->MAX_VERTICES` is 32.

#### Characteristic polynomials and walks

| Function | Arguments | Result |
|---|---|---|
| `characteristic_polynomial` | g | IntPoly, det(xI-A) |
| `laplacian_characteristic_polynomial` | g | IntPoly, det(xI-(D-A)) |
| `signless_laplacian_characteristic_polynomial` | g | IntPoly, det(xI-(D+A)) |
| `distance_characteristic_polynomial` | connected g | IntPoly of the distance matrix |
| `seidel_characteristic_polynomial` | g | IntPoly of J-I-2A |
| `walk_count` | g, k in 0..128 | u128 count, sum of entries of A^k |
| `closed_walk_count` | g, k in 0..128 | u128 count, trace of A^k |

#### Colouring

| Function | Arguments | Result |
|---|---|---|
| `chromatic_polynomial` | g | IntPoly, proper colourings as a function of k |
| `chromatic_number` | g | Minimum vertex colours |
| `line_graph` | g with at most 32 edges | Graph whose vertices represent edges of g |
| `chromatic_index` | g with at most 32 edges | Minimum edge colours |
| `acyclic_orientation_count` | g | Exact count, absolute chromatic polynomial at -1 |
| `proper_colouring_count` | g, k | Exact count, chromatic polynomial at k |

#### Families

All twelve functions return Math::BigInt values bounded by u128; an intermediate
overflow can also give NoValue. The supported n ranges are listed below.

| Function | Arguments | Result |
|---|---|---|
| `labeled_graph_count` | n in 0..16 | Labeled simple graph count |
| `connected_labeled_graph_count` | n in 0..16 | Connected labeled graph count |
| `labeled_tree_count` | n in 0..28 | Labeled tree count |
| `unlabeled_graph_count` | n in 0..16 | Unlabeled simple graph count |
| `unlabeled_tree_count` | n in 0..84 | Unlabeled unrooted tree count |
| `labeled_rooted_tree_count` | n in 0..27 | Labeled rooted tree count |
| `labeled_forest_count` | n in 0..28 | Labeled forest count |
| `unlabeled_rooted_tree_count` | n in 0..84 | Unlabeled rooted tree count |
| `unlabeled_connected_graph_count` | n in 0..16 | Connected unlabeled graph count |
| `unlabeled_forest_count` | n in 0..84 | Unlabeled forest count |
| `labeled_even_graph_count` | n in 0..17 | Labeled graphs with all degrees even |
| `labeled_bicoloured_graph_count` | n in 0..20 | Labeled graphs with a designated proper two-colouring |

#### Independence, domination and matching

| Function | Arguments | Result |
|---|---|---|
| `independence_polynomial` | g | IntPoly counting independent sets by size |
| `clique_polynomial` | g | IntPoly counting cliques by size |
| `independence_number` | g | Largest independent-set size |
| `clique_number` | g | Largest clique size |
| `domination_polynomial` | g, at most 24 vertices | IntPoly counting dominating sets by size |
| `domination_number` | g, at most 24 vertices | Least dominating-set size |
| `independent_domination_number` | g | Least maximal independent-set size |
| `vertex_cover_number` | g | Least vertex-cover size |
| `matching_polynomial` | g | IntPoly, coefficient (-1)^k m_k at x^(n-2k) |
| `perfect_matching_count` | g | Exact perfect-matching count |
| `matching_number` | g | Maximum matching size |
| `maximum_matching` | g, out with at least floor(n/2) slots | Pair count; writes `[u,v]` pairs, preserves later slots |
| `hosoya_index` | g | Count of all matchings, including the empty matching |
| `edge_cover_number` | g without isolates | Least edge-cover size |

#### Distances and cycles

Distances count edges. Distance aggregates require a nonempty connected graph.

| Function | Arguments | Result |
|---|---|---|
| `component_count` | g | Number of connected components |
| `diameter` | g | Largest eccentricity |
| `radius` | g | Smallest eccentricity |
| `wiener_index` | g | Sum of unordered pair distances |
| `girth` | g with a cycle | Shortest cycle length |
| `triangle_count` | g | Number of unordered triangles |
| `eccentricity` | g, v | Greatest distance from v |
| `center` | g | Bitset of vertices with minimum eccentricity |
| `periphery` | g | Bitset of vertices with maximum eccentricity |
| `is_bipartite` | g | Boolean; true when no odd cycle exists |
| `odd_girth` | g with an odd cycle | Shortest odd-cycle length |
| `hyper_wiener_index` | g | Sum of (d*d+d)/2 over unordered pairs |
| `degree_distance` | g | Sum of (deg(u)+deg(v))*d over unordered pairs |
| `gutman_index` | g | Sum of deg(u)*deg(v)*d over unordered pairs |

#### Spectra, trees and Tutte specializations

Spectrum outputs must have at least n slots. Each spectrum writes the first n
values in ascending order, preserves later slots, and returns n. The normalized
Laplacian uses zero diagonal entries for isolated vertices. There is no f32 mode.

| Function | Arguments | Result |
|---|---|---|
| `adjacency_spectrum` | g, out | Count; writes eigenvalues of A |
| `laplacian_spectrum` | g, out | Count; writes eigenvalues of D-A |
| `signless_laplacian_spectrum` | g, out | Count; writes eigenvalues of D+A |
| `normalized_laplacian_spectrum` | g, out | Count; writes eigenvalues of I-D^(-1/2) A D^(-1/2) |
| `spanning_tree_count` | g | Exact u128 count; zero for empty or disconnected g |
| `tutte_polynomial` | g, at most 24 edges | TuttePoly |
| `flow_polynomial` | g, at most 24 edges | IntPoly, nowhere-zero flows |
| `reliability_polynomial` | g, at most 24 edges | IntPoly, all-terminal reliability in edge survival probability |

#### Polynomial objects

The classes `Math::RiceMath::GraphInvariants::IntPoly` and
`Math::RiceMath::GraphInvariants::TuttePoly` load through the main module.
An IntPoly has degree at most 32 and signed i128 coefficients, stored from x^0
upward. `IntPoly->from_coefficients(ARRAY)` or `->new(coeffs => ARRAY)`
constructs it; trailing zeros are trimmed. `coefficients` returns a copy as an
array reference of decimal strings; `coefficient(k)` returns zero outside the
degree; `degree` returns the degree and `evaluate(x)` uses checked i128 Horner
arithmetic. The zero polynomial has degree zero.

A TuttePoly has u64 coefficients and x/y degrees at most 24.
`TuttePoly->from_coefficients(dx, dy, ARRAY)` accepts row-major coefficients
with y varying fastest. The equivalent constructor is
`->new(dx => dx, dy => dy, coeffs => ARRAY)`. Read with `coefficient(i,j)`,
`x_degree` and `y_degree`; absent terms are zero. `add(i,j,v)` checks u64
addition. `evaluate(x,y)` uses checked i128 Horner arithmetic.

### Lint and tests

Run the complete check from the repository root with `tools/gate.sh`. Its Perl
steps check every `.pm`, `.t`, `.pl` and Makefile.PL with `perl -c`, check module
POD with `podchecker`, run perlcritic at severity 3 with `perl/.perlcriticrc`,
check that perltidy with `perl/.perltidyrc` makes no change, and run
`prove -I perl/lib -r perl/t`. Optional perlcritic/perltidy checks run when those
tools are installed; prove runs when Test2::V0 is installed. No new runtime
dependency is needed. Lint exceptions must name the policy and a reason:
`## no critic (Policy::Name) -- reason`.

The tests require Test2::V0. The CPAN distribution includes the generated
fixtures. Run `perl Makefile.PL` and `make test` in an unpacked distribution.
The documentation and distribution checks need a repository checkout.
To run these checks from the repository root:

```sh
prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t
```

`20-docs.t` checks the script, each output line and every optional export name.
`21-dist.t` copies the distribution to a temporary directory, runs
`perl Makefile.PL`, `make distcheck` and `make dist`, then checks that the tarball
contains every MANIFEST entry. It validates the package metadata.
It skips with a reason if make is missing and
removes its temporary copy automatically. It leaves no build files in the tree.
The gate also unpacks the tarball in a second temporary directory.
It runs `perl Makefile.PL` and `make test` there.
These checks use no network access. Nothing is uploaded to CPAN.

### Where the pieces are

The module POD under [`perl/lib/`](https://github.com/ricemath/ricemath-graph-invariants/blob/main/perl/lib/) holds the contract of each module.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
