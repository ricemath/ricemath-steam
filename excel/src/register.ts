import { load } from "../../wasm/js/steam.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import * as functions_u from "./functions_u.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => number | number[][]): void;
  Error: new (code: string, message: string) => object;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const associations = {
  THERMAL_CONDUCTIVITY: functions.thermal_conductivity,
  FUNCTION_COUNT: functions.function_count,
  FUNCTION_ID: functions.function_id,
  FUNCTION_SHAPE: functions.function_shape,
  B23_PRESSURE: functions.b23_pressure,
  B23_TEMPERATURE: functions.b23_temperature,
  THERMAL_CONDUCTIVITY_BACKGROUND: functions.thermal_conductivity_background,
  REGION1: functions.region1,
  REGION2: functions.region2,
  SATURATION_PRESSURE: functions.saturation_pressure,
  SATURATION_PRESSURE_SLOPE: functions.saturation_pressure_slope,
  SATURATION_TEMPERATURE_SLOPE: functions.saturation_temperature_slope,
  VAPORIZATION_ENTHALPY: functions.vaporization_enthalpy,
  SATURATION_TEMPERATURE: functions.saturation_temperature,
  REGION3: functions.region3,
  REGION3_PT: functions.region3_pt,
  SATURATED_LIQUID_REGION3: functions.saturated_liquid_region3,
  SATURATED_VAPOR_REGION3: functions.saturated_vapor_region3,
  REGION5: functions.region5,
  REGION5_THERMAL_COEFFICIENTS: functions.region5_thermal_coefficients,
  REGION5_PH: functions.region5_ph,
  REGION5_PS: functions.region5_ps,
  REGION_OF: functions.region_of,
  STATE_PT: functions.state_pt,
  SATURATED_LIQUID: functions.saturated_liquid,
  SATURATED_VAPOR: functions.saturated_vapor,
  STATE_PH: functions.state_ph,
  STATE_PS: functions.state_ps,
  THERMAL_COEFFICIENTS_PT: functions.thermal_coefficients_pt,
  QUALITY_PH: functions.quality_ph,
  QUALITY_PS: functions.quality_ps,
  WET_PROPERTIES_PX: functions.wet_properties_px,
  SURFACE_TENSION: functions.surface_tension,
  VISCOSITY: functions.viscosity,
  DIELECTRIC_CONSTANT: functions.dielectric_constant,
  REFRACTIVE_INDEX: functions.refractive_index,
  REGION2_METASTABLE: functions.region2_metastable,
  THERMAL_CONDUCTIVITY_RHO_T: functions.thermal_conductivity_rho_t,
  STATE_PX: functions.state_px,
  STATE_TX: functions.state_tx,
  STATE_TS: functions.state_ts,
  STATE_TV: functions.state_tv,
  STATE_TRHO: functions.state_trho,
  STATE_PV: functions.state_pv,
  STATE_HS: functions.state_hs,
  PRESSURES_TS: functions.pressures_ts,
  IONIZATION_PKW: functions.ionization_pkw,
  IONIZATION_PKW_PT: functions.ionization_pkw_pt,
  IONIZATION_PKW_SATURATED_LIQUID: functions.ionization_pkw_saturated_liquid,
  NEUTRAL_PH: functions.neutral_ph,
  PROPERTY: functions.property,
  B23_PRESSURE_U: functions_u.b23_pressure_u,
  B23_TEMPERATURE_U: functions_u.b23_temperature_u,
  THERMAL_CONDUCTIVITY_BACKGROUND_U: functions_u.thermal_conductivity_background_u,
  REGION1_U: functions_u.region1_u,
  REGION2_U: functions_u.region2_u,
  SATURATION_PRESSURE_U: functions_u.saturation_pressure_u,
  SATURATION_PRESSURE_SLOPE_U: functions_u.saturation_pressure_slope_u,
  SATURATION_TEMPERATURE_SLOPE_U: functions_u.saturation_temperature_slope_u,
  VAPORIZATION_ENTHALPY_U: functions_u.vaporization_enthalpy_u,
  SATURATION_TEMPERATURE_U: functions_u.saturation_temperature_u,
  REGION3_U: functions_u.region3_u,
  REGION3_PT_U: functions_u.region3_pt_u,
  SATURATED_LIQUID_REGION3_U: functions_u.saturated_liquid_region3_u,
  SATURATED_VAPOR_REGION3_U: functions_u.saturated_vapor_region3_u,
  REGION5_U: functions_u.region5_u,
  REGION5_THERMAL_COEFFICIENTS_U: functions_u.region5_thermal_coefficients_u,
  REGION5_PH_U: functions_u.region5_ph_u,
  REGION5_PS_U: functions_u.region5_ps_u,
  STATE_PT_U: functions_u.state_pt_u,
  SATURATED_LIQUID_U: functions_u.saturated_liquid_u,
  SATURATED_VAPOR_U: functions_u.saturated_vapor_u,
  STATE_PH_U: functions_u.state_ph_u,
  STATE_PS_U: functions_u.state_ps_u,
  THERMAL_COEFFICIENTS_PT_U: functions_u.thermal_coefficients_pt_u,
  QUALITY_PH_U: functions_u.quality_ph_u,
  QUALITY_PS_U: functions_u.quality_ps_u,
  WET_PROPERTIES_PX_U: functions_u.wet_properties_px_u,
  SURFACE_TENSION_U: functions_u.surface_tension_u,
  VISCOSITY_U: functions_u.viscosity_u,
  DIELECTRIC_CONSTANT_U: functions_u.dielectric_constant_u,
  REFRACTIVE_INDEX_U: functions_u.refractive_index_u,
  REGION2_METASTABLE_U: functions_u.region2_metastable_u,
  THERMAL_CONDUCTIVITY_RHO_T_U: functions_u.thermal_conductivity_rho_t_u,
};

Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("steam.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Unable to load steam.wasm: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = CustomFunctions.ErrorCode;
  setErrorFactory((code, message): object => {
    const mapped = {
      "#NUM!": codes.invalidNumber,
      "#N/A": codes.notAvailable,
      "#VALUE!": codes.invalidValue,
    };
    return new CustomFunctions.Error(mapped[code], message);
  });
  for (const [id, fn] of Object.entries(associations)) CustomFunctions.associate(id, fn);
});
