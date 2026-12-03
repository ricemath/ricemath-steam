package Math::RiceMath::Steam;

use strict;
use warnings;

use Exporter 'import';
use Carp qw(croak);
use Math::RiceMath::Steam::FFI;

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

my @functions = (
    [ b23_pressure                    => 't' ],
    [ b23_temperature                 => 'p' ],
    [ thermal_conductivity_background => 'rho', 't' ],
    [ region1                         => 'p',   't' ],
    [ region2                         => 'p',   't' ],
    [ saturation_pressure             => 't' ],
    [ saturation_pressure_slope       => 't' ],
    [ saturation_temperature_slope    => 'p' ],
    [ vaporization_enthalpy           => 't' ],
    [ saturation_temperature          => 'p' ],
    [ region3                         => 'rho', 't' ],
    [ region3_pt                      => 'p',   't' ],
    [ saturated_liquid_region3        => 't' ],
    [ saturated_vapor_region3         => 't' ],
);

for my $row (@functions) {
    my ( $base, @args ) = @{$row};
    for my $suffix ( q{}, '_f32' ) {
        my $name   = $base . $suffix;
        my $number = $suffix ? 'float' : 'double';
        my $state  = $base =~ /region[123]/xms;
        my $class  = 'Math::RiceMath::Steam::FFI::State' . ( $suffix ? '32' : q{} );
        my $output = $state ? ( $suffix ? 'state32' : 'state' ) : "$number*";
        my $function;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table functions.
        *{$name} = sub {
            croak "$name expects (" . join( ', ', @args ) . ')' if @_ != @args;
            $function
                //= Math::RiceMath::Steam::FFI::load()
                ->function( "rm_steam_$name",
                [ ( ($number) x @args ), $output, 'detail' ], 'sint32' );
            my $detail = Math::RiceMath::Steam::FFI::Detail->new;
            my $result = $state ? $class->new : 0;
            my $status = $function->call( @_, $state ? $result : \$result, $detail );
            Math::RiceMath::Steam::Error->from_detail($detail) if $status;
            return $state
                ? { map { $_ => $result->$_ } @Math::RiceMath::Steam::FFI::FIELDS }
                : $result;
        };
        push @EXPORT_OK, $name;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Steam - Perl binding of the ricemath-steam C library

=head1 SYNOPSIS

    use Math::RiceMath::Steam ();
    print "version $Math::RiceMath::Steam::VERSION\n";

=head1 DESCRIPTION

This module binds the C library built by the C<capi/> crate with L<FFI::Platypus>.
Functions may be imported explicitly. Each C<_f32> twin accepts and returns values
rounded to single precision. State functions return a hash with C<p t rho v u h s cp cv w>.

=head1 FUNCTIONS

=over

=item b23_pressure(t), b23_pressure_f32(t)

B23 boundary pressure in MPa from temperature in K.

=item b23_temperature(p), b23_temperature_f32(p)

B23 boundary temperature in K from pressure in MPa.

=item thermal_conductivity_background(rho, t), thermal_conductivity_background_f32(rho, t)

Background conductivity in W/(m K); density in kg/m^3, temperature in K.

=item region1(p, t), region1_f32(p, t)

Region 1 state; pressure in MPa, temperature in K.

=item region2(p, t), region2_f32(p, t)

Region 2 state; pressure in MPa, temperature in K.

=item saturation_pressure(t), saturation_pressure_f32(t)

Saturation pressure in MPa from temperature in K.

=item saturation_pressure_slope(t), saturation_pressure_slope_f32(t)

Saturation pressure slope in MPa/K from temperature in K.

=item saturation_temperature_slope(p), saturation_temperature_slope_f32(p)

Saturation temperature slope in K/MPa from pressure in MPa.

=item vaporization_enthalpy(t), vaporization_enthalpy_f32(t)

Vaporization enthalpy in kJ/kg from temperature in K.

=item saturation_temperature(p), saturation_temperature_f32(p)

Saturation temperature in K from pressure in MPa.

=item region3(rho, t), region3_f32(rho, t)

Region 3 state from density in kg/m^3 and temperature in K.

=item region3_pt(p, t), region3_pt_f32(p, t)

Region 3 state from pressure in MPa and temperature in K.

=item saturated_liquid_region3(t), saturated_liquid_region3_f32(t)

Region 3 saturated liquid state from temperature in K.

=item saturated_vapor_region3(t), saturated_vapor_region3_f32(t)

Region 3 saturated vapor state from temperature in K.

=back

=head1 ERRORS

C errors throw subclasses of L<Math::RiceMath::Steam::Error> with caller-owned
detail fields. Missing shared libraries throw C<Math::RiceMath::Steam::Error::LibraryNotFound>
and name the environment path and repository default. Wrong arity throws a Perl exception.

=head1 LICENSE

MIT OR Apache-2.0

=cut
