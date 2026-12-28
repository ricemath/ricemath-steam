<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/*.h

declare(strict_types=1);

namespace RiceMath\Steam;

/**
 * Every function with a standard deviation (the _u and _propagate calls).
 */
final class Uncertain
{
    public static function region1(Measured $p, Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region1_u($p->toC('rm_measured'), $t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function region1F32(Measured $p, Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region1_f32_u($p->toC('rm_measured_f32'), $t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function region2(Measured $p, Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region2_u($p->toC('rm_measured'), $t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function region2F32(Measured $p, Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region2_f32_u($p->toC('rm_measured_f32'), $t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function region3(Measured $rho, Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region3_u($rho->toC('rm_measured'), $t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function region3F32(Measured $rho, Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region3_f32_u($rho->toC('rm_measured_f32'), $t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function region5(Measured $p, Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5_u($p->toC('rm_measured'), $t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function region5F32(Measured $p, Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5_f32_u($p->toC('rm_measured_f32'), $t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function statePt(Measured $p, Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_pt_u($p->toC('rm_measured'), $t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function statePtF32(Measured $p, Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_pt_f32_u($p->toC('rm_measured_f32'), $t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function saturatedLiquid(Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_liquid_u($t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function saturatedLiquidF32(Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_liquid_f32_u($t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function saturatedVapor(Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_vapor_u($t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function saturatedVaporF32(Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_vapor_f32_u($t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function saturationPressure(Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_pressure_u($t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function saturationPressureF32(Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_pressure_f32_u($t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function saturationTemperature(Measured $p): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_temperature_u($p->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function saturationTemperatureF32(Measured $p): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_temperature_f32_u($p->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function b23Pressure(Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_b23_pressure_u($t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function b23PressureF32(Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_b23_pressure_f32_u($t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function b23Temperature(Measured $p): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_b23_temperature_u($p->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function b23TemperatureF32(Measured $p): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_b23_temperature_f32_u($p->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function surfaceTension(Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_surface_tension_u($t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function surfaceTensionF32(Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_surface_tension_f32_u($t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function viscosity(Measured $rho, Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_viscosity_u($rho->toC('rm_measured'), $t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function viscosityF32(Measured $rho, Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_viscosity_f32_u($rho->toC('rm_measured_f32'), $t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function thermalConductivityBackground(Measured $rho, Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_conductivity_background_u($rho->toC('rm_measured'), $t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function thermalConductivityBackgroundF32(Measured $rho, Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_conductivity_background_f32_u($rho->toC('rm_measured_f32'), $t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function thermalConductivity(Measured $p, Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_conductivity_u($p->toC('rm_measured'), $t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function thermalConductivityF32(Measured $p, Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_conductivity_f32_u($p->toC('rm_measured_f32'), $t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function thermalConductivityRhoT(Measured $rho, Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_conductivity_rho_t_u($rho->toC('rm_measured'), $t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function thermalConductivityRhoTF32(Measured $rho, Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_conductivity_rho_t_f32_u($rho->toC('rm_measured_f32'), $t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function region2Metastable(Measured $p, Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region2_metastable_u($p->toC('rm_measured'), $t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function region2MetastableF32(Measured $p, Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region2_metastable_f32_u($p->toC('rm_measured_f32'), $t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function dielectricConstant(Measured $t, Measured $rho): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_dielectric_constant_u($t->toC('rm_measured'), $rho->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function dielectricConstantF32(Measured $t, Measured $rho): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_dielectric_constant_f32_u($t->toC('rm_measured_f32'), $rho->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function refractiveIndex(Measured $t, Measured $rho, Measured $wavelength): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_refractive_index_u($t->toC('rm_measured'), $rho->toC('rm_measured'), $wavelength->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function refractiveIndexF32(Measured $t, Measured $rho, Measured $wavelength): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_refractive_index_f32_u($t->toC('rm_measured_f32'), $rho->toC('rm_measured_f32'), $wavelength->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function saturationPressureSlope(Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_pressure_slope_u($t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function saturationPressureSlopeF32(Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_pressure_slope_f32_u($t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function saturationTemperatureSlope(Measured $p): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_temperature_slope_u($p->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function saturationTemperatureSlopeF32(Measured $p): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturation_temperature_slope_f32_u($p->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function vaporizationEnthalpy(Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_vaporization_enthalpy_u($t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function vaporizationEnthalpyF32(Measured $t): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_vaporization_enthalpy_f32_u($t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function region3Pt(Measured $p, Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region3_pt_u($p->toC('rm_measured'), $t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function region3PtF32(Measured $p, Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region3_pt_f32_u($p->toC('rm_measured_f32'), $t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function saturatedLiquidRegion3(Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_liquid_region3_u($t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function saturatedLiquidRegion3F32(Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_liquid_region3_f32_u($t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function saturatedVaporRegion3(Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_vapor_region3_u($t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function saturatedVaporRegion3F32(Measured $t): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_saturated_vapor_region3_f32_u($t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function region5ThermalCoefficients(Measured $p, Measured $t): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out[3]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5_thermal_coefficients_u($p->toC('rm_measured'), $t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return array_map(Measured::fromC(...), iterator_to_array($out, false));
    }

    public static function region5ThermalCoefficientsF32(Measured $p, Measured $t): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32[3]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5_thermal_coefficients_f32_u($p->toC('rm_measured_f32'), $t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return array_map(Measured::fromC(...), iterator_to_array($out, false));
    }

    public static function region5Ph(Measured $p, Measured $h): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5_ph_u($p->toC('rm_measured'), $h->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function region5PhF32(Measured $p, Measured $h): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5_ph_f32_u($p->toC('rm_measured_f32'), $h->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function region5Ps(Measured $p, Measured $s): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5_ps_u($p->toC('rm_measured'), $s->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function region5PsF32(Measured $p, Measured $s): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_region5_ps_f32_u($p->toC('rm_measured_f32'), $s->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function statePh(Measured $p, Measured $h): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_ph_u($p->toC('rm_measured'), $h->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function statePhF32(Measured $p, Measured $h): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_ph_f32_u($p->toC('rm_measured_f32'), $h->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function statePs(Measured $p, Measured $s): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_ps_u($p->toC('rm_measured'), $s->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function statePsF32(Measured $p, Measured $s): StateMeasured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_steam_state_measured_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_state_ps_f32_u($p->toC('rm_measured_f32'), $s->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return StateMeasured::fromC($out);
    }

    public static function thermalCoefficientsPt(Measured $p, Measured $t): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out[3]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_coefficients_pt_u($p->toC('rm_measured'), $t->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return array_map(Measured::fromC(...), iterator_to_array($out, false));
    }

    public static function thermalCoefficientsPtF32(Measured $p, Measured $t): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32[3]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_thermal_coefficients_pt_f32_u($p->toC('rm_measured_f32'), $t->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return array_map(Measured::fromC(...), iterator_to_array($out, false));
    }

    public static function qualityPh(Measured $p, Measured $h): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_quality_ph_u($p->toC('rm_measured'), $h->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function qualityPhF32(Measured $p, Measured $h): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_quality_ph_f32_u($p->toC('rm_measured_f32'), $h->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function qualityPs(Measured $p, Measured $s): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_quality_ps_u($p->toC('rm_measured'), $s->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function qualityPsF32(Measured $p, Measured $s): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_quality_ps_f32_u($p->toC('rm_measured_f32'), $s->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return Measured::fromC($out);
    }

    public static function wetPropertiesPx(Measured $p, Measured $x): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out[4]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_wet_properties_px_u($p->toC('rm_measured'), $x->toC('rm_measured'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return array_map(Measured::fromC(...), iterator_to_array($out, false));
    }

    public static function wetPropertiesPxF32(Measured $p, Measured $x): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_measured_out_f32[4]');
        $detail = $ffi->new('rm_steam_error_detail');
        $status = $ffi->rm_steam_wet_properties_px_f32_u($p->toC('rm_measured_f32'), $x->toC('rm_measured_f32'), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);
        return array_map(Measured::fromC(...), iterator_to_array($out, false));
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function b23PressurePropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_b23_pressure_propagate', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function b23PressurePropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_b23_pressure_propagate_f32', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function b23TemperaturePropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_b23_temperature_propagate', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function b23TemperaturePropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_b23_temperature_propagate_f32', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function dielectricConstantPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_dielectric_constant_propagate', 2, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function dielectricConstantPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_dielectric_constant_propagate_f32', 2, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function qualityPhPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_quality_ph_propagate', 2, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function qualityPhPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_quality_ph_propagate_f32', 2, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function qualityPsPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_quality_ps_propagate', 2, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function qualityPsPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_quality_ps_propagate_f32', 2, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function refractiveIndexPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_refractive_index_propagate', 3, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function refractiveIndexPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_refractive_index_propagate_f32', 3, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region1Propagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region1_propagate', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region1PropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region1_propagate_f32', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region2MetastablePropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region2_metastable_propagate', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region2MetastablePropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region2_metastable_propagate_f32', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region2Propagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region2_propagate', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region2PropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region2_propagate_f32', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region3Propagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region3_propagate', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region3PropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region3_propagate_f32', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region3PtPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region3_pt_propagate', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region3PtPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region3_pt_propagate_f32', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region5PhPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region5_ph_propagate', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region5PhPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region5_ph_propagate_f32', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region5Propagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region5_propagate', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region5PropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region5_propagate_f32', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region5PsPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region5_ps_propagate', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region5PsPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region5_ps_propagate_f32', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region5ThermalCoefficientsPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region5_thermal_coefficients_propagate', 2, 3,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function region5ThermalCoefficientsPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_region5_thermal_coefficients_propagate_f32', 2, 3,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturatedLiquidPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturated_liquid_propagate', 1, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturatedLiquidPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturated_liquid_propagate_f32', 1, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturatedLiquidRegion3Propagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturated_liquid_region3_propagate', 1, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturatedLiquidRegion3PropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturated_liquid_region3_propagate_f32', 1, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturatedVaporPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturated_vapor_propagate', 1, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturatedVaporPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturated_vapor_propagate_f32', 1, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturatedVaporRegion3Propagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturated_vapor_region3_propagate', 1, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturatedVaporRegion3PropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturated_vapor_region3_propagate_f32', 1, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturationPressurePropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturation_pressure_propagate', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturationPressurePropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturation_pressure_propagate_f32', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturationPressureSlopePropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturation_pressure_slope_propagate', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturationPressureSlopePropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturation_pressure_slope_propagate_f32', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturationTemperaturePropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturation_temperature_propagate', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturationTemperaturePropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturation_temperature_propagate_f32', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturationTemperatureSlopePropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturation_temperature_slope_propagate', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function saturationTemperatureSlopePropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_saturation_temperature_slope_propagate_f32', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function statePhPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_state_ph_propagate', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function statePhPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_state_ph_propagate_f32', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function statePsPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_state_ps_propagate', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function statePsPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_state_ps_propagate_f32', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function statePtPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_state_pt_propagate', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function statePtPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_state_pt_propagate_f32', 2, 10,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function surfaceTensionPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_surface_tension_propagate', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function surfaceTensionPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_surface_tension_propagate_f32', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function thermalCoefficientsPtPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_thermal_coefficients_pt_propagate', 2, 3,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function thermalCoefficientsPtPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_thermal_coefficients_pt_propagate_f32', 2, 3,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function thermalConductivityBackgroundPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_thermal_conductivity_background_propagate', 2, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function thermalConductivityBackgroundPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_thermal_conductivity_background_propagate_f32', 2, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function thermalConductivityPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_thermal_conductivity_propagate', 2, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function thermalConductivityPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_thermal_conductivity_propagate_f32', 2, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function thermalConductivityRhoTPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_thermal_conductivity_rho_t_propagate', 2, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function thermalConductivityRhoTPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_thermal_conductivity_rho_t_propagate_f32', 2, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function vaporizationEnthalpyPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_vaporization_enthalpy_propagate', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function vaporizationEnthalpyPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_vaporization_enthalpy_propagate_f32', 1, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function viscosityPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_viscosity_propagate', 2, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function viscosityPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_viscosity_propagate_f32', 2, 1,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function wetPropertiesPxPropagate(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_wet_properties_px_propagate', 2, 4,
            $value, $stdDev, $corr, $gradient);
    }

    /**
     * @param list<float> $value the inputs
     * @param list<float> $stdDev the standard deviation of each input
     * @param list<list<float>>|null $corr correlation matrix, null for identity
     */
    public static function wetPropertiesPxPropagateF32(array $value, array $stdDev,
        ?array $corr = null, bool $gradient = false): Propagation
    {
        return Native::propagate('rm_steam_wet_properties_px_propagate_f32', 2, 4,
            $value, $stdDev, $corr, $gradient);
    }
}
