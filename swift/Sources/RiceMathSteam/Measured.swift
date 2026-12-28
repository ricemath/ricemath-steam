// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.

import CRiceMathSteam

extension Steam {
    public static func region1(_ p: Measured, _ t: Measured) throws -> UncertainState {
        var out: rm_steam_state_measured = rm_steam_state_measured()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region1_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainState(out)
    }

    public static func region1(_ p: MeasuredF32, _ t: MeasuredF32) throws -> UncertainStateF32 {
        var out: rm_steam_state_measured_f32 = rm_steam_state_measured_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region1_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainStateF32(out)
    }

    public static func region2(_ p: Measured, _ t: Measured) throws -> UncertainState {
        var out: rm_steam_state_measured = rm_steam_state_measured()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region2_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainState(out)
    }

    public static func region2(_ p: MeasuredF32, _ t: MeasuredF32) throws -> UncertainStateF32 {
        var out: rm_steam_state_measured_f32 = rm_steam_state_measured_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region2_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainStateF32(out)
    }

    public static func region3(_ rho: Measured, _ t: Measured) throws -> UncertainState {
        var out: rm_steam_state_measured = rm_steam_state_measured()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region3_u(rm_measured(value: rho.value, std_dev: rho.stdDev), rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainState(out)
    }

    public static func region3(_ rho: MeasuredF32, _ t: MeasuredF32) throws -> UncertainStateF32 {
        var out: rm_steam_state_measured_f32 = rm_steam_state_measured_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region3_f32_u(rm_measured_f32(value: rho.value, std_dev: rho.stdDev), rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainStateF32(out)
    }

    public static func region5(_ p: Measured, _ t: Measured) throws -> UncertainState {
        var out: rm_steam_state_measured = rm_steam_state_measured()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainState(out)
    }

    public static func region5(_ p: MeasuredF32, _ t: MeasuredF32) throws -> UncertainStateF32 {
        var out: rm_steam_state_measured_f32 = rm_steam_state_measured_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainStateF32(out)
    }

    public static func statePt(_ p: Measured, _ t: Measured) throws -> UncertainState {
        var out: rm_steam_state_measured = rm_steam_state_measured()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_pt_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainState(out)
    }

    public static func statePt(_ p: MeasuredF32, _ t: MeasuredF32) throws -> UncertainStateF32 {
        var out: rm_steam_state_measured_f32 = rm_steam_state_measured_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_pt_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainStateF32(out)
    }

    public static func saturatedLiquid(_ t: Measured) throws -> UncertainState {
        var out: rm_steam_state_measured = rm_steam_state_measured()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_liquid_u(rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainState(out)
    }

    public static func saturatedLiquid(_ t: MeasuredF32) throws -> UncertainStateF32 {
        var out: rm_steam_state_measured_f32 = rm_steam_state_measured_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_liquid_f32_u(rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainStateF32(out)
    }

    public static func saturatedVapor(_ t: Measured) throws -> UncertainState {
        var out: rm_steam_state_measured = rm_steam_state_measured()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_vapor_u(rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainState(out)
    }

    public static func saturatedVapor(_ t: MeasuredF32) throws -> UncertainStateF32 {
        var out: rm_steam_state_measured_f32 = rm_steam_state_measured_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_vapor_f32_u(rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainStateF32(out)
    }

    public static func saturationPressure(_ t: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_pressure_u(rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func saturationPressure(_ t: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_pressure_f32_u(rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func saturationTemperature(_ p: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_temperature_u(rm_measured(value: p.value, std_dev: p.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func saturationTemperature(_ p: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_temperature_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func b23Pressure(_ t: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_b23_pressure_u(rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func b23Pressure(_ t: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_b23_pressure_f32_u(rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func b23Temperature(_ p: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_b23_temperature_u(rm_measured(value: p.value, std_dev: p.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func b23Temperature(_ p: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_b23_temperature_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func surfaceTension(_ t: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_surface_tension_u(rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func surfaceTension(_ t: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_surface_tension_f32_u(rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func viscosity(_ rho: Measured, _ t: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_viscosity_u(rm_measured(value: rho.value, std_dev: rho.stdDev), rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func viscosity(_ rho: MeasuredF32, _ t: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_viscosity_f32_u(rm_measured_f32(value: rho.value, std_dev: rho.stdDev), rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func thermalConductivityBackground(_ rho: Measured, _ t: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_conductivity_background_u(rm_measured(value: rho.value, std_dev: rho.stdDev), rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func thermalConductivityBackground(_ rho: MeasuredF32, _ t: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_conductivity_background_f32_u(rm_measured_f32(value: rho.value, std_dev: rho.stdDev), rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func thermalConductivity(_ p: Measured, _ t: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_conductivity_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func thermalConductivity(_ p: MeasuredF32, _ t: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_conductivity_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func thermalConductivityRhoT(_ rho: Measured, _ t: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_conductivity_rho_t_u(rm_measured(value: rho.value, std_dev: rho.stdDev), rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func thermalConductivityRhoT(_ rho: MeasuredF32, _ t: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_conductivity_rho_t_f32_u(rm_measured_f32(value: rho.value, std_dev: rho.stdDev), rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func region2Metastable(_ p: Measured, _ t: Measured) throws -> UncertainState {
        var out: rm_steam_state_measured = rm_steam_state_measured()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region2_metastable_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainState(out)
    }

    public static func region2Metastable(_ p: MeasuredF32, _ t: MeasuredF32) throws -> UncertainStateF32 {
        var out: rm_steam_state_measured_f32 = rm_steam_state_measured_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region2_metastable_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainStateF32(out)
    }

    public static func dielectricConstant(_ t: Measured, _ rho: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_dielectric_constant_u(rm_measured(value: t.value, std_dev: t.stdDev), rm_measured(value: rho.value, std_dev: rho.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func dielectricConstant(_ t: MeasuredF32, _ rho: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_dielectric_constant_f32_u(rm_measured_f32(value: t.value, std_dev: t.stdDev), rm_measured_f32(value: rho.value, std_dev: rho.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func refractiveIndex(_ t: Measured, _ rho: Measured, _ wavelength: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_refractive_index_u(rm_measured(value: t.value, std_dev: t.stdDev), rm_measured(value: rho.value, std_dev: rho.stdDev), rm_measured(value: wavelength.value, std_dev: wavelength.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func refractiveIndex(_ t: MeasuredF32, _ rho: MeasuredF32, _ wavelength: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_refractive_index_f32_u(rm_measured_f32(value: t.value, std_dev: t.stdDev), rm_measured_f32(value: rho.value, std_dev: rho.stdDev), rm_measured_f32(value: wavelength.value, std_dev: wavelength.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func saturationPressureSlope(_ t: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_pressure_slope_u(rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func saturationPressureSlope(_ t: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_pressure_slope_f32_u(rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func saturationTemperatureSlope(_ p: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_temperature_slope_u(rm_measured(value: p.value, std_dev: p.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func saturationTemperatureSlope(_ p: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_temperature_slope_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func vaporizationEnthalpy(_ t: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_vaporization_enthalpy_u(rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func vaporizationEnthalpy(_ t: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_vaporization_enthalpy_f32_u(rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func region3Pt(_ p: Measured, _ t: Measured) throws -> UncertainState {
        var out: rm_steam_state_measured = rm_steam_state_measured()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region3_pt_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainState(out)
    }

    public static func region3Pt(_ p: MeasuredF32, _ t: MeasuredF32) throws -> UncertainStateF32 {
        var out: rm_steam_state_measured_f32 = rm_steam_state_measured_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region3_pt_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainStateF32(out)
    }

    public static func saturatedLiquidRegion3(_ t: Measured) throws -> UncertainState {
        var out: rm_steam_state_measured = rm_steam_state_measured()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_liquid_region3_u(rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainState(out)
    }

    public static func saturatedLiquidRegion3(_ t: MeasuredF32) throws -> UncertainStateF32 {
        var out: rm_steam_state_measured_f32 = rm_steam_state_measured_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_liquid_region3_f32_u(rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainStateF32(out)
    }

    public static func saturatedVaporRegion3(_ t: Measured) throws -> UncertainState {
        var out: rm_steam_state_measured = rm_steam_state_measured()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_vapor_region3_u(rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainState(out)
    }

    public static func saturatedVaporRegion3(_ t: MeasuredF32) throws -> UncertainStateF32 {
        var out: rm_steam_state_measured_f32 = rm_steam_state_measured_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_vapor_region3_f32_u(rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainStateF32(out)
    }

    public static func region5ThermalCoefficients(_ p: Measured, _ t: Measured) throws -> [MeasuredResult] {
        var out: (rm_measured_out, rm_measured_out, rm_measured_out) = (rm_measured_out(), rm_measured_out(), rm_measured_out())
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5_thermal_coefficients_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return [MeasuredResult(out.0), MeasuredResult(out.1), MeasuredResult(out.2)]
    }

    public static func region5ThermalCoefficients(_ p: MeasuredF32, _ t: MeasuredF32) throws -> [MeasuredResultF32] {
        var out: (rm_measured_out_f32, rm_measured_out_f32, rm_measured_out_f32) = (rm_measured_out_f32(), rm_measured_out_f32(), rm_measured_out_f32())
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5_thermal_coefficients_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return [MeasuredResultF32(out.0), MeasuredResultF32(out.1), MeasuredResultF32(out.2)]
    }

    public static func region5Ph(_ p: Measured, _ h: Measured) throws -> UncertainState {
        var out: rm_steam_state_measured = rm_steam_state_measured()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5_ph_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: h.value, std_dev: h.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainState(out)
    }

    public static func region5Ph(_ p: MeasuredF32, _ h: MeasuredF32) throws -> UncertainStateF32 {
        var out: rm_steam_state_measured_f32 = rm_steam_state_measured_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5_ph_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: h.value, std_dev: h.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainStateF32(out)
    }

    public static func region5Ps(_ p: Measured, _ s: Measured) throws -> UncertainState {
        var out: rm_steam_state_measured = rm_steam_state_measured()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5_ps_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: s.value, std_dev: s.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainState(out)
    }

    public static func region5Ps(_ p: MeasuredF32, _ s: MeasuredF32) throws -> UncertainStateF32 {
        var out: rm_steam_state_measured_f32 = rm_steam_state_measured_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5_ps_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: s.value, std_dev: s.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainStateF32(out)
    }

    public static func statePh(_ p: Measured, _ h: Measured) throws -> UncertainState {
        var out: rm_steam_state_measured = rm_steam_state_measured()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_ph_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: h.value, std_dev: h.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainState(out)
    }

    public static func statePh(_ p: MeasuredF32, _ h: MeasuredF32) throws -> UncertainStateF32 {
        var out: rm_steam_state_measured_f32 = rm_steam_state_measured_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_ph_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: h.value, std_dev: h.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainStateF32(out)
    }

    public static func statePs(_ p: Measured, _ s: Measured) throws -> UncertainState {
        var out: rm_steam_state_measured = rm_steam_state_measured()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_ps_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: s.value, std_dev: s.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainState(out)
    }

    public static func statePs(_ p: MeasuredF32, _ s: MeasuredF32) throws -> UncertainStateF32 {
        var out: rm_steam_state_measured_f32 = rm_steam_state_measured_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_ps_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: s.value, std_dev: s.stdDev), &out, &detail)
        try check(status, detail)
        return UncertainStateF32(out)
    }

    public static func thermalCoefficientsPt(_ p: Measured, _ t: Measured) throws -> [MeasuredResult] {
        var out: (rm_measured_out, rm_measured_out, rm_measured_out) = (rm_measured_out(), rm_measured_out(), rm_measured_out())
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_coefficients_pt_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return [MeasuredResult(out.0), MeasuredResult(out.1), MeasuredResult(out.2)]
    }

    public static func thermalCoefficientsPt(_ p: MeasuredF32, _ t: MeasuredF32) throws -> [MeasuredResultF32] {
        var out: (rm_measured_out_f32, rm_measured_out_f32, rm_measured_out_f32) = (rm_measured_out_f32(), rm_measured_out_f32(), rm_measured_out_f32())
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_coefficients_pt_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: t.value, std_dev: t.stdDev), &out, &detail)
        try check(status, detail)
        return [MeasuredResultF32(out.0), MeasuredResultF32(out.1), MeasuredResultF32(out.2)]
    }

    public static func qualityPh(_ p: Measured, _ h: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_quality_ph_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: h.value, std_dev: h.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func qualityPh(_ p: MeasuredF32, _ h: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_quality_ph_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: h.value, std_dev: h.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func qualityPs(_ p: Measured, _ s: Measured) throws -> MeasuredResult {
        var out: rm_measured_out = rm_measured_out()
        var detail = rm_steam_error_detail()
        let status = rm_steam_quality_ps_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: s.value, std_dev: s.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResult(out)
    }

    public static func qualityPs(_ p: MeasuredF32, _ s: MeasuredF32) throws -> MeasuredResultF32 {
        var out: rm_measured_out_f32 = rm_measured_out_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_quality_ps_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: s.value, std_dev: s.stdDev), &out, &detail)
        try check(status, detail)
        return MeasuredResultF32(out)
    }

    public static func wetPropertiesPx(_ p: Measured, _ x: Measured) throws -> [MeasuredResult] {
        var out: (rm_measured_out, rm_measured_out, rm_measured_out, rm_measured_out) = (rm_measured_out(), rm_measured_out(), rm_measured_out(), rm_measured_out())
        var detail = rm_steam_error_detail()
        let status = rm_steam_wet_properties_px_u(rm_measured(value: p.value, std_dev: p.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &out, &detail)
        try check(status, detail)
        return [MeasuredResult(out.0), MeasuredResult(out.1), MeasuredResult(out.2), MeasuredResult(out.3)]
    }

    public static func wetPropertiesPx(_ p: MeasuredF32, _ x: MeasuredF32) throws -> [MeasuredResultF32] {
        var out: (rm_measured_out_f32, rm_measured_out_f32, rm_measured_out_f32, rm_measured_out_f32) = (rm_measured_out_f32(), rm_measured_out_f32(), rm_measured_out_f32(), rm_measured_out_f32())
        var detail = rm_steam_error_detail()
        let status = rm_steam_wet_properties_px_f32_u(rm_measured_f32(value: p.value, std_dev: p.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &out, &detail)
        try check(status, detail)
        return [MeasuredResultF32(out.0), MeasuredResultF32(out.1), MeasuredResultF32(out.2), MeasuredResultF32(out.3)]
    }
}
