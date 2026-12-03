package main;
use strict;
use warnings;

BEGIN {
    if ( eval { require Test2::V0; 1; } ) {
        Test2::V0->import;
    }
    else { require Test::More; Test::More::plan( skip_all => 'Test2::V0 is not installed' ); }
}
use Carp    qw(croak);
use FindBin qw($RealBin);
use lib "$RealBin/lib";
use Fixture;
use Math::RiceMath::GraphInvariants;
use Math::RiceMath::GraphInvariants::Independence ();
use Math::RiceMath::GraphInvariants::Matching     ();
my $G     = 'Math::RiceMath::GraphInvariants::Graph';
my @names = (
    @Math::RiceMath::GraphInvariants::Independence::EXPORT_OK,
    @Math::RiceMath::GraphInvariants::Matching::EXPORT_OK
);
my %wanted = map  { $_ => 1 } @names;
my @rows   = grep { $wanted{ $_->{function} } } @{ Fixture::read_table('exact.tsv') };

sub additional_rows {
    my ($file) = @_;
    open my $fh, '<', "$RealBin/../../tests/data/$file" or croak "open: $!";
    my @lines = grep { !/\A\#/xms } <$fh>;
    close $fh or croak "close: $!";
    chomp @lines;
    my @extra;
    for my $line (@lines) {
        my %row;
        @row{qw(function case graph ints error o x)} = split /\t/xms, $line;
        $row{$_} = undef for grep { $row{$_} eq q{-} } keys %row;
        push @extra, \%row;
    }
    return @extra;
}

push @rows, additional_rows($_) for qw(domination.tsv matching_more.tsv);

sub run_row {
    my ($row) = @_;
    my $fn = Math::RiceMath::GraphInvariants->can( $row->{function} );
    my $g  = Fixture::graph( $row->{graph} =~ s/:-\z/:/rxms );
    return $fn->( $g, [ (undef) x int( $g->order / 2 ) ] ) if $row->{function} eq 'maximum_matching';
    return $fn->($g);
}

sub texts {
    my ($got) = @_;
    return [ map {"$_"} @{ $got->coefficients } ] if ref $got && $got->can('coefficients');
    return ["$got"];
}

# Given each fixture row, when its function runs, then the exact value or the error class agrees.
for my $row (@rows) {
    my ( $got, $err );
    eval { $got = run_row($row); 1; } or $err = $@;
    my $label = "$row->{function} $row->{case}";
    if ( defined $row->{error} ) {
        ok( Fixture::error_ok( $row->{error}, $err ), "$label error" );
        next;
    }
    ok( !$err, "$label succeeds" ) or next;
    for my $col (qw(o x)) {
        next if !defined $row->{$col};
        ( my $want = $row->{$col} ) =~ tr/,/;/;
        is( texts($got), Fixture::exact($want), "$label $col" );
    }
}
is( scalar @rows, 325, 'fixture rows replayed' );

# Given an edge input of the Rust unit tests, when each function runs, then the Rust value results.
my %edge = (
    independence_polynomial       => [ [ $G->empty(0) ],           [1] ],
    clique_polynomial             => [ [ $G->complete(3) ],        [ 1, 3, 3, 1 ] ],
    independence_number           => [ [ $G->empty(0) ],           [0] ],
    clique_number                 => [ [ $G->empty(0) ],           [0] ],
    domination_polynomial         => [ [ $G->complete(2) ],        [ 0, 2, 1 ] ],
    domination_number             => [ [ $G->petersen ],           [3] ],
    independent_domination_number => [ [ $G->petersen ],           [3] ],
    vertex_cover_number           => [ [ $G->petersen ],           [6] ],
    matching_polynomial           => [ [ $G->empty(0) ],           [1] ],
    perfect_matching_count        => [ [ $G->petersen ],           [6] ],
    matching_number               => [ [ $G->path(5) ],            [2] ],
    hosoya_index                  => [ [ $G->empty(0) ],           [1] ],
    edge_cover_number             => [ [ $G->path(5) ],            [3] ],
);
for my $name ( sort keys %edge ) {
    my ( $arg, $want ) = @{ $edge{$name} };
    my $fn = Math::RiceMath::GraphInvariants->can($name);
    is( texts( $fn->( @{$arg} ) ), [ map {"$_"} @{$want} ], "$name edge" );
}
my @out = ( undef, undef );
is( Math::RiceMath::GraphInvariants::maximum_matching( $G->path(4), \@out ), 2, 'maximum_matching P4' );
is( \@out, [ [ 0, 1 ], [ 2, 3 ] ], 'maximum_matching pairs' );
ok( dies { Math::RiceMath::GraphInvariants::maximum_matching( $G->path(4), [] ) },
    'maximum_matching short out' );
done_testing();
1;
