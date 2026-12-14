use strict;
use warnings;

use Math::RiceMath::GraphInvariants qw(wiener_index);
use Math::RiceMath::GraphInvariants::Graph ();

my $g = Math::RiceMath::GraphInvariants::Graph->path(4);
print wiener_index($g), "\n";
