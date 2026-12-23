import { load } from "../../wasm/js/steam.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (a: number, b: number) => number | number[][]): void;
  Error: new (code: string, message: string) => object;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const associations = {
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
