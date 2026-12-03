package Math::RiceMath::Steam::FFI;

use strict;
use warnings;
use FFI::Platypus 2.00;
use FFI::Platypus::Record;
use File::Basename qw(dirname);
use File::Spec     ();
use Math::RiceMath::Steam::Error;

our @FIELDS = qw(p t rho v u h s cp cv w);

{

    package Math::RiceMath::Steam::FFI::State;    ## no critic (Modules::ProhibitMultiplePackages) -- Internal ABI record.
    use FFI::Platypus::Record;
    record_layout_1( map { ( double => $_ ) } @Math::RiceMath::Steam::FFI::FIELDS );
}
{

    package Math::RiceMath::Steam::FFI::State32;    ## no critic (Modules::ProhibitMultiplePackages) -- Internal ABI record.
    use FFI::Platypus::Record;
    record_layout_1( map { ( float => $_ ) } @Math::RiceMath::Steam::FFI::FIELDS );
}
{

    package Math::RiceMath::Steam::FFI::Detail;     ## no critic (Modules::ProhibitMultiplePackages) -- Internal ABI record.
    use FFI::Platypus::Record;
    record_layout_1(
        sint32        => 'code',
        uint32        => 'set',
        uint64        => 'expected',
        uint64        => 'found',
        uint64        => 'index',
        double        => 'expected_value',
        double        => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason',
    );
}

sub load {
    my $root = File::Spec->rel2abs( dirname(__FILE__) );
    $root = dirname($root) for 1 .. 5;
    my $file    = $^O eq 'darwin' ? 'libricemath_steam_capi.dylib' : 'libricemath_steam_capi.so';
    my $default = File::Spec->catfile( $root, 'target', 'release', $file );
    my $path    = $ENV{RICEMATH_STEAM_LIB} // $default;
    if ( !-f $path ) {
        Math::RiceMath::Steam::Error::LibraryNotFound->throw(
            message => "Library not found: RICEMATH_STEAM_LIB=$path; repository default=$default" );
    }
    my $ffi = FFI::Platypus->new( api => 2, lib => $path );
    $ffi->type( 'record(Math::RiceMath::Steam::FFI::Detail)*'  => 'detail' );
    $ffi->type( 'record(Math::RiceMath::Steam::FFI::State)*'   => 'state' );
    $ffi->type( 'record(Math::RiceMath::Steam::FFI::State32)*' => 'state32' );
    return $ffi;
}

1;

__END__

=head1 NAME

Math::RiceMath::Steam::FFI - Internal C library loader and ABI records

=head1 DESCRIPTION

Uses C<RICEMATH_STEAM_LIB> if set, otherwise the repository's C<target/release>
shared library (C<.so>, or C<.dylib> on macOS). Records follow the C header.

=cut
