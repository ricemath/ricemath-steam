import { call, engine } from "./engine.ts";

/**
 * Pressure on the boundary between regions 2 and 3.
 * @customfunction B23_PRESSURE
 * @param t Temperature in K, 623.15 <= t <= 863.15.
 * @returns Pressure in MPa.
 */
export function b23_pressure(t: number): number {
  return call(() => engine().f64.b23Pressure(t));
}

/**
 * Temperature on the boundary between regions 2 and 3.
 * @customfunction B23_TEMPERATURE
 * @param p Pressure in MPa, 16.5291643 <= p <= 100.
 * @returns Temperature in K.
 */
export function b23_temperature(p: number): number {
  return call(() => engine().f64.b23Temperature(p));
}

/**
 * Thermal conductivity without the critical enhancement.
 * @customfunction THERMAL_CONDUCTIVITY_BACKGROUND
 * @param rho Finite density in kg/m^3, rho >= 0.
 * @param t Temperature in K, 273.15 <= t <= 1173.15.
 * @returns Background thermal conductivity in W/(m K).
 */
export function thermal_conductivity_background(rho: number, t: number): number {
  return call(() => engine().f64.thermalConductivityBackground(rho, t));
}

/**
 * Liquid water state in region 1; the saturation side is not checked.
 * @customfunction REGION1
 * @param p Pressure in MPa, 0 < p <= 100.
 * @param t Temperature in K, 273.15 <= t <= 623.15.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u and h (kJ/kg),
 * s, cp and cv (kJ/(kg K)), w (m/s).
 */
export function region1(p: number, t: number): number[][] {
  return call(() => {
    const s = engine().f64.region1(p, t);
    return [[s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w]];
  });
}
