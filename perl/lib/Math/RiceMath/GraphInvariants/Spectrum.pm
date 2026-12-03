package Math::RiceMath::GraphInvariants::Spectrum;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::GraphInvariants::Error ();
our $VERSION = '0.1.0';
our @EXPORT_OK = qw(adjacency_spectrum laplacian_spectrum signless_laplacian_spectrum
    normalized_laplacian_spectrum);
sub _matrix {
    my ($g, $kind) = @_;
    my @a;
    for my $i (0 .. $g->order - 1) {
        my $di = $g->degree($i);
        for my $j (0 .. $g->order - 1) {
            my $edge = $g->has_edge($i, $j);
            my $v = 0;
            if (($kind == 1 || $kind == 2) && $i == $j) { $v = $di; }
            elsif (($kind == 0 || $kind == 2) && $edge) { $v = 1; }
            elsif ($kind == 1 && $edge) { $v = -1; }
            elsif ($kind == 3 && $i == $j && $di > 0) { $v = 1; }
            elsif ($kind == 3 && $edge) { $v = -(1 / sqrt($di * $g->degree($j))); }
            $a[$i][$j] = $v;
        }
    }
    return \@a;
}
sub _rotate {
    my ($a, $n, $p, $q) = @_;
    my $apq = $a->[$p][$q];
    return if abs($apq) <= 0;
    my ($app, $aqq) = ($a->[$p][$p], $a->[$q][$q]);
    my $theta = ($aqq - $app) / ($apq + $apq);
    my $t = abs($theta) > 2**52 ? 0.5 / $theta
        : ($theta >= 0 ? 1 : -1) / (abs($theta) + sqrt($theta * $theta + 1));
    my $c = 1 / sqrt($t * $t + 1);
    my ($s, $tap) = ($t * $c, $t * $apq);
    $a->[$p][$p] = $app - $tap;
    $a->[$q][$q] = $aqq + $tap;
    $a->[$p][$q] = $a->[$q][$p] = 0;
    for my $r (0 .. $n - 1) {
        next if $r == $p || $r == $q;
        my ($arp, $arq) = ($a->[$r][$p], $a->[$r][$q]);
        my ($x, $y) = ($c * $arp - $s * $arq, $s * $arp + $c * $arq);
        $a->[$r][$p] = $a->[$p][$r] = $x;
        $a->[$r][$q] = $a->[$q][$r] = $y;
    }
    return;
}
sub _spectrum {
    my ($g, $out, $kind) = @_;
    my $n = $g->order;
    Math::RiceMath::GraphInvariants::Error::InvalidInput->throw(
        name => 'out', reason => 'must hold at least order values') if @{$out} < $n;
    my $matrix = _matrix($g, $kind);
    my $norm2 = 0;
    for my $i (0 .. $n - 1) {
        for my $j (0 .. $n - 1) { $norm2 = $norm2 + $matrix->[$i][$j] * $matrix->[$i][$j]; }
    }
    my $tol = 2**-52 * 2**-52 * $norm2;
    for (1 .. 64) {
        my $off = 0;
        for my $p (0 .. $n - 1) {
            for my $q ($p + 1 .. $n - 1) { $off = $off + $matrix->[$p][$q] * $matrix->[$p][$q]; }
        }
        if ($off <= $tol) {
            @{$out}[0 .. $n - 1] = sort { $a <=> $b } map { $matrix->[$_][$_] } 0 .. $n - 1;
            return $n;
        }
        for my $p (0 .. $n - 1) {
            for my $q ($p + 1 .. $n - 1) { _rotate($matrix, $n, $p, $q); }
        }
    }
    return Math::RiceMath::GraphInvariants::Error::NoValue->throw(
        reason => 'the Jacobi method did not converge');
}
sub adjacency_spectrum { my ($g, $out) = @_; return _spectrum($g, $out, 0); }
sub laplacian_spectrum { my ($g, $out) = @_; return _spectrum($g, $out, 1); }
sub signless_laplacian_spectrum { my ($g, $out) = @_; return _spectrum($g, $out, 2); }
sub normalized_laplacian_spectrum { my ($g, $out) = @_; return _spectrum($g, $out, 3); }
1;
__END__
=head1 NAME

Math::RiceMath::GraphInvariants::Spectrum - Graph spectra by cyclic Jacobi rotations

=head1 DESCRIPTION

C<adjacency_spectrum(g, out)> computes the eigenvalues of C<A>.
C<laplacian_spectrum(g, out)> computes those of C<D-A>.
C<signless_laplacian_spectrum(g, out)> computes those of C<D+A>.
C<normalized_laplacian_spectrum(g, out)> uses C<I-D^(-1/2) A D^(-1/2)> with zero isolated diagonals.
Each takes a Graph and an array reference with at least C<g-E<gt>order> slots, writes that many
ascending eigenvalues and returns the count. Later slots remain unchanged. Short arrays throw
InvalidInput named C<out> before any write. Failure to converge in 64 sweeps throws NoValue.
Calculations use Perl double precision, Rust operation order and a squared off-diagonal norm
threshold of C<epsilon**2 * norm**2>. Compare results with a tolerance scaled by double epsilon.

Copyright Kevin J. Rice. Available under MIT OR Apache-2.0.

=cut
