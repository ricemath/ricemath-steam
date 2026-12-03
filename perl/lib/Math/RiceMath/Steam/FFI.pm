package Math::RiceMath::Steam::FFI;

use strict;
use warnings;
use File::Basename qw(dirname);
use File::Spec     ();
use Math::RiceMath::Steam::Error;

our @FIELDS = qw(p t rho v u h s cp cv w);

my $loaded;

# FFI::Platypus is loaded on the first call of load(), not at compile time.
sub _layout {
    my ( $class, @spec ) = @_;
    require FFI::Platypus::Record;
    ## no critic (BuiltinFunctions::ProhibitStringyEval) -- Platypus declares a record layout in the calling package.
    my $ok = eval "package $class; FFI::Platypus::Record->import; record_layout_1(\@spec); 1";
    if ( !$ok ) {
        die $@;    ## no critic (ErrorHandling::RequireCarping) -- Pass the Platypus error on.
    }
    return;
}

sub _records {
    _layout( 'Math::RiceMath::Steam::FFI::State',   map { ( double => $_ ) } @FIELDS );
    _layout( 'Math::RiceMath::Steam::FFI::State32', map { ( float  => $_ ) } @FIELDS );
    _layout(
        'Math::RiceMath::Steam::FFI::Detail',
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
    return;
}

sub load {
    return $loaded if $loaded;
    my $root = File::Spec->rel2abs( dirname(__FILE__) );
    $root = dirname($root) for 1 .. 5;
    my $file    = $^O eq 'darwin' ? 'libricemath_steam_capi.dylib' : 'libricemath_steam_capi.so';
    my $default = File::Spec->catfile( $root, 'target', 'release', $file );
    my $path    = $ENV{RICEMATH_STEAM_LIB} // $default;
    if ( !-f $path ) {
        Math::RiceMath::Steam::Error::LibraryNotFound->throw(
            message => "Library not found: RICEMATH_STEAM_LIB=$path; repository default=$default" );
    }
    require FFI::Platypus;
    FFI::Platypus->VERSION('2.00');
    _records();
    my $ffi = FFI::Platypus->new( api => 2, lib => $path );
    $ffi->type( 'record(Math::RiceMath::Steam::FFI::Detail)*'  => 'detail' );
    $ffi->type( 'record(Math::RiceMath::Steam::FFI::State)*'   => 'state' );
    $ffi->type( 'record(Math::RiceMath::Steam::FFI::State32)*' => 'state32' );
    $loaded = $ffi;
    return $ffi;
}

1;

__END__

=head1 NAME

Math::RiceMath::Steam::FFI - Internal C library loader and ABI records

=head1 DESCRIPTION

Uses C<RICEMATH_STEAM_LIB> if set, otherwise the repository's C<target/release>
shared library (C<.so>, or C<.dylib> on macOS). Records follow the C header.
L<FFI::Platypus> is loaded on the first call of C<load>.

=cut
