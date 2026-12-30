<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_graphinv.h
// Change the generator or the header instead.

declare(strict_types=1);

namespace RiceMath\GraphInvariants;

/** Every call of the C library, as a static method. */
final class GraphInvariants
{
    /** Call `rm_graphinv_error_kind`. */
    public static function errorKind(int $code): ErrorKind
    {
        return ErrorKind::fromKind(Native::ffi()->rm_graphinv_error_kind($code));
    }

    /** Call `rm_graphinv_error_kind_name`. */
    public static function errorKindName(int $code): string
    {
        return Native::text(Native::ffi()->rm_graphinv_error_kind_name($code));
    }

    /** Call `rm_graphinv_version`. */
    public static function version(): string
    {
        return Native::text(Native::ffi()->rm_graphinv_version());
    }

    /** Call `rm_graphinv_graph_empty`. */
    public static function graphEmpty(int $n): Graph
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_graph');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_graph_empty(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readGraph($out);
    }

    /** Call `rm_graphinv_graph_path`. */
    public static function graphPath(int $n): Graph
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_graph');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_graph_path(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readGraph($out);
    }

    /** Call `rm_graphinv_graph_cycle`. */
    public static function graphCycle(int $n): Graph
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_graph');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_graph_cycle(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readGraph($out);
    }

    /** Call `rm_graphinv_graph_complete`. */
    public static function graphComplete(int $n): Graph
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_graph');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_graph_complete(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readGraph($out);
    }

    /** Call `rm_graphinv_graph_star`. */
    public static function graphStar(int $n): Graph
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_graph');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_graph_star(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readGraph($out);
    }

    /** Call `rm_graphinv_graph_wheel`. */
    public static function graphWheel(int $n): Graph
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_graph');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_graph_wheel(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readGraph($out);
    }

    /** Call `rm_graphinv_graph_hypercube`. */
    public static function graphHypercube(int $d): Graph
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_graph');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_graph_hypercube(
            Native::size($d, 'd'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readGraph($out);
    }

    /** Call `rm_graphinv_graph_complete_bipartite`. */
    public static function graphCompleteBipartite(int $a, int $b): Graph
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_graph');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_graph_complete_bipartite(
            Native::size($a, 'a'),
            Native::size($b, 'b'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readGraph($out);
    }

    /** Call `rm_graphinv_graph_grid`. */
    public static function graphGrid(int $r, int $c): Graph
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_graph');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_graph_grid(
            Native::size($r, 'r'),
            Native::size($c, 'c'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readGraph($out);
    }

    /** Call `rm_graphinv_graph_petersen`. */
    public static function graphPetersen(): Graph
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_graph');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_graph_petersen(
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readGraph($out);
    }

    /** Call `rm_graphinv_graph_from_edges`. */
    public static function graphFromEdges(int $n, array $edges): Graph
    {
        $ffi = Native::ffi();
        if (count($edges) % 2 !== 0) {
            throw new \InvalidArgumentException('edges needs pairs of vertices');
        }
        $flat = Native::buffer('size_t', count($edges));
        foreach (array_values($edges) as $i => $vertex) {
            $flat[$i] = Native::size($vertex, 'edges');
        }
        $out = $ffi->new('rm_graphinv_graph');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_graph_from_edges(
            Native::size($n, 'n'),
            $flat,
            intdiv(count($edges), 2),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readGraph($out);
    }

    /** Call `rm_graphinv_adjacency_spectrum`. */
    public static function adjacencySpectrum(Graph $g, ?int $outLen = null): array
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $outLen ??= $g->n;
        $out = Native::buffer('double', $outLen);
        $count = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_adjacency_spectrum(
            \FFI::addr($graph),
            $out,
            $outLen,
            \FFI::addr($count),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::list($out, (int) $count->cdata);
    }

    /** Call `rm_graphinv_adjacency_spectrum_f32`. */
    public static function adjacencySpectrumF32(Graph $g, ?int $outLen = null): array
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $outLen ??= $g->n;
        $out = Native::buffer('float', $outLen);
        $count = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_adjacency_spectrum_f32(
            \FFI::addr($graph),
            $out,
            $outLen,
            \FFI::addr($count),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::list($out, (int) $count->cdata);
    }

    /** Call `rm_graphinv_laplacian_spectrum`. */
    public static function laplacianSpectrum(Graph $g, ?int $outLen = null): array
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $outLen ??= $g->n;
        $out = Native::buffer('double', $outLen);
        $count = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_laplacian_spectrum(
            \FFI::addr($graph),
            $out,
            $outLen,
            \FFI::addr($count),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::list($out, (int) $count->cdata);
    }

    /** Call `rm_graphinv_laplacian_spectrum_f32`. */
    public static function laplacianSpectrumF32(Graph $g, ?int $outLen = null): array
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $outLen ??= $g->n;
        $out = Native::buffer('float', $outLen);
        $count = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_laplacian_spectrum_f32(
            \FFI::addr($graph),
            $out,
            $outLen,
            \FFI::addr($count),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::list($out, (int) $count->cdata);
    }

    /** Call `rm_graphinv_signless_laplacian_spectrum`. */
    public static function signlessLaplacianSpectrum(Graph $g, ?int $outLen = null): array
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $outLen ??= $g->n;
        $out = Native::buffer('double', $outLen);
        $count = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_signless_laplacian_spectrum(
            \FFI::addr($graph),
            $out,
            $outLen,
            \FFI::addr($count),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::list($out, (int) $count->cdata);
    }

    /** Call `rm_graphinv_signless_laplacian_spectrum_f32`. */
    public static function signlessLaplacianSpectrumF32(Graph $g, ?int $outLen = null): array
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $outLen ??= $g->n;
        $out = Native::buffer('float', $outLen);
        $count = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_signless_laplacian_spectrum_f32(
            \FFI::addr($graph),
            $out,
            $outLen,
            \FFI::addr($count),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::list($out, (int) $count->cdata);
    }

    /** Call `rm_graphinv_normalized_laplacian_spectrum`. */
    public static function normalizedLaplacianSpectrum(Graph $g, ?int $outLen = null): array
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $outLen ??= $g->n;
        $out = Native::buffer('double', $outLen);
        $count = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_normalized_laplacian_spectrum(
            \FFI::addr($graph),
            $out,
            $outLen,
            \FFI::addr($count),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::list($out, (int) $count->cdata);
    }

    /** Call `rm_graphinv_normalized_laplacian_spectrum_f32`. */
    public static function normalizedLaplacianSpectrumF32(Graph $g, ?int $outLen = null): array
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $outLen ??= $g->n;
        $out = Native::buffer('float', $outLen);
        $count = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_normalized_laplacian_spectrum_f32(
            \FFI::addr($graph),
            $out,
            $outLen,
            \FFI::addr($count),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::list($out, (int) $count->cdata);
    }

    /** Call `rm_graphinv_characteristic_polynomial`. */
    public static function characteristicPolynomial(Graph $g): Polynomial
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_poly');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_characteristic_polynomial(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readPoly($out);
    }

    /** Call `rm_graphinv_laplacian_characteristic_polynomial`. */
    public static function laplacianCharacteristicPolynomial(Graph $g): Polynomial
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_poly');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_laplacian_characteristic_polynomial(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readPoly($out);
    }

    /** Call `rm_graphinv_chromatic_polynomial`. */
    public static function chromaticPolynomial(Graph $g): Polynomial
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_poly');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_chromatic_polynomial(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readPoly($out);
    }

    /** Call `rm_graphinv_matching_polynomial`. */
    public static function matchingPolynomial(Graph $g): Polynomial
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_poly');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_matching_polynomial(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readPoly($out);
    }

    /** Call `rm_graphinv_independence_polynomial`. */
    public static function independencePolynomial(Graph $g): Polynomial
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_poly');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_independence_polynomial(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readPoly($out);
    }

    /** Call `rm_graphinv_clique_polynomial`. */
    public static function cliquePolynomial(Graph $g): Polynomial
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_poly');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_clique_polynomial(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readPoly($out);
    }

    /** Call `rm_graphinv_tutte_polynomial`. */
    public static function tuttePolynomial(Graph $g): Tutte
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_tutte');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_tutte_polynomial(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readTutte($out);
    }

    /** Call `rm_graphinv_chromatic_number`. */
    public static function chromaticNumber(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_chromatic_number(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_independence_number`. */
    public static function independenceNumber(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_independence_number(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_clique_number`. */
    public static function cliqueNumber(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_clique_number(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_component_count`. */
    public static function componentCount(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_component_count(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_diameter`. */
    public static function diameter(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_diameter(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_radius`. */
    public static function radius(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_radius(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_girth`. */
    public static function girth(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_girth(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_triangle_count`. */
    public static function triangleCount(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('uint64_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_triangle_count(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_wiener_index`. */
    public static function wienerIndex(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('uint64_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_wiener_index(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_perfect_matching_count`. */
    public static function perfectMatchingCount(Graph $g): UInt128
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_perfect_matching_count(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_spanning_tree_count`. */
    public static function spanningTreeCount(Graph $g): UInt128
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_spanning_tree_count(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_labeled_graph_count`. */
    public static function labeledGraphCount(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_labeled_graph_count(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_connected_labeled_graph_count`. */
    public static function connectedLabeledGraphCount(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_connected_labeled_graph_count(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_labeled_tree_count`. */
    public static function labeledTreeCount(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_labeled_tree_count(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_unlabeled_graph_count`. */
    public static function unlabeledGraphCount(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_unlabeled_graph_count(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_unlabeled_tree_count`. */
    public static function unlabeledTreeCount(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_unlabeled_tree_count(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_signless_laplacian_characteristic_polynomial`. */
    public static function signlessLaplacianCharacteristicPolynomial(Graph $g): Polynomial
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_poly');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_signless_laplacian_characteristic_polynomial(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readPoly($out);
    }

    /** Call `rm_graphinv_distance_characteristic_polynomial`. */
    public static function distanceCharacteristicPolynomial(Graph $g): Polynomial
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_poly');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_distance_characteristic_polynomial(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readPoly($out);
    }

    /** Call `rm_graphinv_seidel_characteristic_polynomial`. */
    public static function seidelCharacteristicPolynomial(Graph $g): Polynomial
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_poly');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_seidel_characteristic_polynomial(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readPoly($out);
    }

    /** Call `rm_graphinv_line_graph`. */
    public static function lineGraph(Graph $g): Graph
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_graph');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_line_graph(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readGraph($out);
    }

    /** Call `rm_graphinv_line_graph_f32`. */
    public static function lineGraphF32(Graph $g): Graph
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_graph');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_line_graph_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readGraph($out);
    }

    /** Call `rm_graphinv_chromatic_index`. */
    public static function chromaticIndex(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_chromatic_index(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_chromatic_index_f32`. */
    public static function chromaticIndexF32(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_chromatic_index_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_acyclic_orientation_count`. */
    public static function acyclicOrientationCount(Graph $g): UInt128
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_acyclic_orientation_count(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_acyclic_orientation_count_f32`. */
    public static function acyclicOrientationCountF32(Graph $g): UInt128
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_acyclic_orientation_count_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_labeled_rooted_tree_count`. */
    public static function labeledRootedTreeCount(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_labeled_rooted_tree_count(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_labeled_rooted_tree_count_f32`. */
    public static function labeledRootedTreeCountF32(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_labeled_rooted_tree_count_f32(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_labeled_forest_count`. */
    public static function labeledForestCount(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_labeled_forest_count(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_labeled_forest_count_f32`. */
    public static function labeledForestCountF32(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_labeled_forest_count_f32(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_unlabeled_rooted_tree_count`. */
    public static function unlabeledRootedTreeCount(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_unlabeled_rooted_tree_count(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_unlabeled_rooted_tree_count_f32`. */
    public static function unlabeledRootedTreeCountF32(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_unlabeled_rooted_tree_count_f32(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_unlabeled_connected_graph_count`. */
    public static function unlabeledConnectedGraphCount(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_unlabeled_connected_graph_count(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_unlabeled_connected_graph_count_f32`. */
    public static function unlabeledConnectedGraphCountF32(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_unlabeled_connected_graph_count_f32(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_unlabeled_forest_count`. */
    public static function unlabeledForestCount(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_unlabeled_forest_count(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_unlabeled_forest_count_f32`. */
    public static function unlabeledForestCountF32(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_unlabeled_forest_count_f32(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_labeled_even_graph_count`. */
    public static function labeledEvenGraphCount(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_labeled_even_graph_count(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_labeled_even_graph_count_f32`. */
    public static function labeledEvenGraphCountF32(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_labeled_even_graph_count_f32(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_labeled_bicoloured_graph_count`. */
    public static function labeledBicolouredGraphCount(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_labeled_bicoloured_graph_count(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_labeled_bicoloured_graph_count_f32`. */
    public static function labeledBicolouredGraphCountF32(int $n): UInt128
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_labeled_bicoloured_graph_count_f32(
            Native::size($n, 'n'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_domination_polynomial`. */
    public static function dominationPolynomial(Graph $g): Polynomial
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_poly');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_domination_polynomial(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readPoly($out);
    }

    /** Call `rm_graphinv_domination_polynomial_f32`. */
    public static function dominationPolynomialF32(Graph $g): Polynomial
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_poly');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_domination_polynomial_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readPoly($out);
    }

    /** Call `rm_graphinv_domination_number`. */
    public static function dominationNumber(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_domination_number(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_domination_number_f32`. */
    public static function dominationNumberF32(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_domination_number_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_independent_domination_number`. */
    public static function independentDominationNumber(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_independent_domination_number(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_independent_domination_number_f32`. */
    public static function independentDominationNumberF32(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_independent_domination_number_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_vertex_cover_number`. */
    public static function vertexCoverNumber(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_vertex_cover_number(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_vertex_cover_number_f32`. */
    public static function vertexCoverNumberF32(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_vertex_cover_number_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_matching_number`. */
    public static function matchingNumber(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_matching_number(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_matching_number_f32`. */
    public static function matchingNumberF32(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_matching_number_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_hosoya_index`. */
    public static function hosoyaIndex(Graph $g): UInt128
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_hosoya_index(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_hosoya_index_f32`. */
    public static function hosoyaIndexF32(Graph $g): UInt128
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_hosoya_index_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_edge_cover_number`. */
    public static function edgeCoverNumber(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_edge_cover_number(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_edge_cover_number_f32`. */
    public static function edgeCoverNumberF32(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_edge_cover_number_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_center`. */
    public static function center(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('uint32_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_center(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_center_f32`. */
    public static function centerF32(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('uint32_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_center_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_periphery`. */
    public static function periphery(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('uint32_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_periphery(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_periphery_f32`. */
    public static function peripheryF32(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('uint32_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_periphery_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_is_bipartite`. */
    public static function isBipartite(Graph $g): bool
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('int32_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_is_bipartite(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return $out->cdata !== 0;
    }

    /** Call `rm_graphinv_is_bipartite_f32`. */
    public static function isBipartiteF32(Graph $g): bool
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('int32_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_is_bipartite_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return $out->cdata !== 0;
    }

    /** Call `rm_graphinv_odd_girth`. */
    public static function oddGirth(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_odd_girth(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_odd_girth_f32`. */
    public static function oddGirthF32(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_odd_girth_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_hyper_wiener_index`. */
    public static function hyperWienerIndex(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('uint64_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_hyper_wiener_index(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_hyper_wiener_index_f32`. */
    public static function hyperWienerIndexF32(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('uint64_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_hyper_wiener_index_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_degree_distance`. */
    public static function degreeDistance(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('uint64_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_degree_distance(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_degree_distance_f32`. */
    public static function degreeDistanceF32(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('uint64_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_degree_distance_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_gutman_index`. */
    public static function gutmanIndex(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('uint64_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_gutman_index(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_gutman_index_f32`. */
    public static function gutmanIndexF32(Graph $g): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('uint64_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_gutman_index_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_flow_polynomial`. */
    public static function flowPolynomial(Graph $g): Polynomial
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_poly');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_flow_polynomial(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readPoly($out);
    }

    /** Call `rm_graphinv_flow_polynomial_f32`. */
    public static function flowPolynomialF32(Graph $g): Polynomial
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_poly');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_flow_polynomial_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readPoly($out);
    }

    /** Call `rm_graphinv_reliability_polynomial`. */
    public static function reliabilityPolynomial(Graph $g): Polynomial
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_poly');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_reliability_polynomial(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readPoly($out);
    }

    /** Call `rm_graphinv_reliability_polynomial_f32`. */
    public static function reliabilityPolynomialF32(Graph $g): Polynomial
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_poly');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_reliability_polynomial_f32(
            \FFI::addr($graph),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readPoly($out);
    }

    /** Call `rm_graphinv_eccentricity`. */
    public static function eccentricity(Graph $g, int $v): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_eccentricity(
            \FFI::addr($graph),
            Native::size($v, 'v'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_maximum_matching`. */
    public static function maximumMatching(Graph $g, ?int $capacity = null): array
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $capacity ??= $g->n;
        $out = Native::buffer('size_t', $capacity * 2);
        $count = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_maximum_matching(
            \FFI::addr($graph),
            $out,
            $capacity,
            \FFI::addr($count),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::list($out, (int) $count->cdata * 2);
    }

    /** Call `rm_graphinv_eccentricity_f32`. */
    public static function eccentricityF32(Graph $g, int $v): int
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_eccentricity_f32(
            \FFI::addr($graph),
            Native::size($v, 'v'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return (int) $out->cdata;
    }

    /** Call `rm_graphinv_maximum_matching_f32`. */
    public static function maximumMatchingF32(Graph $g, ?int $capacity = null): array
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $capacity ??= $g->n;
        $out = Native::buffer('size_t', $capacity * 2);
        $count = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_maximum_matching_f32(
            \FFI::addr($graph),
            $out,
            $capacity,
            \FFI::addr($count),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::list($out, (int) $count->cdata * 2);
    }

    /** Call `rm_graphinv_proper_colouring_count`. */
    public static function properColouringCount(Graph $g, int $k): UInt128
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_proper_colouring_count(
            \FFI::addr($graph),
            Native::u32($k, 'k'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_proper_colouring_count_f32`. */
    public static function properColouringCountF32(Graph $g, int $k): UInt128
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_proper_colouring_count_f32(
            \FFI::addr($graph),
            Native::u32($k, 'k'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_walk_count`. */
    public static function walkCount(Graph $g, int $k): UInt128
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_walk_count(
            \FFI::addr($graph),
            Native::u32($k, 'k'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }

    /** Call `rm_graphinv_closed_walk_count`. */
    public static function closedWalkCount(Graph $g, int $k): UInt128
    {
        $ffi = Native::ffi();
        $graph = Native::graph($g);
        $out = $ffi->new('rm_graphinv_u128');
        $detail = Native::detail();
        $status = $ffi->rm_graphinv_closed_walk_count(
            \FFI::addr($graph),
            Native::u32($k, 'k'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);
        return Native::readU128($out);
    }
}
