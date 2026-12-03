package main;

use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Carp   qw(croak);
use Replay ();

# Given no results path, when replay starts, then it names the required variable.
my $path = $ENV{RICEMATH_STEAM_RESULTS}
    or croak 'RICEMATH_STEAM_RESULTS must name the Rust fixture results file';

# Given Rust R records, when public Perl subs run, then status, bits and field agree.
my $report = Replay::replay($path);
note($_) for @{ $report->{differences} };
note("Perl replay: $report->{rows} rows, $report->{failures} differences");
is( $report->{failures}, 0, 'every R line has equal status, bits and detail field' );

# Given END and the function table, when counted, then every function has records.
is( $report->{rows}, $report->{end}, 'R count equals END' );
for my $name ( Replay::function_names() ) {
    for my $type (qw(f64 f32)) {
        ok( $report->{seen}{"$name/$type"}, "$name $type has a line" );
    }
}

done_testing;

1;
