package Math::RiceMath::GraphInvariants::Charpoly;
use strict;
use warnings;
use Math::RiceMath::GraphInvariants::Poly ();
use Exporter                              qw(import);
our @EXPORT_OK = qw(characteristic_polynomial laplacian_characteristic_polynomial
    signless_laplacian_characteristic_polynomial distance_characteristic_polynomial
    seidel_characteristic_polynomial walk_count closed_walk_count);

sub matrix {
    my ( $g, $kind ) = @_;
    my $n = $g->order;
    my @m;
    for my $i ( 0 .. $n - 1 ) {
        my @row;
        for my $j ( 0 .. $n - 1 ) {
            my $edge = $g->has_edge( $i, $j ) ? 1 : 0;
            my $v    = $edge;
            $v = $i == $j ? $g->degree($i) : -$edge        if $kind eq 'laplacian';
            $v = $i == $j ? $g->degree($i) : $edge         if $kind eq 'signless';
            $v = $i == $j ? 0              : 1 - 2 * $edge if $kind eq 'seidel';
            push @row, $v;
        }
        if ( $kind eq 'distance' ) {
            @row = (undef) x $n;
            $row[$i] = 0;
            my @queue = ($i);
            for ( my $pos = 0; $pos < @queue; $pos++ ) {
                my $v = $queue[$pos];
                for my $w ( 0 .. $n - 1 ) {
                    next if defined $row[$w] || !$g->has_edge( $v, $w );
                    $row[$w] = $row[$v] + 1;
                    push @queue, $w;
                }
            }
            Math::RiceMath::GraphInvariants::Error::NoValue->throw(
                reason => 'the graph is not connected' )
                if @queue != $n;
        }
        push @m, \@row;
    }
    return \@m;
}

sub dot {
    my ( $a, $prev, $i, $j, $n ) = @_;
    my $sum = 0;
    for my $t ( 0 .. $n - 1 ) {
        next if !$a->[$i][$t] || !$prev->[$t][$j];
        $sum = Math::RiceMath::GraphInvariants::Poly::add( $sum,
            Math::RiceMath::GraphInvariants::Poly::mul( $a->[$i][$t], $prev->[$t][$j] ), 0 );
    }
    return $sum;
}

sub characteristic {
    my ( $g, $kind ) = @_;
    my $n = $g->order;
    my $m = matrix( $g, $kind );
    my @c = ( (0) x $n, 1 );
    my $prev = [ map { [ (0) x $n ] } 0 .. $n - 1 ];
    for my $k ( 1 .. $n ) {
        my @prod;
        for my $i ( 0 .. $n - 1 ) {
            my @row = map { dot( $m, $prev, $i, $_, $n ) } 0 .. $n - 1;
            $row[$i] = Math::RiceMath::GraphInvariants::Poly::add( $row[$i], $c[ $n + 1 - $k ], 0 );
            push @prod, \@row;
        }
        $prev = \@prod;
        my $trace = 0;
        for my $i ( 0 .. $n - 1 ) {
            $trace = Math::RiceMath::GraphInvariants::Poly::add( $trace, dot( $m, $prev, $i, $i, $n ),
                0 );
        }
        my ( $q, $r ) = Math::BigInt->new("$trace")->bdiv($k);
        Math::RiceMath::GraphInvariants::Error::NoValue->overflow if !$r->is_zero;
        $c[ $n - $k ] = Math::RiceMath::GraphInvariants::Poly::checked( $q->bneg, 0 );
    }
    return Math::RiceMath::GraphInvariants::IntPoly->from_coefficients( \@c );
}
sub characteristic_polynomial           { my ($g) = @_; return characteristic( $g, 'adjacency' ); }
sub laplacian_characteristic_polynomial { my ($g) = @_; return characteristic( $g, 'laplacian' ); }

sub signless_laplacian_characteristic_polynomial {
    my ($g) = @_;
    return characteristic( $g, 'signless' );
}
sub distance_characteristic_polynomial { my ($g) = @_; return characteristic( $g, 'distance' ); }
sub seidel_characteristic_polynomial   { my ($g) = @_; return characteristic( $g, 'seidel' ); }

sub walks {
    my ( $g, $k, $closed ) = @_;
    Math::RiceMath::GraphInvariants::Error::InvalidInput->throw(
        name   => 'k',
        reason => 'walk length must be at most 128'
    ) if $k < 0 || $k > 128 || $k != int $k;
    my $n         = $g->order;
    my @neighbors;
    for my $v (0..$n-1) { push @neighbors, [grep { $g->has_edge($v,$_) } 0..$n-1]; }
    my $total = 0;
    for my $source ( 0 .. ( $closed ? $n - 1 : 0 ) ) {
        my @v = map { $closed ? ( $_ == $source ? 1 : 0 ) : 1 } 0 .. $n - 1;
        for ( 1 .. $k ) {
            my @next;
            for my $i ( 0 .. $n - 1 ) {
                my $sum = 0;
                $sum = Math::RiceMath::GraphInvariants::Poly::add( $sum, $v[$_], 128 )
                    for @{ $neighbors[$i] };
                push @next, $sum;
            }
            @v = @next;
        }
        for my $i ( $closed ? ($source) : ( 0 .. $n - 1 ) ) {
            $total = Math::RiceMath::GraphInvariants::Poly::add( $total, $v[$i], 128 );
        }
    }
    return $total;
}
sub walk_count        { my ( $g, $k ) = @_; return walks( $g, $k, 0 ); }
sub closed_walk_count { my ( $g, $k ) = @_; return walks( $g, $k, 1 ); }
1;
__END__
=head1 NAME

Math::RiceMath::GraphInvariants::Charpoly - Exact characteristic polynomials and walks

=head1 DESCRIPTION

C<characteristic_polynomial(g)> computes det(xI-A).
C<laplacian_characteristic_polynomial(g)> computes det(xI-(D-A)).
C<signless_laplacian_characteristic_polynomial(g)> computes det(xI-(D+A)).
C<distance_characteristic_polynomial(g)> uses shortest-path edge distances;
it throws NoValue for a disconnected graph.
C<seidel_characteristic_polynomial(g)> uses J-I-2A.
All five return IntPoly with ascending coefficients and use the Rust
Faddeev-LeVerrier operation order with checked i128 intermediates.
The empty graph gives the constant one. Cost is O(n^4).

C<walk_count(g,k)> sums A^k; C<closed_walk_count(g,k)> takes its trace.
They use checked u128 vector sums, cost O(k(n+m)) and O(nk(n+m)) respectively.
Length zero gives the vertex count; k above 128 throws InvalidInput named C<k>.
Every intermediate overflow throws NoValue.

=cut
