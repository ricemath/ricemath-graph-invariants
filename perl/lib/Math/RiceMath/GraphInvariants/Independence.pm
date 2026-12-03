package Math::RiceMath::GraphInvariants::Independence;

use strict;
use warnings;

use Exporter                               qw(import);
use Math::RiceMath::GraphInvariants::Error ();
use Math::RiceMath::GraphInvariants::Graph ();
use Math::RiceMath::GraphInvariants::Poly  ();

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(
    independence_polynomial clique_polynomial independence_number clique_number
    domination_polynomial domination_number independent_domination_number
    vertex_cover_number
);

use constant MAX_DOMINATION_VERTICES => 24;

my $bit    = \&Math::RiceMath::GraphInvariants::Graph::bit;
my $lowest = \&Math::RiceMath::GraphInvariants::Graph::lowest;

# a + x b on coefficient lists (counts stay below 2**32, so plain integers).
sub _add_times_x {
    my ( $a, $b ) = @_;
    my $last = @{$a} > @{$b} + 1 ? $#{$a} : scalar @{$b};
    return [ map { ( $a->[$_] // 0 ) + ( $_ ? $b->[ $_ - 1 ] // 0 : 0 ) } 0 .. $last ];
}

sub _independence_of {
    my ( $g, $set ) = @_;
    return [1] if !$set;
    my $v    = $lowest->($set);
    my $rest = $set & ~$bit->($v);
    my $far  = $set & ~( $bit->($v) | $g->neighbors($v) );
    my $skip = _independence_of( $g, $rest );
    return _add_times_x( $skip, $skip ) if $far == $rest;
    return _add_times_x( $skip, _independence_of( $g, $far ) );
}

sub _poly {
    my ($list) = @_;
    return Math::RiceMath::GraphInvariants::IntPoly->from_coefficients($list);
}

sub independence_polynomial {
    my ($g) = @_;
    no warnings 'recursion';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- depth is at most 32
    return _poly( _independence_of( $g, $g->vertex_set ) );
}

sub clique_polynomial {
    my ($g) = @_;
    return independence_polynomial( $g->complement );
}

sub independence_number {
    my ($g) = @_;
    return independence_polynomial($g)->degree;
}

sub clique_number {
    my ($g) = @_;
    return clique_polynomial($g)->degree;
}

sub _popcount {
    my ($set) = @_;
    my $n = 0;
    while ($set) { $n += $set & 1; $set >>= 1; }
    return $n;
}

sub _domination_terms {
    my ( $g, $remaining, $covered, $sign, $terms ) = @_;
    if ( !$remaining ) {
        $terms->[ $g->order - _popcount($covered) ] += $sign;
    }
    elsif ( $covered != $g->vertex_set ) {
        my $v    = $lowest->($remaining);
        my $rest = $remaining & ~$bit->($v);
        _domination_terms( $g, $rest, $covered, $sign, $terms );
        _domination_terms( $g, $rest, $covered | $bit->($v) | $g->neighbors($v), -$sign, $terms );
    }
    return;
}

sub domination_polynomial {
    my ($g) = @_;
    if ( $g->order > MAX_DOMINATION_VERTICES ) {
        Math::RiceMath::GraphInvariants::Error::InvalidInput->throw(
            name   => 'g',
            reason => 'order exceeds MAX_DOMINATION_VERTICES'
        );
    }
    my @terms = (0) x ( MAX_DOMINATION_VERTICES + 1 );
    no warnings 'recursion';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- depth is at most 24
    _domination_terms( $g, $g->vertex_set, 0, 1, \@terms );
    my @out = (0) x ( $g->order + 1 );
    for my $m ( 0 .. $g->order ) {
        my $choose = 1;
        for my $k ( 0 .. $m ) {
            $out[$k] += $terms[$m] * $choose;
            $choose = $choose * ( $m - $k ) / ( $k + 1 );
        }
    }
    return _poly( \@out );
}

sub domination_number {
    my ($g) = @_;
    my @c = @{ domination_polynomial($g)->coefficients };
    for my $k ( 0 .. $#c ) {
        return $k if $c[$k] =~ /\A[1-9]/xms;
    }
    return 0;
}

sub _independent_dominating {
    my ( $g, $available, $undominated ) = @_;
    return 0              if !$undominated;
    return $g->order + 1 if !$available;
    my $v      = $lowest->($available);
    my $rest   = $available & ~$bit->($v);
    my $closed = $bit->($v) | $g->neighbors($v);
    my $take   = 1 + _independent_dominating( $g, $available & ~$closed, $undominated & ~$closed );
    return $take if ( $undominated & $bit->($v) ) && !( $g->neighbors($v) & $rest );
    my $skip = _independent_dominating( $g, $rest, $undominated );
    return $take < $skip ? $take : $skip;
}

sub independent_domination_number {
    my ($g) = @_;
    no warnings 'recursion';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- depth is at most 32
    return _independent_dominating( $g, $g->vertex_set, $g->vertex_set );
}

sub vertex_cover_number {
    my ($g) = @_;
    return $g->order - independence_number($g);
}

1;

__END__

=head1 NAME

Math::RiceMath::GraphInvariants::Independence - Independence, clique and domination invariants

=head1 SYNOPSIS

    use Math::RiceMath::GraphInvariants::Independence qw(independence_number);
    my $n = independence_number($graph);

=head1 DESCRIPTION

Port of F<src/independence.rs>. Each function takes a graph.

=over 4

=item independence_polynomial, clique_polynomial

An IntPoly whose coefficient C<k> counts the independent sets (cliques) of C<k> vertices.

=item independence_number, clique_number

The degrees of these polynomials.

=item domination_polynomial

An IntPoly counting dominating sets by size. It throws InvalidInput C<g> above 24 vertices.

=item domination_number

The least size of a dominating set. It throws InvalidInput C<g> above 24 vertices.

=item independent_domination_number

The least size of an independent dominating set.

=item vertex_cover_number

The order minus the independence number.

=back

=head1 LICENSE

Copyright Kevin J. Rice.

This software is available under MIT OR Apache-2.0.

=cut
