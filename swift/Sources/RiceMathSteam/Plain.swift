// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.

import CRiceMathSteam

extension Steam {
    public static func region1(_ p: Double, _ t: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region1(p, t, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func region1(_ p: Float, _ t: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region1_f32(p, t, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func region2(_ p: Double, _ t: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region2(p, t, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func region2(_ p: Float, _ t: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region2_f32(p, t, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func region3(_ rho: Double, _ t: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region3(rho, t, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func region3(_ rho: Float, _ t: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region3_f32(rho, t, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func region5(_ p: Double, _ t: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5(p, t, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func region5(_ p: Float, _ t: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5_f32(p, t, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func statePt(_ p: Double, _ t: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_pt(p, t, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func statePt(_ p: Float, _ t: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_pt_f32(p, t, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func saturatedLiquid(_ t: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_liquid(t, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func saturatedLiquid(_ t: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_liquid_f32(t, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func saturatedVapor(_ t: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_vapor(t, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func saturatedVapor(_ t: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_vapor_f32(t, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func saturationPressure(_ t: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_pressure(t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func saturationPressure(_ t: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_pressure_f32(t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func saturationTemperature(_ p: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_temperature(p, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func saturationTemperature(_ p: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_temperature_f32(p, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func b23Pressure(_ t: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_b23_pressure(t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func b23Pressure(_ t: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_b23_pressure_f32(t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func b23Temperature(_ p: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_b23_temperature(p, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func b23Temperature(_ p: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_b23_temperature_f32(p, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func surfaceTension(_ t: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_surface_tension(t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func surfaceTension(_ t: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_surface_tension_f32(t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func viscosity(_ rho: Double, _ t: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_viscosity(rho, t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func viscosity(_ rho: Float, _ t: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_viscosity_f32(rho, t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func thermalConductivityBackground(_ rho: Double, _ t: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_conductivity_background(rho, t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func thermalConductivityBackground(_ rho: Float, _ t: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_conductivity_background_f32(rho, t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func thermalConductivity(_ p: Double, _ t: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_conductivity(p, t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func thermalConductivity(_ p: Float, _ t: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_conductivity_f32(p, t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func thermalConductivityRhoT(_ rho: Double, _ t: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_conductivity_rho_t(rho, t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func thermalConductivityRhoT(_ rho: Float, _ t: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_conductivity_rho_t_f32(rho, t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func region2Metastable(_ p: Double, _ t: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region2_metastable(p, t, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func region2Metastable(_ p: Float, _ t: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region2_metastable_f32(p, t, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func dielectricConstant(_ t: Double, _ rho: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_dielectric_constant(t, rho, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func dielectricConstant(_ t: Float, _ rho: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_dielectric_constant_f32(t, rho, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func refractiveIndex(_ t: Double, _ rho: Double, _ wavelength: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_refractive_index(t, rho, wavelength, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func refractiveIndex(_ t: Float, _ rho: Float, _ wavelength: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_refractive_index_f32(t, rho, wavelength, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func regionOf(_ p: Double, _ t: Double) throws -> Region {
        var out: Int32 = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_region_of(p, t, &out, &detail)
        try check(status, detail)
        return try makeRegion(out)
    }

    public static func regionOf(_ p: Float, _ t: Float) throws -> Region {
        var out: Int32 = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_region_of_f32(p, t, &out, &detail)
        try check(status, detail)
        return try makeRegion(out)
    }

    public static func saturationPressureSlope(_ t: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_pressure_slope(t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func saturationPressureSlope(_ t: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_pressure_slope_f32(t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func saturationTemperatureSlope(_ p: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_temperature_slope(p, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func saturationTemperatureSlope(_ p: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturation_temperature_slope_f32(p, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func vaporizationEnthalpy(_ t: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_vaporization_enthalpy(t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func vaporizationEnthalpy(_ t: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_vaporization_enthalpy_f32(t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func region3Pt(_ p: Double, _ t: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region3_pt(p, t, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func region3Pt(_ p: Float, _ t: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region3_pt_f32(p, t, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func saturatedLiquidRegion3(_ t: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_liquid_region3(t, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func saturatedLiquidRegion3(_ t: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_liquid_region3_f32(t, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func saturatedVaporRegion3(_ t: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_vapor_region3(t, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func saturatedVaporRegion3(_ t: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_saturated_vapor_region3_f32(t, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func region5ThermalCoefficients(_ p: Double, _ t: Double) throws -> [Double] {
        var out: (Double, Double, Double) = (0, 0, 0)
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5_thermal_coefficients(p, t, &out, &detail)
        try check(status, detail)
        return [out.0, out.1, out.2]
    }

    public static func region5ThermalCoefficients(_ p: Float, _ t: Float) throws -> [Float] {
        var out: (Float, Float, Float) = (0, 0, 0)
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5_thermal_coefficients_f32(p, t, &out, &detail)
        try check(status, detail)
        return [out.0, out.1, out.2]
    }

    public static func region5Ph(_ p: Double, _ h: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5_ph(p, h, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func region5Ph(_ p: Float, _ h: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5_ph_f32(p, h, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func region5Ps(_ p: Double, _ s: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5_ps(p, s, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func region5Ps(_ p: Float, _ s: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_region5_ps_f32(p, s, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func statePh(_ p: Double, _ h: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_ph(p, h, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func statePh(_ p: Float, _ h: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_ph_f32(p, h, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func statePs(_ p: Double, _ s: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_ps(p, s, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func statePs(_ p: Float, _ s: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_ps_f32(p, s, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func thermalCoefficientsPt(_ p: Double, _ t: Double) throws -> [Double] {
        var out: (Double, Double, Double) = (0, 0, 0)
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_coefficients_pt(p, t, &out, &detail)
        try check(status, detail)
        return [out.0, out.1, out.2]
    }

    public static func thermalCoefficientsPt(_ p: Float, _ t: Float) throws -> [Float] {
        var out: (Float, Float, Float) = (0, 0, 0)
        var detail = rm_steam_error_detail()
        let status = rm_steam_thermal_coefficients_pt_f32(p, t, &out, &detail)
        try check(status, detail)
        return [out.0, out.1, out.2]
    }

    public static func qualityPh(_ p: Double, _ h: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_quality_ph(p, h, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func qualityPh(_ p: Float, _ h: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_quality_ph_f32(p, h, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func qualityPs(_ p: Double, _ s: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_quality_ps(p, s, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func qualityPs(_ p: Float, _ s: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_quality_ps_f32(p, s, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func wetPropertiesPx(_ p: Double, _ x: Double) throws -> [Double] {
        var out: (Double, Double, Double, Double) = (0, 0, 0, 0)
        var detail = rm_steam_error_detail()
        let status = rm_steam_wet_properties_px(p, x, &out, &detail)
        try check(status, detail)
        return [out.0, out.1, out.2, out.3]
    }

    public static func wetPropertiesPx(_ p: Float, _ x: Float) throws -> [Float] {
        var out: (Float, Float, Float, Float) = (0, 0, 0, 0)
        var detail = rm_steam_error_detail()
        let status = rm_steam_wet_properties_px_f32(p, x, &out, &detail)
        try check(status, detail)
        return [out.0, out.1, out.2, out.3]
    }

    public static func statePx(_ p: Double, _ x: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_px(p, x, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func statePx(_ p: Float, _ x: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_px_f32(p, x, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func stateTx(_ t: Double, _ x: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_tx(t, x, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func stateTx(_ t: Float, _ x: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_tx_f32(t, x, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func stateTv(_ t: Double, _ v: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_tv(t, v, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func stateTv(_ t: Float, _ v: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_tv_f32(t, v, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func stateTrho(_ t: Double, _ rho: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_trho(t, rho, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func stateTrho(_ t: Float, _ rho: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_trho_f32(t, rho, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func statePv(_ p: Double, _ v: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_pv(p, v, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func statePv(_ p: Float, _ v: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_pv_f32(p, v, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func stateHs(_ h: Double, _ s: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_hs(h, s, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func stateHs(_ h: Float, _ s: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_hs_f32(h, s, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func ionizationPkw(_ t: Double, _ rho: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_ionization_pkw(t, rho, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func ionizationPkw(_ t: Float, _ rho: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_ionization_pkw_f32(t, rho, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func ionizationPkwPt(_ p: Double, _ t: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_ionization_pkw_pt(p, t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func ionizationPkwPt(_ p: Float, _ t: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_ionization_pkw_pt_f32(p, t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func ionizationPkwSaturatedLiquid(_ t: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_ionization_pkw_saturated_liquid(t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func ionizationPkwSaturatedLiquid(_ t: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_ionization_pkw_saturated_liquid_f32(t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func neutralPh(_ p: Double, _ t: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_neutral_ph(p, t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func neutralPh(_ p: Float, _ t: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_neutral_ph_f32(p, t, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func property(_ output: Int32, _ input1: Int32, _ value1: Double, _ input2: Int32, _ value2: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_property(output, input1, value1, input2, value2, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func property(_ output: Int32, _ input1: Int32, _ value1: Float, _ input2: Int32, _ value2: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_steam_error_detail()
        let status = rm_steam_property_f32(output, input1, value1, input2, value2, &out, &detail)
        try check(status, detail)
        return out
    }

    public static func propertyText(_ output: String, _ input1: String, _ value1: Double, _ input2: String, _ value2: Double) throws -> Double {
        return try output.withCString { (c_output: UnsafePointer<CChar>) throws -> Double in
            return try input1.withCString { (c_input1: UnsafePointer<CChar>) throws -> Double in
                return try input2.withCString { (c_input2: UnsafePointer<CChar>) throws -> Double in
                    var out: Double = 0
                    var detail = rm_steam_error_detail()
                    let status = rm_steam_property_text(c_output, c_input1, value1, c_input2, value2, &out, &detail)
                    try check(status, detail)
                    return out
                }
            }
        }
    }

    public static func propertyText(_ output: String, _ input1: String, _ value1: Float, _ input2: String, _ value2: Float) throws -> Float {
        return try output.withCString { (c_output: UnsafePointer<CChar>) throws -> Float in
            return try input1.withCString { (c_input1: UnsafePointer<CChar>) throws -> Float in
                return try input2.withCString { (c_input2: UnsafePointer<CChar>) throws -> Float in
                    var out: Float = 0
                    var detail = rm_steam_error_detail()
                    let status = rm_steam_property_text_f32(c_output, c_input1, value1, c_input2, value2, &out, &detail)
                    try check(status, detail)
                    return out
                }
            }
        }
    }

    public static func pressuresTs(_ t: Double, _ s: Double) throws -> [Double] {
        var out: (Double, Double) = (0, 0)
        var detail = rm_steam_error_detail()
        let status = rm_steam_pressures_ts(t, s, &out, &detail)
        try check(status, detail)
        return [out.0, out.1]
    }

    public static func pressuresTs(_ t: Float, _ s: Float) throws -> [Float] {
        var out: (Float, Float) = (0, 0)
        var detail = rm_steam_error_detail()
        let status = rm_steam_pressures_ts_f32(t, s, &out, &detail)
        try check(status, detail)
        return [out.0, out.1]
    }

    public static func stateTs(_ t: Double, _ s: Double) throws -> State {
        var out: rm_steam_state = rm_steam_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_ts(t, s, &out, &detail)
        try check(status, detail)
        return State(out)
    }

    public static func stateTs(_ t: Float, _ s: Float) throws -> StateF32 {
        var out: rm_steam_state_f32 = rm_steam_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_state_ts_f32(t, s, &out, &detail)
        try check(status, detail)
        return StateF32(out)
    }

    public static func steamState(_ p: Double, _ t: Double) throws -> WholeState {
        var out: rm_steam_whole_state = rm_steam_whole_state()
        var detail = rm_steam_error_detail()
        let status = rm_steam_steam_state(p, t, &out, &detail)
        try check(status, detail)
        return try WholeState(out)
    }

    public static func steamState(_ p: Float, _ t: Float) throws -> WholeStateF32 {
        var out: rm_steam_whole_state_f32 = rm_steam_whole_state_f32()
        var detail = rm_steam_error_detail()
        let status = rm_steam_steam_state_f32(p, t, &out, &detail)
        try check(status, detail)
        return try WholeStateF32(out)
    }
}
