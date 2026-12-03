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
    my ( $g, $set ) = @_;
    return [1] if !$set;
    my $v      = $lowest->($set);
    my $rest   = $set & ~$bit->($v);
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
    no warnings 'recursion';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- depth is at most 32
    return Math::RiceMath::GraphInvariants::IntPoly->from_coefficients(
        _polynomial_on( $g, $g->vertex_set ) );
}

sub _perfect_on {
    my ( $g, $set ) = @_;
    return 1 if !$set;
    my $v     = $lowest->($set);
    my $rest  = $set & ~$bit->($v);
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
    no warnings 'recursion';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- depth is at most 16
    return _perfect_on( $g, $g->vertex_set );
}

sub _popcount {
    my ($set) = @_;
    my $n = 0;
    while ($set) { $n += $set & 1; $set >>= 1; }
    return $n;
}

sub _nu_on {
    my ( $g, $set ) = @_;
    return 0 if !$set;
    my $v     = $lowest->($set);
    my $rest  = $set & ~$bit->($v);
    my $bound = int( _popcount($set) / 2 );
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
    no warnings 'recursion';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- depth is at most 32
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
    no warnings 'recursion';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- depth is at most 32
    my $set    = $g->vertex_set;
    my $target = _nu_on( $g, $set );
    my $count  = 0;
    while ( $target > 0 ) {
        my $v    = $lowest->($set);
        my $rest = $set & ~$bit->($v);
        if ( _nu_on( $g, $rest ) == $target ) { $set = $rest; next; }
        my $u = _partner( $g, $v, $rest, $target );
        next if !defined $u;
        $out->[ $count++ ] = [ $v, $u ];
        $target--;
        $set = $rest & ~$bit->($u);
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

=head1 SYNOPSIS

    use Math::RiceMath::GraphInvariants::Matching qw(matching_number);
    my $nu = matching_number($graph);

=head1 DESCRIPTION

Port of F<src/matching.rs>. Each function takes a graph.

=over 4

=item matching_polynomial

An IntPoly, monic of degree n, with coefficient C<(-1)^k m_k> at C<x^(n-2k)>.

=item perfect_matching_count

The number of perfect matchings (0 for odd order, 1 for no vertex). It throws NoValue on overflow of 128 bits.

=item matching_number

The size of a maximum matching.

=item maximum_matching

C<maximum_matching($g, $out)> fills the array ref C<$out> with pairs C<[v, u]> and gives their count.
It throws InvalidInput C<out> if C<$out> holds fewer than order / 2 slots.

=item hosoya_index

The number of matchings, the sum of the absolute coefficients.

=item edge_cover_number

Order minus matching number. It throws NoValue for a graph with an isolated vertex.

=back

=head1 LICENSE

Copyright Kevin J. Rice.

This software is available under MIT OR Apache-2.0.

=cut
