package main;
use strict;
use warnings;

BEGIN {
    if ( eval { require Test2::V0; 1; } ) {
        Test2::V0->import;
    }
    else { require Test::More; Test::More::plan( skip_all => 'Test2::V0 is not installed' ); }
}
use Carp qw(croak);
use File::Spec;
use FindBin                         qw($RealBin);
use Math::RiceMath::GraphInvariants ();

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "Cannot read $path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "Cannot close $path: $!";
    return $text;
}

my $dist   = File::Spec->catdir( $RealBin, '..' );
my $doc    = read_text( File::Spec->catfile( $dist, '..', 'docs', 'perl.md' ) );
my $script = File::Spec->catfile( $dist, 'examples', 'example.pl' );

# Given the document, when its Perl block is read, then it equals the runnable script.
my ($code) = $doc =~ /^```perl\n(.*?)^```/xms;
is( $code, read_text($script), 'document Perl block equals example.pl' );

# Given every optional export, when the API table is read, then it names that function.
for my $name (@Math::RiceMath::GraphInvariants::EXPORT_OK) {
    like( $doc, qr/^\|\s*`\Q$name\E`\s*\|/xms, "API table documents $name" );
}

# Given the example, when it runs, then each documented output line agrees.
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $doc =~ /\Q$marker\E\s*```text\n(.*?)^```/xms;
ok( defined $expected, 'expected output marker and text block exist' );
open my $pipe, '-|', $^X, "-I$dist/lib", $script or croak "Cannot run example: $!";
my @actual  = <$pipe>;
my $success = close $pipe;
ok( $success, 'example exits successfully' );
my @expected = split /(?<=\n)/xms, $expected // q{};
is( scalar @actual, scalar @expected, 'example output line count' );

for my $index ( 0 .. $#expected ) {
    is( $actual[$index], $expected[$index], 'example output line ' . ( $index + 1 ) );
}
done_testing();
1;
