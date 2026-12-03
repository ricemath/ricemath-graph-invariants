package Math::RiceMath::GraphInvariants::Matching;
use strict;
use warnings;
use Exporter                               qw(import);
use Math::RiceMath::GraphInvariants::Error ();
use Math::RiceMath::GraphInvariants::Graph ();
use Math::RiceMath::GraphInvariants::Poly  qw(sum);
our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(
    matching_polynomial perfect_matching_count matching_number
    maximum_matching hosoya_index edge_cover_number
);
my $bit    = \&Math::RiceMath::GraphInvariants::Graph::bit;
my $lowest = \&Math::RiceMath::GraphInvariants::Graph::lowest;

# Coefficient lists hold plain integers or Math::BigInt (sum checks the i128 range).
sub _polynomial_on {
    my ( $g, $vertices ) = @_;
    return [1] if !$vertices;
    my $v      = $lowest->($vertices);
    my $rest   = $vertices & ~$bit->($v);
    my @result = ( 0, @{ _polynomial_on( $g, $rest ) } );
    my $nb     = $g->neighbors($v) & $rest;
    while ($nb) {
        my $u = $lowest->($nb);
        $nb &= ~$bit->($u);
        my $paired = _polynomial_on( $g, $rest & ~$bit->($u) );
        for my $d ( 0 .. $#{$paired} ) {
            $result[$d] = sum( $result[$d] // 0, -$paired->[$d], 0 );
        }
    }
    return \@result;
}

sub matching_polynomial {
    my ($g) = @_;
    return Math::RiceMath::GraphInvariants::IntPoly->from_coefficients(
        _polynomial_on( $g, $g->vertex_set ) );
}

sub _perfect_on {
    my ( $g, $vertices ) = @_;
    return 1 if !$vertices;
    my $v     = $lowest->($vertices);
    my $rest  = $vertices & ~$bit->($v);
    my $nb    = $g->neighbors($v) & $rest;
    my $count = 0;
    while ($nb) {
        my $u = $lowest->($nb);
        $nb &= ~$bit->($u);
        $count = sum( $count, _perfect_on( $g, $rest & ~$bit->($u) ), 128 );
    }
    return $count;
}

sub perfect_matching_count {
    my ($g) = @_;
    return 0 if $g->order % 2;
    return _perfect_on( $g, $g->vertex_set );
}

sub _popcount {
    my ($vertices) = @_;
    my $n = 0;
    while ($vertices) { $n += $vertices & 1; $vertices >>= 1; }
    return $n;
}

sub _nu_on {
    my ( $g, $vertices ) = @_;
    return 0 if !$vertices;
    my $v     = $lowest->($vertices);
    my $rest  = $vertices & ~$bit->($v);
    my $bound = int( _popcount($vertices) / 2 );
    my $best  = 0;
    my $nb    = $g->neighbors($v) & $rest;
    while ( $nb && $best < $bound ) {
        my $u = $lowest->($nb);
        $nb &= ~$bit->($u);
        my $try = 1 + _nu_on( $g, $rest & ~$bit->($u) );
        $best = $try if $try > $best;
    }
    if ( $best < $bound ) {
        my $skip = _nu_on( $g, $rest );
        $best = $skip if $skip > $best;
    }
    return $best;
}

sub matching_number {
    my ($g) = @_;
    return _nu_on( $g, $g->vertex_set );
}

# The first neighbour u of v with a matching of size target through the edge v-u.
sub _partner {
    my ( $g, $v, $rest, $target ) = @_;
    my $nb = $g->neighbors($v) & $rest;
    while ($nb) {
        my $u = $lowest->($nb);
        $nb &= ~$bit->($u);
        return $u if 1 + _nu_on( $g, $rest & ~$bit->($u) ) == $target;
    }
    return;
}

sub maximum_matching {
    my ( $g, $out ) = @_;
    if ( @{$out} < int( $g->order / 2 ) ) {
        Math::RiceMath::GraphInvariants::Error::InvalidInput->throw(
            name   => 'out',
            reason => 'must hold at least order / 2 pairs'
        );
    }
    my $vertices = $g->vertex_set;
    my $target   = _nu_on( $g, $vertices );
    my $count    = 0;
    while ( $target > 0 ) {
        my $v    = $lowest->($vertices);
        my $rest = $vertices & ~$bit->($v);
        if ( _nu_on( $g, $rest ) == $target ) { $vertices = $rest; next; }
        my $u = _partner( $g, $v, $rest, $target );
        next if !defined $u;
        $out->[ $count++ ] = [ $v, $u ];
        $target--;
        $vertices = $rest & ~$bit->($u);
    }
    return $count;
}

sub hosoya_index {
    my ($g) = @_;
    my $total = 0;
    for my $c ( @{ matching_polynomial($g)->coefficients } ) {
        ( my $magnitude = $c ) =~ s/\A-//xms;
        $total = sum( $total, $magnitude, 128 );
    }
    return $total;
}

sub edge_cover_number {
    my ($g) = @_;
    if ( grep { $g->degree($_) == 0 } 0 .. $g->order - 1 ) {
        Math::RiceMath::GraphInvariants::Error::NoValue->throw(
            reason => 'a graph with an isolated vertex has no edge cover' );
    }
    return $g->order - matching_number($g);
}
1;

__END__

=head1 NAME

Math::RiceMath::GraphInvariants::Matching - Matching polynomial and matching numbers

=head1 DESCRIPTION

All functions take a Graph. Vertex recursions have exponential cost and depth at most 32.
C<matching_polynomial(g)> returns a monic IntPoly of degree C<n>, with coefficient
C<(-1)^k m_k> at degree C<n-2k>. C<perfect_matching_count(g)> counts perfect matchings:
zero for odd order, one for no vertices. C<matching_number(g)> gives the maximum size.
C<hosoya_index(g)> counts all matchings, including the empty matching.
Counts use checked exact arithmetic (Math::BigInt when needed); overflow throws NoValue.

C<maximum_matching(g, out)> writes ordered vertex pairs to an array reference and returns
its size. Entries beyond that size remain unchanged. InvalidInput named C<out> is thrown
before writing if the array holds fewer than C<int(n/2)> slots.
C<edge_cover_number(g)> gives C<n - matching_number(g)>; an isolated vertex throws NoValue.
For no vertices the polynomial is C<1>, both counts are one and both sizes are zero.

=head1 LICENSE

Copyright Kevin J. Rice. Available under MIT OR Apache-2.0.

=cut
