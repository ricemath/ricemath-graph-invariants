package main;
use strict;
use warnings;
local $| = 1;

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
my $G     = 'Math::RiceMath::GraphInvariants::Graph';
my $P     = 'Math::RiceMath::GraphInvariants::IntPoly';
my $T     = 'Math::RiceMath::GraphInvariants::TuttePoly';
my @names = qw(characteristic_polynomial laplacian_characteristic_polynomial
    signless_laplacian_characteristic_polynomial distance_characteristic_polynomial
    seidel_characteristic_polynomial walk_count closed_walk_count);
my %wanted = map  { $_ => 1 } @names;
my @rows   = grep { $wanted{ $_->{function} } } @{ Fixture::read_table('exact.tsv') };

sub additional_rows {
    my ($file) = @_;
    my @extra;
    open my $fh, '<', "$RealBin/../../tests/data/$file" or croak "open: $!";
    my @lines = <$fh>;
    close $fh or croak "close: $!";
    for my $line (@lines) {
        next if $line =~ /\A\#/xms;
        chomp $line;
        my %row;
        @row{qw(function case graph ints error o x)} = split /\t/xms, $line;
        $row{$_} = undef for grep { $row{$_} eq q{-} } keys %row;
        $row{$_} =~ tr/,/;/ for grep { defined $row{$_} } qw(o x);
        push @extra, \%row;
    }
    return @extra;
}

push @rows, additional_rows($_) for qw(charpoly_more.tsv charpoly_seidel.tsv);

# Given each independent row, when its function runs, then exact O/X values or errors agree.
for my $row (@rows) {
    my $fn = Math::RiceMath::GraphInvariants->can( $row->{function} );
    ok( $fn, "export $row->{function}" ) or next;
    my ( $got, $err );
    my $start = time;
    eval {
        $got = $fn->( Fixture::graph( $row->{graph} ), defined $row->{ints} ? $row->{ints} : () );
        1;
    } or $err = $@;
    note(sprintf("%.3fs %s %s",time-$start,$row->{function},$row->{case}));
    my $label = "$row->{function} $row->{case}";
    if ( defined $row->{error} ) { ok( Fixture::error_ok( $row->{error}, $err ), $label ); next; }
    ok( !$err, "$label succeeds" ) or next;
    my $values = ref $got && $got->isa($P) ? $got->coefficients : [$got];
    my $text   = [ map {"$_"} @{$values} ];
    is( $text, Fixture::exact( $row->{o} ), "$label O" );
    is( $text, Fixture::exact( $row->{x} ), "$label X" ) if defined $row->{x};
}
is( scalar @rows, 239, 'all 239 relevant fixture rows replayed' );

# Given empty input, when each polynomial runs, then its result is the constant one.
for my $name ( @names[ 0 .. 4 ] ) {
    my $fn = Math::RiceMath::GraphInvariants->can($name);
    next if !$fn;
    is( $fn->( $G->empty(0) )->coefficients, [1], "$name empty" );
}
for my $name ( @names[ 5 .. 6 ] ) {
    my $fn = Math::RiceMath::GraphInvariants->can($name);
    next if !$fn;
    is( "" . $fn->( $G->path(2), 128 ), '2', "$name length 128" );
}

# Given result types, when evaluated, then Rust unit-test values and errors agree.
sub error_is {
    my ( $kind, $code, $label ) = @_;
    return ok( Fixture::error_ok( $kind, dies { $code->() } ), $label );
}
if ( $P->can('new') ) {
    my $p = $P->from_coefficients( [ 0, -2, 3, -1 ] );
    is( [ $p->degree, $p->coefficient(40), "" . $p->evaluate(3) ], [ 3, 0, '-6' ], 'IntPoly' );
    is( $P->new->coefficients,                                     [0], 'zero polynomial' );
    is( $P->from_coefficients( [ 1, 0, 0 ] )->degree,              0,   'trailing zeros' );
    error_is( 'InvalidInput:c', sub { $P->from_coefficients( [ (1) x 34 ] ) }, 'too long' );
    error_is(
        'NoValue',
        sub { $P->from_coefficients( [ (0) x 32, 1 ] )->evaluate(16) },
        'Horner overflow'
    );
    my $t = $T->from_coefficients( 2, 1, [ 0, 1, 1, 0, 1, 0 ] );
    is( [ $t->x_degree, $t->y_degree, "" . $t->evaluate( 2, 2 ), $t->coefficient( 30, 0 ) ],
        [ 2, 1, '8', 0 ], 'TuttePoly' );
    error_is( 'InvalidInput:c', sub { $T->from_coefficients( 1, 1, [1] ) }, 'Tutte dimensions' );
    error_is(
        'NoValue',
        sub { $t->evaluate( '170141183460469231731687303715884105727', 2 ) },
        'Tutte overflow'
    );
    $t->add( 0, 0, '18446744073709551615' );
    error_is( 'NoValue', sub { $t->add( 0, 0, 1 ) }, 'u64 overflow' );
}
done_testing();
1;
