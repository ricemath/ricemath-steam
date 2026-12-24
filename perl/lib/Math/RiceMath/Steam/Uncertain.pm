package Math::RiceMath::Steam::Uncertain;

use strict;
use warnings;
use Carp         qw(carp croak);
use Scalar::Util qw(blessed looks_like_number);
use Math::RiceMath::Steam::FFI;
use Math::RiceMath::Steam::Error;

our $VERSION = 'v0.1.2';

my %functions;
my $note_text;

# True when a function with propagation gets a reference argument (the plain path found a non-number).
sub wanted {
    my ( $base, @args ) = @_;
    return $base ne 'region_of' && grep {ref} @args;
}

# Names of the outputs of the functions that do not return one number or a state.
sub output_names {
    my ( $base, $length ) = @_;
    return @Math::RiceMath::Steam::FFI::FIELDS if $length == 10;
    return qw(v u h s)                         if $base eq 'wet_properties_px';
    return qw(alpha kappa mu)                  if $length == 3;
    return ($base);
}

sub _fail_std_dev {
    my ( $name, $why ) = @_;
    return croak "InvalidStdDev std_dev of input '$name': $why";
}

# Splits the arguments into values and standard deviations; a plain number has std_dev 0.
sub _split {
    my ( $names, @args ) = @_;
    my ( @value, @std );
    for my $i ( 0 .. $#args ) {
        my ( $x, $name ) = ( $args[$i], $names->[$i] );
        if ( !ref $x ) {
            push @value, $x;
            push @std,   0;
            next;
        }
        if ( blessed($x) ) {
            croak
                "UnsupportedUncertain input '$name': an Uncertain object would lose its correlations; "
                . 'pass a record { value => ..., std_dev => ... } and the gradient of the result'
                if ref($x) =~ /Uncertain/xms;
            croak "InvalidInput input '$name': expected a number or a record { value, std_dev }";
        }
        croak "InvalidInput input '$name': expected a number or a record { value, std_dev }"
            if ref $x ne 'HASH' || !exists $x->{value};
        my $s = $x->{std_dev};
        _fail_std_dev( $name, 'missing' )      if !defined $s;
        _fail_std_dev( $name, 'not a number' ) if !looks_like_number($s);
        _fail_std_dev( $name, 'negative, infinite or NaN' )
            if !( $s >= 0 ) || $s == 9**9**9;
        push @value, $x->{value};
        push @std,   $s + 0;
    }
    return ( \@value, \@std );
}

sub _note_text {
    my ($note) = @_;
    $note_text //= Math::RiceMath::Steam::FFI::load()
        ->function( 'rm_steam_note_text' => ['sint32'] => 'string' );
    return $note_text->call($note);
}

# Calls one function with records. $name is the full name (with _f32 when single precision).
sub call {
    my ( $name, $base, $names, $length, @args ) = @_;
    my ( $value, $std ) = _split( $names, @args );
    my @out_names = output_names( $base, $length );
    my ( $n, $m ) = ( scalar @{$names}, scalar @out_names );
    my $symbol   = $name =~ /\A(.*)_f32\z/xms ? "$1_propagate_f32" : "${name}_propagate";
    my $function = $functions{$symbol} //= Math::RiceMath::Steam::FFI::load()->function(
        "rm_steam_$symbol",
        [   "double[$n]",                  "double[$n]",
            'opaque',                      "double[$m]",
            "double[$m]",                  "sint32[$m]",
            'double[' . ( $m * $n ) . ']', 'detail'
        ],
        'sint32'
    );
    my ( @out_value, @out_std, @out_note, @out_grad );
    @out_value = @out_std = @out_note = (0) x $m;
    @out_grad  = (0) x ( $m * $n );
    my $detail = Math::RiceMath::Steam::FFI::Detail->new;
    my $status
        = $function->call( $value, $std, undef, \@out_value, \@out_std, \@out_note, \@out_grad,
        $detail );
    Math::RiceMath::Steam::Error->from_detail($detail) if $status;

    my ( %by_name, %unavailable, %warned );
    for my $k ( 0 .. $m - 1 ) {
        my $note  = $out_note[$k];
        my $kind  = $note % 256;
        my $pos   = int( $note / 256 ) - 1;
        my $input = $pos >= 0 ? $names->[$pos] : undef;
        if ( $kind == 2 ) {
            $unavailable{ $out_names[$k] } = _note_text($note);
            $by_name{ $out_names[$k] }     = undef;
            next;
        }
        my %rec = (
            value    => $out_value[$k],
            std_dev  => $out_std[$k],
            gradient => [ @out_grad[ $k * $n .. $k * $n + $n - 1 ] ],
        );
        if ( $kind == 1 ) {
            $rec{near_limit} = $input // q{};
            carp "$name: near_limit: input '"
                . ( $input // 'an input' )
                . "' is within 2 standard deviations of a limit"
                if !$warned{ $input // q{} }++;
        }
        $by_name{ $out_names[$k] } = \%rec;
    }
    if ( $m == 1 ) {
        croak "$name: unavailable: $unavailable{$base}" if %unavailable;
        return $by_name{$base};
    }
    croak "$name: no output is available: "
        . join( '; ', map {"$_: $unavailable{$_}"} sort keys %unavailable )
        if keys %unavailable == $m;
    $by_name{unavailable} = \%unavailable if %unavailable;
    return \%by_name;
}

1;

__END__

=head1 NAME

Math::RiceMath::Steam::Uncertain - Internal: calls with records C<< { value, std_dev } >>

=head1 DESCRIPTION

Used by the functions of L<Math::RiceMath::Steam> when an argument is a hash reference.
It calls the C<_propagate> function of the C library. Inputs count as independent.
A function with one output returns a record C<< { value, std_dev, gradient } >>;
a function with several outputs returns a hash reference of such records by output name.
A note C<near_limit> adds the key C<near_limit> (the input name) and calls C<carp>.
An output that is C<unavailable> is C<undef> and the key C<unavailable> maps its name to the reason.

=cut
