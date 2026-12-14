package main;

use strict;
use warnings;

use Test2::V0;
use File::Find ();
use File::Spec ();
use Carp       qw(croak);
use version    ();

# The test runs from the repository root (prove perl/t) or from perl/ (make test).
my $perl_dir = -f 'perl/MANIFEST' ? 'perl'       : '.';
my $cargo    = -f 'Cargo.toml'    ? 'Cargo.toml' : File::Spec->catfile( '..', 'Cargo.toml' );

my %listed;
open my $mh, '<', "$perl_dir/MANIFEST" or croak "MANIFEST: $!";
while ( my $line = <$mh> ) {
    chomp $line;
    next if $line eq q{};
    my ($name) = split /\s+/xms, $line;
    $listed{$name} = 1;
}
close $mh or croak "MANIFEST: $!";

my %found;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $_;
            return if $_ =~ m{/(?:META[.](?:yml|json)|MYMETA[.][^/]+)\z}xms;
            return if $_ =~ m{/(?:Makefile(?:[.]old)?|pm_to_blib)\z}xms;
            return if $_ =~ m{/blib/}xms;
            my $rel = File::Spec->abs2rel( $_, $perl_dir );
            $rel =~ s{\\}{/}gxms;
            $found{$rel} = 1;
        },
    },
    $perl_dir
);

ok( -f "$perl_dir/$_", "MANIFEST line exists: $_" ) for sort keys %listed;

ok( $listed{$_}, "file is in MANIFEST: $_" ) for sort keys %found;

my $cargo_version;
if ( -f $cargo ) {
    open my $ch, '<', $cargo or croak "Cargo.toml: $!";
    while ( my $line = <$ch> ) {
        if ( $line =~ m{\A version \s* = \s* "([^"]+)"}xms ) { $cargo_version = $1; last; }
    }
    close $ch or croak "Cargo.toml: $!";
}

require Math::RiceMath::Steam;
ok( version::is_strict($Math::RiceMath::Steam::VERSION), 'VERSION is a strict CPAN version' );
if ( defined $cargo_version ) {
    ( my $plain = $Math::RiceMath::Steam::VERSION ) =~ s/\A v//xms;
    is( $plain, $cargo_version, 'VERSION equals Cargo.toml version' );
}
ok( Math::RiceMath::Steam->can('import'), 'the module loads' );

done_testing;

1;
