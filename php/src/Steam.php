<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/*.h

declare(strict_types=1);

namespace RiceMath\Steam;

/**
 * Every plain function of the C library; the F32 forms round each result to float.
 */
final class Steam
{
    public static function version(): string
    {
        return Native::version();
    }

    public static function region1(float $p, float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region1($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function region1F32(float $p, float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region1_f32($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function region2(float $p, float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region2($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function region2F32(float $p, float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region2_f32($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function region3(float $rho, float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region3($rho, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function region3F32(float $rho, float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region3_f32($rho, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function region5(float $p, float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function region5F32(float $p, float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5_f32($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function statePt(float $p, float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_pt($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function statePtF32(float $p, float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_pt_f32($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function saturatedLiquid(float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_liquid($t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function saturatedLiquidF32(float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_liquid_f32($t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function saturatedVapor(float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_vapor($t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function saturatedVaporF32(float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_vapor_f32($t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function saturationPressure(float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_pressure($t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function saturationPressureF32(float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_pressure_f32($t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function saturationTemperature(float $p): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_temperature($p, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function saturationTemperatureF32(float $p): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_temperature_f32($p, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function b23Pressure(float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_b23_pressure($t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function b23PressureF32(float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_b23_pressure_f32($t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function b23Temperature(float $p): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_b23_temperature($p, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function b23TemperatureF32(float $p): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_b23_temperature_f32($p, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function surfaceTension(float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_surface_tension($t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function surfaceTensionF32(float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_surface_tension_f32($t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function viscosity(float $rho, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_viscosity($rho, $t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function viscosityF32(float $rho, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_viscosity_f32($rho, $t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function thermalConductivityBackground(float $rho, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_conductivity_background($rho, $t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function thermalConductivityBackgroundF32(float $rho, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_conductivity_background_f32($rho, $t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function thermalConductivity(float $p, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_conductivity($p, $t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function thermalConductivityF32(float $p, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_conductivity_f32($p, $t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function thermalConductivityRhoT(float $rho, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_conductivity_rho_t($rho, $t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function thermalConductivityRhoTF32(float $rho, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_conductivity_rho_t_f32($rho, $t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function region2Metastable(float $p, float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region2_metastable($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function region2MetastableF32(float $p, float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region2_metastable_f32($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function dielectricConstant(float $t, float $rho): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_dielectric_constant($t, $rho, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function dielectricConstantF32(float $t, float $rho): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_dielectric_constant_f32($t, $rho, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function refractiveIndex(float $t, float $rho, float $wavelength): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_refractive_index($t, $rho, $wavelength, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function refractiveIndexF32(float $t, float $rho, float $wavelength): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_refractive_index_f32($t, $rho, $wavelength, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function regionOf(float $p, float $t): Region
    {
        $ffi = Native::ffi();
        $out = $ffi->new('int32_t[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region_of($p, $t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return Region::from($out[0]);
    }

    public static function regionOfF32(float $p, float $t): int
    {
        $ffi = Native::ffi();
        $out = $ffi->new('int32_t[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region_of_f32($p, $t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return $out[0];
    }

    public static function saturationPressureSlope(float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_pressure_slope($t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function saturationPressureSlopeF32(float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_pressure_slope_f32($t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function saturationTemperatureSlope(float $p): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_temperature_slope($p, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function saturationTemperatureSlopeF32(float $p): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_temperature_slope_f32($p, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function vaporizationEnthalpy(float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_vaporization_enthalpy($t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function vaporizationEnthalpyF32(float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_vaporization_enthalpy_f32($t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function region3Pt(float $p, float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region3_pt($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function region3PtF32(float $p, float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region3_pt_f32($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function saturatedLiquidRegion3(float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_liquid_region3($t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function saturatedLiquidRegion3F32(float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_liquid_region3_f32($t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function saturatedVaporRegion3(float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_vapor_region3($t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function saturatedVaporRegion3F32(float $t): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_vapor_region3_f32($t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function region5ThermalCoefficients(float $p, float $t): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5_thermal_coefficients($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return array_map(floatval(...), iterator_to_array($out, false));
    }

    public static function region5ThermalCoefficientsF32(float $p, float $t): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5_thermal_coefficients_f32($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return array_map(floatval(...), iterator_to_array($out, false));
    }

    public static function region5Ph(float $p, float $h): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5_ph($p, $h, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function region5PhF32(float $p, float $h): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5_ph_f32($p, $h, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function region5Ps(float $p, float $s): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5_ps($p, $s, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function region5PsF32(float $p, float $s): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5_ps_f32($p, $s, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function statePh(float $p, float $h): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_ph($p, $h, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function statePhF32(float $p, float $h): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_ph_f32($p, $h, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function statePs(float $p, float $s): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_ps($p, $s, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function statePsF32(float $p, float $s): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_ps_f32($p, $s, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function thermalCoefficientsPt(float $p, float $t): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_coefficients_pt($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return array_map(floatval(...), iterator_to_array($out, false));
    }

    public static function thermalCoefficientsPtF32(float $p, float $t): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_coefficients_pt_f32($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return array_map(floatval(...), iterator_to_array($out, false));
    }

    public static function qualityPh(float $p, float $h): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_quality_ph($p, $h, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function qualityPhF32(float $p, float $h): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_quality_ph_f32($p, $h, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function qualityPs(float $p, float $s): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_quality_ps($p, $s, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function qualityPsF32(float $p, float $s): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_quality_ps_f32($p, $s, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function wetPropertiesPx(float $p, float $x): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[4]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_wet_properties_px($p, $x, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return array_map(floatval(...), iterator_to_array($out, false));
    }

    public static function wetPropertiesPxF32(float $p, float $x): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[4]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_wet_properties_px_f32($p, $x, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return array_map(floatval(...), iterator_to_array($out, false));
    }

    public static function statePx(float $p, float $x): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_px($p, $x, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function statePxF32(float $p, float $x): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_px_f32($p, $x, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function stateTx(float $t, float $x): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_tx($t, $x, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function stateTxF32(float $t, float $x): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_tx_f32($t, $x, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function stateTv(float $t, float $v): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_tv($t, $v, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function stateTvF32(float $t, float $v): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_tv_f32($t, $v, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function stateTrho(float $t, float $rho): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_trho($t, $rho, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function stateTrhoF32(float $t, float $rho): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_trho_f32($t, $rho, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function statePv(float $p, float $v): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_pv($p, $v, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function statePvF32(float $p, float $v): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_pv_f32($p, $v, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function stateHs(float $h, float $s): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_hs($h, $s, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function stateHsF32(float $h, float $s): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_hs_f32($h, $s, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function ionizationPkw(float $t, float $rho): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_ionization_pkw($t, $rho, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function ionizationPkwF32(float $t, float $rho): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_ionization_pkw_f32($t, $rho, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function ionizationPkwPt(float $p, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_ionization_pkw_pt($p, $t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function ionizationPkwPtF32(float $p, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_ionization_pkw_pt_f32($p, $t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function ionizationPkwSaturatedLiquid(float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_ionization_pkw_saturated_liquid($t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function ionizationPkwSaturatedLiquidF32(float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_ionization_pkw_saturated_liquid_f32($t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function neutralPh(float $p, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_neutral_ph($p, $t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function neutralPhF32(float $p, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_neutral_ph_f32($p, $t, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function property(int $output, int $input1, float $value1, int $input2, float $value2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_property($output, $input1, $value1, $input2, $value2, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function propertyF32(int $output, int $input1, float $value1, int $input2, float $value2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_property_f32($output, $input1, $value1, $input2, $value2, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function propertyText(string $output, string $input1, float $value1, string $input2, float $value2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_property_text($output, $input1, $value1, $input2, $value2, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function propertyTextF32(string $output, string $input1, float $value1, string $input2, float $value2): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_property_text_f32($output, $input1, $value1, $input2, $value2, $out, \FFI::addr($detail));
        Native::check($status, $detail);
        return (float) $out[0];
    }

    public static function pressuresTs(float $t, float $s): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[2]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_pressures_ts($t, $s, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return array_map(floatval(...), iterator_to_array($out, false));
    }

    public static function pressuresTsF32(float $t, float $s): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[2]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_pressures_ts_f32($t, $s, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return array_map(floatval(...), iterator_to_array($out, false));
    }

    public static function stateTs(float $t, float $s): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_ts($t, $s, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function stateTsF32(float $t, float $s): State
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_ts_f32($t, $s, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return State::fromC($out);
    }

    public static function steamState(float $p, float $t): WholeState
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_whole_state');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_steam_state($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return WholeState::fromC($out);
    }

    public static function steamStateF32(float $p, float $t): WholeState
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_whole_state_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_steam_state_f32($p, $t, \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return WholeState::fromC($out);
    }
}
