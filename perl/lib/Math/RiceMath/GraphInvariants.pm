package Math::RiceMath::GraphInvariants;

use strict;
use warnings;

use Exporter qw(import);

use Math::RiceMath::GraphInvariants::Error ();
use Math::RiceMath::GraphInvariants::Graph ();

our $VERSION = '0.1.0';

# The new modules are classes: they have no function to export.
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::GraphInvariants - Pure-Perl graph invariants

=head1 SYNOPSIS

    use Math::RiceMath::GraphInvariants ();

=head1 DESCRIPTION

A pure-Perl port of RiceMath graph invariants, with no runtime dependency
outside the Perl core. It loads L<Math::RiceMath::GraphInvariants::Error> (the
error classes) and L<Math::RiceMath::GraphInvariants::Graph> (the graph type).
Both are classes, so C<@EXPORT_OK> still has no function name.

=head1 LICENSE

Copyright Kevin J. Rice.

This software is available under MIT OR Apache-2.0.

=cut
