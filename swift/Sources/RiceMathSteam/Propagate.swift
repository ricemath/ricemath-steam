// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.

import CRiceMathSteam

private func propagators() -> [String: Propagator] {
    [
        "b23_pressure": Propagator(inputs: 1, outputs: 1, call: rm_steam_b23_pressure_propagate),
        "b23_pressure_f32": Propagator(inputs: 1, outputs: 1, call: rm_steam_b23_pressure_propagate_f32),
        "b23_temperature": Propagator(inputs: 1, outputs: 1, call: rm_steam_b23_temperature_propagate),
        "b23_temperature_f32": Propagator(inputs: 1, outputs: 1, call: rm_steam_b23_temperature_propagate_f32),
        "dielectric_constant": Propagator(inputs: 2, outputs: 1, call: rm_steam_dielectric_constant_propagate),
        "dielectric_constant_f32": Propagator(inputs: 2, outputs: 1, call: rm_steam_dielectric_constant_propagate_f32),
        "quality_ph": Propagator(inputs: 2, outputs: 1, call: rm_steam_quality_ph_propagate),
        "quality_ph_f32": Propagator(inputs: 2, outputs: 1, call: rm_steam_quality_ph_propagate_f32),
        "quality_ps": Propagator(inputs: 2, outputs: 1, call: rm_steam_quality_ps_propagate),
        "quality_ps_f32": Propagator(inputs: 2, outputs: 1, call: rm_steam_quality_ps_propagate_f32),
        "refractive_index": Propagator(inputs: 3, outputs: 1, call: rm_steam_refractive_index_propagate),
        "refractive_index_f32": Propagator(inputs: 3, outputs: 1, call: rm_steam_refractive_index_propagate_f32),
        "region1": Propagator(inputs: 2, outputs: 10, call: rm_steam_region1_propagate),
        "region1_f32": Propagator(inputs: 2, outputs: 10, call: rm_steam_region1_propagate_f32),
        "region2_metastable": Propagator(inputs: 2, outputs: 10, call: rm_steam_region2_metastable_propagate),
        "region2_metastable_f32": Propagator(inputs: 2, outputs: 10, call: rm_steam_region2_metastable_propagate_f32),
        "region2": Propagator(inputs: 2, outputs: 10, call: rm_steam_region2_propagate),
        "region2_f32": Propagator(inputs: 2, outputs: 10, call: rm_steam_region2_propagate_f32),
        "region3": Propagator(inputs: 2, outputs: 10, call: rm_steam_region3_propagate),
        "region3_f32": Propagator(inputs: 2, outputs: 10, call: rm_steam_region3_propagate_f32),
        "region3_pt": Propagator(inputs: 2, outputs: 10, call: rm_steam_region3_pt_propagate),
        "region3_pt_f32": Propagator(inputs: 2, outputs: 10, call: rm_steam_region3_pt_propagate_f32),
        "region5_ph": Propagator(inputs: 2, outputs: 10, call: rm_steam_region5_ph_propagate),
        "region5_ph_f32": Propagator(inputs: 2, outputs: 10, call: rm_steam_region5_ph_propagate_f32),
        "region5": Propagator(inputs: 2, outputs: 10, call: rm_steam_region5_propagate),
        "region5_f32": Propagator(inputs: 2, outputs: 10, call: rm_steam_region5_propagate_f32),
        "region5_ps": Propagator(inputs: 2, outputs: 10, call: rm_steam_region5_ps_propagate),
        "region5_ps_f32": Propagator(inputs: 2, outputs: 10, call: rm_steam_region5_ps_propagate_f32),
        "region5_thermal_coefficients": Propagator(inputs: 2, outputs: 3, call: rm_steam_region5_thermal_coefficients_propagate),
        "region5_thermal_coefficients_f32": Propagator(inputs: 2, outputs: 3, call: rm_steam_region5_thermal_coefficients_propagate_f32),
        "saturated_liquid": Propagator(inputs: 1, outputs: 10, call: rm_steam_saturated_liquid_propagate),
        "saturated_liquid_f32": Propagator(inputs: 1, outputs: 10, call: rm_steam_saturated_liquid_propagate_f32),
        "saturated_liquid_region3": Propagator(inputs: 1, outputs: 10, call: rm_steam_saturated_liquid_region3_propagate),
        "saturated_liquid_region3_f32": Propagator(inputs: 1, outputs: 10, call: rm_steam_saturated_liquid_region3_propagate_f32),
        "saturated_vapor": Propagator(inputs: 1, outputs: 10, call: rm_steam_saturated_vapor_propagate),
        "saturated_vapor_f32": Propagator(inputs: 1, outputs: 10, call: rm_steam_saturated_vapor_propagate_f32),
        "saturated_vapor_region3": Propagator(inputs: 1, outputs: 10, call: rm_steam_saturated_vapor_region3_propagate),
        "saturated_vapor_region3_f32": Propagator(inputs: 1, outputs: 10, call: rm_steam_saturated_vapor_region3_propagate_f32),
        "saturation_pressure": Propagator(inputs: 1, outputs: 1, call: rm_steam_saturation_pressure_propagate),
        "saturation_pressure_f32": Propagator(inputs: 1, outputs: 1, call: rm_steam_saturation_pressure_propagate_f32),
        "saturation_pressure_slope": Propagator(inputs: 1, outputs: 1, call: rm_steam_saturation_pressure_slope_propagate),
        "saturation_pressure_slope_f32": Propagator(inputs: 1, outputs: 1, call: rm_steam_saturation_pressure_slope_propagate_f32),
        "saturation_temperature": Propagator(inputs: 1, outputs: 1, call: rm_steam_saturation_temperature_propagate),
        "saturation_temperature_f32": Propagator(inputs: 1, outputs: 1, call: rm_steam_saturation_temperature_propagate_f32),
        "saturation_temperature_slope": Propagator(inputs: 1, outputs: 1, call: rm_steam_saturation_temperature_slope_propagate),
        "saturation_temperature_slope_f32": Propagator(inputs: 1, outputs: 1, call: rm_steam_saturation_temperature_slope_propagate_f32),
        "state_ph": Propagator(inputs: 2, outputs: 10, call: rm_steam_state_ph_propagate),
        "state_ph_f32": Propagator(inputs: 2, outputs: 10, call: rm_steam_state_ph_propagate_f32),
        "state_ps": Propagator(inputs: 2, outputs: 10, call: rm_steam_state_ps_propagate),
        "state_ps_f32": Propagator(inputs: 2, outputs: 10, call: rm_steam_state_ps_propagate_f32),
        "state_pt": Propagator(inputs: 2, outputs: 10, call: rm_steam_state_pt_propagate),
        "state_pt_f32": Propagator(inputs: 2, outputs: 10, call: rm_steam_state_pt_propagate_f32),
        "surface_tension": Propagator(inputs: 1, outputs: 1, call: rm_steam_surface_tension_propagate),
        "surface_tension_f32": Propagator(inputs: 1, outputs: 1, call: rm_steam_surface_tension_propagate_f32),
        "thermal_coefficients_pt": Propagator(inputs: 2, outputs: 3, call: rm_steam_thermal_coefficients_pt_propagate),
        "thermal_coefficients_pt_f32": Propagator(inputs: 2, outputs: 3, call: rm_steam_thermal_coefficients_pt_propagate_f32),
        "thermal_conductivity_background": Propagator(inputs: 2, outputs: 1, call: rm_steam_thermal_conductivity_background_propagate),
        "thermal_conductivity_background_f32": Propagator(inputs: 2, outputs: 1, call: rm_steam_thermal_conductivity_background_propagate_f32),
        "thermal_conductivity": Propagator(inputs: 2, outputs: 1, call: rm_steam_thermal_conductivity_propagate),
        "thermal_conductivity_f32": Propagator(inputs: 2, outputs: 1, call: rm_steam_thermal_conductivity_propagate_f32),
        "thermal_conductivity_rho_t": Propagator(inputs: 2, outputs: 1, call: rm_steam_thermal_conductivity_rho_t_propagate),
        "thermal_conductivity_rho_t_f32": Propagator(inputs: 2, outputs: 1, call: rm_steam_thermal_conductivity_rho_t_propagate_f32),
        "vaporization_enthalpy": Propagator(inputs: 1, outputs: 1, call: rm_steam_vaporization_enthalpy_propagate),
        "vaporization_enthalpy_f32": Propagator(inputs: 1, outputs: 1, call: rm_steam_vaporization_enthalpy_propagate_f32),
        "viscosity": Propagator(inputs: 2, outputs: 1, call: rm_steam_viscosity_propagate),
        "viscosity_f32": Propagator(inputs: 2, outputs: 1, call: rm_steam_viscosity_propagate_f32),
        "wet_properties_px": Propagator(inputs: 2, outputs: 4, call: rm_steam_wet_properties_px_propagate),
        "wet_properties_px_f32": Propagator(inputs: 2, outputs: 4, call: rm_steam_wet_properties_px_propagate_f32),
    ]
}

extension Steam {
    /// Propagate standard deviations through a function, and give the gradient.
    /// The name is the snake case name of the function, and ends with `_f32` for the
    /// `Float` form. Inputs and results are `Double` values in the order of the plain call.
    public static func propagate(
        _ name: String, values: [Double], stdDevs: [Double], correlation: [Double]? = nil
    ) throws -> Propagation {
        guard let propagator = propagators()[name] else {
            throw SteamError(kind: .invalidInput, field: "name",
                             reason: "unknown function", argumentPosition: nil)
        }
        return try runPropagator(propagator, values, stdDevs, correlation)
    }
}
