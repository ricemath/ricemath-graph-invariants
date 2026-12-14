package main;

use strict;
use warnings;

use Carp qw(croak);

BEGIN {
    if ( eval { require Test2::V0; 1; } ) {
        Test2::V0->import;
    }
    else {
        require Test::More;
        Test::More::plan( skip_all => 'Test2::V0 is not installed' );
    }
}
use File::Find qw(find);
use File::Spec;
use FindBin qw($RealBin);
use version ();

my $dist = File::Spec->catdir( $RealBin, '..' );

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot read $path: $!";
    local $/ = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $!";
    return $text;
}

# Given the dist, every shipped file is listed and every listed file exists.
my $manifest = read_text( File::Spec->catfile( $dist, 'MANIFEST' ) );
my @listed   = split /\n/xms, $manifest;
my @found;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            push @found, File::Spec->abs2rel( $File::Find::name, $dist );
            return;
        },
    },
    $dist,
);
is( [ sort @listed ], [ sort @found ], 'MANIFEST lists every distribution file exactly once' );
for my $file (@listed) {
    ok( -f File::Spec->catfile( $dist, $file ), "Manifest entry exists: $file" );
}

# Given Cargo metadata, the loadable Perl module has the same version.
require Math::RiceMath::GraphInvariants;
pass('Module loads');
# Given the module version, when checked, then it is strict CPAN v0.1.1.
ok( version::is_strict($Math::RiceMath::GraphInvariants::VERSION), 'strict CPAN version' );
is( $Math::RiceMath::GraphInvariants::VERSION, 'v0.1.1', 'CPAN version is v0.1.1' );
# Given the standalone distribution, when inspected, then its oracle tables exist.
for my $name (qw(exact.tsv values.tsv values_f32.tsv)) {
    ok( -f File::Spec->catfile( $RealBin, 'fixtures', $name ), "bundled $name exists" );
}
my $cargo = read_text( File::Spec->catfile( $dist, '..', 'Cargo.toml' ) );
my ($version) = $cargo =~ /^version\s*=\s*"([^"]+)"/xms;
ok( defined $version, 'Cargo version exists' );
is( $Math::RiceMath::GraphInvariants::VERSION,          $version, 'Version matches Cargo.toml' );
is( scalar @Math::RiceMath::GraphInvariants::EXPORT_OK, 61,       '61 optional functions' );

done_testing();

1;
