import { call, engine, unavailable } from "./engine.ts";
import type { State, UncertainNotes, UncertainOutput } from "../../wasm/js/steam.js";

type Out = UncertainOutput | null;
const VALUE_NAMES = ["value"] as const;
const STATE_NAMES = [
  "p",
  "t",
  "rho",
  "v",
  "u",
  "h",
  "s",
  "cp",
  "cv",
  "w",
] as const satisfies readonly (keyof State)[];
const COEFFICIENT_NAMES = ["alpha", "kappa", "mu"] as const;
const WET_NAMES = ["v", "u", "h", "s"] as const;

/** An empty cell is exact: a standard deviation that is not a number counts as 0. */
function sd(x: number | null | undefined): number {
  return typeof x === "number" ? x : 0;
}

/** One row for each output: value, std_dev, note. An unavailable output has #N/A and its reason. */
function rows(
  names: readonly string[],
  outputs: readonly Out[],
  notes: UncertainNotes,
): number[][] {
  const cells: unknown[][] = names.map((name, k): unknown[] => {
    const o = outputs[k];
    if (!o) {
      const reason = notes.unavailable[name] ?? "unavailable";
      return [unavailable(reason), unavailable(reason), reason];
    }
    const note = notes.warnings
      .filter((w): boolean => w.outputs.includes(name))
      .map((w): string => `near_limit: ${w.input} is within 2 standard deviations of its limit`)
      .join("; ");
    return [o.value, o.stdDev, note];
  });
  return cells as number[][];
}

