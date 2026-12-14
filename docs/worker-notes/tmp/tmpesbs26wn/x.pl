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