/** Uncertain form of B23_PRESSURE: Pressure on the boundary between regions 2 and 3. One row for each output: value, std_dev, note.
 * @customfunction B23_PRESSURE_U
 * @param t Temperature in K, 623.15 <= t <= 863.15.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function b23_pressure_u(t: number, t_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.b23Pressure({ value: t, stdDev: sd(t_std_dev) });
    return rows(VALUE_NAMES, [r], r);
  });
}

/** Uncertain form of B23_TEMPERATURE: Temperature on the boundary between regions 2 and 3. One row for each output: value, std_dev, note.
 * @customfunction B23_TEMPERATURE_U
 * @param p Pressure in MPa, 16.5291643 <= p <= 100.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function b23_temperature_u(p: number, p_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.b23Temperature({ value: p, stdDev: sd(p_std_dev) });
    return rows(VALUE_NAMES, [r], r);
  });
}

/** Uncertain form of THERMAL_CONDUCTIVITY_BACKGROUND: Thermal conductivity without the critical enhancement. One row for each output: value, std_dev, note.
 * @customfunction THERMAL_CONDUCTIVITY_BACKGROUND_U
 * @param rho Finite density in kg/m^3, rho >= 0.
 * @param t Temperature in K, 273.15 <= t <= 1173.15.
 * @param rho_std_dev Standard deviation of rho, in the unit of rho; an empty cell counts as 0.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function thermal_conductivity_background_u(
  rho: number,
  t: number,
  rho_std_dev: number,
  t_std_dev: number,
): number[][] {
  return call(() => {
    const r = engine().f64.thermalConductivityBackground(
      { value: rho, stdDev: sd(rho_std_dev) },
      { value: t, stdDev: sd(t_std_dev) },
    );
    return rows(VALUE_NAMES, [r], r);
  });
}

/** Uncertain form of REGION1: Liquid water state in region 1; the saturation side is not checked. One row for each output: value, std_dev, note.
 * @customfunction REGION1_U
 * @param p Pressure in MPa, 0 < p <= 100.
 * @param t Temperature in K, 273.15 <= t <= 623.15.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function region1_u(p: number, t: number, p_std_dev: number, t_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.region1(
      { value: p, stdDev: sd(p_std_dev) },
      { value: t, stdDev: sd(t_std_dev) },
    );
    return rows(
      STATE_NAMES,
      STATE_NAMES.map((k): Out => r[k]),
      r,
    );
  });
}

/** Uncertain form of REGION2: Vapor state in region 2; saturation and B23 sides are not checked. One row for each output: value, std_dev, note.
 * @customfunction REGION2_U
 * @param p Pressure in MPa, 0 < p <= 100.
 * @param t Temperature in K, 273.15 <= t <= 1073.15.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function region2_u(p: number, t: number, p_std_dev: number, t_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.region2(
      { value: p, stdDev: sd(p_std_dev) },
      { value: t, stdDev: sd(t_std_dev) },
    );
    return rows(
      STATE_NAMES,
      STATE_NAMES.map((k): Out => r[k]),
      r,
    );
  });
}

/** Uncertain form of SATURATION_PRESSURE: Pressure on the saturation line. One row for each output: value, std_dev, note.
 * @customfunction SATURATION_PRESSURE_U
 * @param t Temperature in K, 273.15 <= t <= 647.096.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function saturation_pressure_u(t: number, t_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.saturationPressure({ value: t, stdDev: sd(t_std_dev) });
    return rows(VALUE_NAMES, [r], r);
  });
}

/** Uncertain form of SATURATION_PRESSURE_SLOPE: Pressure derivative along the saturation line. One row for each output: value, std_dev, note.
 * @customfunction SATURATION_PRESSURE_SLOPE_U
 * @param t Temperature in K, 273.15 <= t <= 647.096.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function saturation_pressure_slope_u(t: number, t_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.saturationPressureSlope({ value: t, stdDev: sd(t_std_dev) });
    return rows(VALUE_NAMES, [r], r);
  });
}

/** Uncertain form of SATURATION_TEMPERATURE_SLOPE: Temperature derivative along the saturation line. One row for each output: value, std_dev, note.
 * @customfunction SATURATION_TEMPERATURE_SLOPE_U
 * @param p Pressure in MPa, 0.000611212 <= p <= 22.064.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function saturation_temperature_slope_u(p: number, p_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.saturationTemperatureSlope({ value: p, stdDev: sd(p_std_dev) });
    return rows(VALUE_NAMES, [r], r);
  });
}

/** Uncertain form of VAPORIZATION_ENTHALPY: Vapor enthalpy minus liquid enthalpy at saturation. One row for each output: value, std_dev, note.
 * @customfunction VAPORIZATION_ENTHALPY_U
 * @param t Temperature in K, 273.15 <= t <= 623.15.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function vaporization_enthalpy_u(t: number, t_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.vaporizationEnthalpy({ value: t, stdDev: sd(t_std_dev) });
    return rows(VALUE_NAMES, [r], r);
  });
}

/** Uncertain form of SATURATION_TEMPERATURE: Temperature on the saturation line. One row for each output: value, std_dev, note.
 * @customfunction SATURATION_TEMPERATURE_U
 * @param p Pressure in MPa, 0.000611212 <= p <= 22.064.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function saturation_temperature_u(p: number, p_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.saturationTemperature({ value: p, stdDev: sd(p_std_dev) });
    return rows(VALUE_NAMES, [r], r);
  });
}

/** Uncertain form of REGION3: Region 3 state from density; phase boundaries are not checked. One row for each output: value, std_dev, note.
 * @customfunction REGION3_U
 * @param rho Finite density in kg/m^3, rho > 0.
 * @param t Temperature in K, 623.15 <= t <= 863.15.
 * @param rho_std_dev Standard deviation of rho, in the unit of rho; an empty cell counts as 0.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function region3_u(
  rho: number,
  t: number,
  rho_std_dev: number,
  t_std_dev: number,
): number[][] {
  return call(() => {
    const r = engine().f64.region3(
      { value: rho, stdDev: sd(rho_std_dev) },
      { value: t, stdDev: sd(t_std_dev) },
    );
    return rows(
      STATE_NAMES,
      STATE_NAMES.map((k): Out => r[k]),
      r,
    );
  });
}

/** Uncertain form of REGION3_PT: Supercritical region 3 state from pressure and temperature. One row for each output: value, std_dev, note.
 * @customfunction REGION3_PT_U
 * @param p Pressure in MPa, 0 < p <= 100 and p >= B23(t).
 * @param t Temperature in K, 647.096 <= t <= 863.15.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function region3_pt_u(
  p: number,
  t: number,
  p_std_dev: number,
  t_std_dev: number,
): number[][] {
  return call(() => {
    const r = engine().f64.region3Pt(
      { value: p, stdDev: sd(p_std_dev) },
      { value: t, stdDev: sd(t_std_dev) },
    );
    return rows(
      STATE_NAMES,
      STATE_NAMES.map((k): Out => r[k]),
      r,
    );
  });
}

/** Uncertain form of SATURATED_LIQUID_REGION3: Saturated liquid from the region 3 density root. One row for each output: value, std_dev, note.
 * @customfunction SATURATED_LIQUID_REGION3_U
 * @param t Temperature in K, 623.15 <= t <= 647.0.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function saturated_liquid_region3_u(t: number, t_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.saturatedLiquidRegion3({ value: t, stdDev: sd(t_std_dev) });
    return rows(
      STATE_NAMES,
      STATE_NAMES.map((k): Out => r[k]),
      r,
    );
  });
}

/** Uncertain form of SATURATED_VAPOR_REGION3: Saturated vapor from the region 3 density root. One row for each output: value, std_dev, note.
 * @customfunction SATURATED_VAPOR_REGION3_U
 * @param t Temperature in K, 623.15 <= t <= 647.0.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function saturated_vapor_region3_u(t: number, t_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.saturatedVaporRegion3({ value: t, stdDev: sd(t_std_dev) });
    return rows(
      STATE_NAMES,
      STATE_NAMES.map((k): Out => r[k]),
      r,
    );
  });
}

/** Uncertain form of REGION5: Hot steam state in region 5. One row for each output: value, std_dev, note.
 * @customfunction REGION5_U
 * @param p Pressure in MPa, 0 < p <= 50.
 * @param t Temperature in K, 1073.15 <= t <= 2273.15.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function region5_u(p: number, t: number, p_std_dev: number, t_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.region5(
      { value: p, stdDev: sd(p_std_dev) },
      { value: t, stdDev: sd(t_std_dev) },
    );
    return rows(
      STATE_NAMES,
      STATE_NAMES.map((k): Out => r[k]),
      r,
    );
  });
}

/** Uncertain form of REGION5_THERMAL_COEFFICIENTS: Thermal coefficients in region 5. One row for each output: value, std_dev, note.
 * @customfunction REGION5_THERMAL_COEFFICIENTS_U
 * @param p Pressure in MPa, 0 < p <= 50.
 * @param t Temperature in K, 1073.15 <= t <= 2273.15.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function region5_thermal_coefficients_u(
  p: number,
  t: number,
  p_std_dev: number,
  t_std_dev: number,
): number[][] {
  return call(() => {
    const r = engine().f64.region5ThermalCoefficients(
      { value: p, stdDev: sd(p_std_dev) },
      { value: t, stdDev: sd(t_std_dev) },
    );
    return rows(COEFFICIENT_NAMES, Array.from(r), r);
  });
}

/** Uncertain form of REGION5_PH: Region 5 state from pressure and enthalpy. One row for each output: value, std_dev, note.
 * @customfunction REGION5_PH_U
 * @param p Pressure in MPa, 0 < p <= 50.
 * @param h Finite enthalpy in kJ/kg, between region5(p, 1073.15) and region5(p, 2273.15).
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @param h_std_dev Standard deviation of h, in the unit of h; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function region5_ph_u(
  p: number,
  h: number,
  p_std_dev: number,
  h_std_dev: number,
): number[][] {
  return call(() => {
    const r = engine().f64.region5Ph(
      { value: p, stdDev: sd(p_std_dev) },
      { value: h, stdDev: sd(h_std_dev) },
    );
    return rows(
      STATE_NAMES,
      STATE_NAMES.map((k): Out => r[k]),
      r,
    );
  });
}

/** Uncertain form of REGION5_PS: Region 5 state from pressure and entropy. One row for each output: value, std_dev, note.
 * @customfunction REGION5_PS_U
 * @param p Pressure in MPa, 0 < p <= 50.
 * @param s Finite entropy in kJ/(kg K), between region5(p, 1073.15) and region5(p, 2273.15).
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @param s_std_dev Standard deviation of s, in the unit of s; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function region5_ps_u(
  p: number,
  s: number,
  p_std_dev: number,
  s_std_dev: number,
): number[][] {
  return call(() => {
    const r = engine().f64.region5Ps(
      { value: p, stdDev: sd(p_std_dev) },
      { value: s, stdDev: sd(s_std_dev) },
    );
    return rows(
      STATE_NAMES,
      STATE_NAMES.map((k): Out => r[k]),
      r,
    );
  });
}

/** Uncertain form of STATE_PT: State from pressure and temperature, excluding region 3. One row for each output: value, std_dev, note.
 * @customfunction STATE_PT_U
 * @param p Pressure in MPa, 0 < p <= 100; p <= 50 when t > 1073.15.
 * @param t Temperature in K, 273.15 <= t <= 2273.15.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function state_pt_u(p: number, t: number, p_std_dev: number, t_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.statePt(
      { value: p, stdDev: sd(p_std_dev) },
      { value: t, stdDev: sd(t_std_dev) },
    );
    return rows(
      STATE_NAMES,
      STATE_NAMES.map((k): Out => r[k]),
      r,
    );
  });
}

/** Uncertain form of SATURATED_LIQUID: Liquid state on the saturation line. One row for each output: value, std_dev, note.
 * @customfunction SATURATED_LIQUID_U
 * @param t Temperature in K, 273.15 <= t <= 623.15.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function saturated_liquid_u(t: number, t_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.saturatedLiquid({ value: t, stdDev: sd(t_std_dev) });
    return rows(
      STATE_NAMES,
      STATE_NAMES.map((k): Out => r[k]),
      r,
    );
  });
}

/** Uncertain form of SATURATED_VAPOR: Vapor state on the saturation line. One row for each output: value, std_dev, note.
 * @customfunction SATURATED_VAPOR_U
 * @param t Temperature in K, 273.15 <= t <= 623.15.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function saturated_vapor_u(t: number, t_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.saturatedVapor({ value: t, stdDev: sd(t_std_dev) });
    return rows(
      STATE_NAMES,
      STATE_NAMES.map((k): Out => r[k]),
      r,
    );
  });
}

/** Uncertain form of STATE_PH: State from pressure and enthalpy in regions 1 and 2. One row for each output: value, std_dev, note.
 * @customfunction STATE_PH_U
 * @param p Pressure in MPa, 0 < p <= 100.
 * @param h Finite enthalpy in kJ/kg, within regions 1 or 2 at 273.15 <= t <= 1073.15 K.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @param h_std_dev Standard deviation of h, in the unit of h; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function state_ph_u(p: number, h: number, p_std_dev: number, h_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.statePh(
      { value: p, stdDev: sd(p_std_dev) },
      { value: h, stdDev: sd(h_std_dev) },
    );
    return rows(
      STATE_NAMES,
      STATE_NAMES.map((k): Out => r[k]),
      r,
    );
  });
}

/** Uncertain form of STATE_PS: State from pressure and entropy in regions 1 and 2. One row for each output: value, std_dev, note.
 * @customfunction STATE_PS_U
 * @param p Pressure in MPa, 0 < p <= 100.
 * @param s Finite entropy in kJ/(kg K), within regions 1 or 2 at 273.15 <= t <= 1073.15 K.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @param s_std_dev Standard deviation of s, in the unit of s; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function state_ps_u(p: number, s: number, p_std_dev: number, s_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.statePs(
      { value: p, stdDev: sd(p_std_dev) },
      { value: s, stdDev: sd(s_std_dev) },
    );
    return rows(
      STATE_NAMES,
      STATE_NAMES.map((k): Out => r[k]),
      r,
    );
  });
}

/** Uncertain form of THERMAL_COEFFICIENTS_PT: Thermal coefficients in regions 1 and 2. One row for each output: value, std_dev, note.
 * @customfunction THERMAL_COEFFICIENTS_PT_U
 * @param p Pressure in MPa, 0 < p <= 100.
 * @param t Temperature in K, 273.15 <= t <= 1073.15; regions 1 and 2 only.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function thermal_coefficients_pt_u(
  p: number,
  t: number,
  p_std_dev: number,
  t_std_dev: number,
): number[][] {
  return call(() => {
    const r = engine().f64.thermalCoefficientsPt(
      { value: p, stdDev: sd(p_std_dev) },
      { value: t, stdDev: sd(t_std_dev) },
    );
    return rows(COEFFICIENT_NAMES, Array.from(r), r);
  });
}

/** Uncertain form of QUALITY_PH: Vapor mass fraction from pressure and enthalpy. One row for each output: value, std_dev, note.
 * @customfunction QUALITY_PH_U
 * @param p Pressure in MPa, saturation at 273.15 K through 623.15 K.
 * @param h Finite enthalpy in kJ/kg, between saturated liquid and vapor values.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @param h_std_dev Standard deviation of h, in the unit of h; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function quality_ph_u(
  p: number,
  h: number,
  p_std_dev: number,
  h_std_dev: number,
): number[][] {
  return call(() => {
    const r = engine().f64.qualityPh(
      { value: p, stdDev: sd(p_std_dev) },
      { value: h, stdDev: sd(h_std_dev) },
    );
    return rows(VALUE_NAMES, [r], r);
  });
}

/** Uncertain form of QUALITY_PS: Vapor mass fraction from pressure and entropy. One row for each output: value, std_dev, note.
 * @customfunction QUALITY_PS_U
 * @param p Pressure in MPa, saturation at 273.15 K through 623.15 K.
 * @param s Finite entropy in kJ/(kg K), between saturated liquid and vapor values.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @param s_std_dev Standard deviation of s, in the unit of s; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function quality_ps_u(
  p: number,
  s: number,
  p_std_dev: number,
  s_std_dev: number,
): number[][] {
  return call(() => {
    const r = engine().f64.qualityPs(
      { value: p, stdDev: sd(p_std_dev) },
      { value: s, stdDev: sd(s_std_dev) },
    );
    return rows(VALUE_NAMES, [r], r);
  });
}

/** Uncertain form of WET_PROPERTIES_PX: Mixture properties from pressure and vapor mass fraction. One row for each output: value, std_dev, note.
 * @customfunction WET_PROPERTIES_PX_U
 * @param p Pressure in MPa, saturation at 273.15 K through 623.15 K.
 * @param x Dimensionless vapor mass fraction, 0 <= x <= 1.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @param x_std_dev Standard deviation of x, in the unit of x; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function wet_properties_px_u(
  p: number,
  x: number,
  p_std_dev: number,
  x_std_dev: number,
): number[][] {
  return call(() => {
    const r = engine().f64.wetPropertiesPx(
      { value: p, stdDev: sd(p_std_dev) },
      { value: x, stdDev: sd(x_std_dev) },
    );
    return rows(WET_NAMES, Array.from(r), r);
  });
}

/** Uncertain form of SURFACE_TENSION: Surface tension of water against its vapor. One row for each output: value, std_dev, note.
 * @customfunction SURFACE_TENSION_U
 * @param t Temperature in K, 273.15 <= t <= 647.096.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function surface_tension_u(t: number, t_std_dev: number): number[][] {
  return call(() => {
    const r = engine().f64.surfaceTension({ value: t, stdDev: sd(t_std_dev) });
    return rows(VALUE_NAMES, [r], r);
  });
}

/** Uncertain form of VISCOSITY: Industrial viscosity of water and steam. One row for each output: value, std_dev, note.
 * @customfunction VISCOSITY_U
 * @param rho Finite density in kg/m^3, rho >= 0.
 * @param t Temperature in K, 273.15 <= t <= 1173.15.
 * @param rho_std_dev Standard deviation of rho, in the unit of rho; an empty cell counts as 0.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function viscosity_u(
  rho: number,
  t: number,
  rho_std_dev: number,
  t_std_dev: number,
): number[][] {
  return call(() => {
    const r = engine().f64.viscosity(
      { value: rho, stdDev: sd(rho_std_dev) },
      { value: t, stdDev: sd(t_std_dev) },
    );
    return rows(VALUE_NAMES, [r], r);
  });
}

/** Uncertain form of DIELECTRIC_CONSTANT: Static dielectric constant of water (IAPWS R8-97). One row for each output: value, std_dev, note.
 * @customfunction DIELECTRIC_CONSTANT_U
 * @param t Temperature in K.
 * @param rho Density in kg/m^3.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @param rho_std_dev Standard deviation of rho, in the unit of rho; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function dielectric_constant_u(
  t: number,
  rho: number,
  t_std_dev: number,
  rho_std_dev: number,
): number[][] {
  return call(() => {
    const r = engine().f64.dielectricConstant(
      { value: t, stdDev: sd(t_std_dev) },
      { value: rho, stdDev: sd(rho_std_dev) },
    );
    return rows(VALUE_NAMES, [r], r);
  });
}

/** Uncertain form of REFRACTIVE_INDEX: Refractive index of water and steam (IAPWS R9-97). One row for each output: value, std_dev, note.
 * @customfunction REFRACTIVE_INDEX_U
 * @param t Temperature in K.
 * @param rho Density in kg/m^3.
 * @param wavelength Wavelength in micrometres, 0.2 <= wavelength <= 1.1.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @param rho_std_dev Standard deviation of rho, in the unit of rho; an empty cell counts as 0.
 * @param wavelength_std_dev Standard deviation of wavelength, in the unit of wavelength; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function refractive_index_u(
  t: number,
  rho: number,
  wavelength: number,
  t_std_dev: number,
  rho_std_dev: number,
  wavelength_std_dev: number,
): number[][] {
  return call(() => {
    const r = engine().f64.refractiveIndex(
      { value: t, stdDev: sd(t_std_dev) },
      { value: rho, stdDev: sd(rho_std_dev) },
      { value: wavelength, stdDev: sd(wavelength_std_dev) },
    );
    return rows(VALUE_NAMES, [r], r);
  });
}

/** Uncertain form of REGION2_METASTABLE: Metastable steam in region 2 below the saturation line. One row for each output: value, std_dev, note.
 * @customfunction REGION2_METASTABLE_U
 * @param p Pressure in MPa, 0.000611657 <= p <= 10.
 * @param t Temperature in K.
 * @param p_std_dev Standard deviation of p, in the unit of p; an empty cell counts as 0.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function region2_metastable_u(
  p: number,
  t: number,
  p_std_dev: number,
  t_std_dev: number,
): number[][] {
  return call(() => {
    const r = engine().f64.region2Metastable(
      { value: p, stdDev: sd(p_std_dev) },
      { value: t, stdDev: sd(t_std_dev) },
    );
    return rows(
      STATE_NAMES,
      STATE_NAMES.map((k): Out => r[k]),
      r,
    );
  });
}

/** Uncertain form of THERMAL_CONDUCTIVITY_RHO_T: Thermal conductivity with the critical enhancement from density and temperature. One row for each output: value, std_dev, note.
 * @customfunction THERMAL_CONDUCTIVITY_RHO_T_U
 * @param rho Density in kg/m^3.
 * @param t Temperature in K, 623.15 <= t <= 863.15.
 * @param rho_std_dev Standard deviation of rho, in the unit of rho; an empty cell counts as 0.
 * @param t_std_dev Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns Rows of value, std_dev and note; the note is empty or has the near_limit warning. */
export function thermal_conductivity_rho_t_u(
  rho: number,
  t: number,
  rho_std_dev: number,
  t_std_dev: number,
): number[][] {
  return call(() => {
    const r = engine().f64.thermalConductivityRhoT(
      { value: rho, stdDev: sd(rho_std_dev) },
      { value: t, stdDev: sd(t_std_dev) },
    );
    return rows(VALUE_NAMES, [r], r);
  });
}
