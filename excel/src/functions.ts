import { call, engine } from "./engine.ts";
import { STATUS, SteamError } from "../../wasm/js/steam.js";
import type { State } from "../../wasm/js/steam.js";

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

function spill(s: State): number[][] {
  return [[s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w]];
}

/** Vapor state in region 2; saturation and B23 sides are not checked.
 * @customfunction REGION2
 * @param p Pressure in MPa, 0 < p <= 100.
 * @param t Temperature in K, 273.15 <= t <= 1073.15.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). */
export function region2(p: number, t: number): number[][] {
  return call(() => spill(engine().f64.region2(p, t)));
}

/** Pressure on the saturation line.
 * @customfunction SATURATION_PRESSURE
 * @param t Temperature in K, 273.15 <= t <= 647.096.
 * @returns Pressure in MPa. */
export function saturation_pressure(t: number): number {
  return call(() => engine().f64.saturationPressure(t));
}

/** Pressure derivative along the saturation line.
 * @customfunction SATURATION_PRESSURE_SLOPE
 * @param t Temperature in K, 273.15 <= t <= 647.096.
 * @returns Pressure slope in MPa/K. */
export function saturation_pressure_slope(t: number): number {
  return call(() => engine().f64.saturationPressureSlope(t));
}

/** Temperature derivative along the saturation line.
 * @customfunction SATURATION_TEMPERATURE_SLOPE
 * @param p Pressure in MPa, 0.000611212 <= p <= 22.064.
 * @returns Temperature slope in K/MPa. */
export function saturation_temperature_slope(p: number): number {
  return call(() => engine().f64.saturationTemperatureSlope(p));
}

/** Vapor enthalpy minus liquid enthalpy at saturation.
 * @customfunction VAPORIZATION_ENTHALPY
 * @param t Temperature in K, 273.15 <= t <= 623.15.
 * @returns Enthalpy in kJ/kg. */
export function vaporization_enthalpy(t: number): number {
  return call(() => engine().f64.vaporizationEnthalpy(t));
}

/** Temperature on the saturation line.
 * @customfunction SATURATION_TEMPERATURE
 * @param p Pressure in MPa, 0.000611212 <= p <= 22.064.
 * @returns Temperature in K. */
export function saturation_temperature(p: number): number {
  return call(() => engine().f64.saturationTemperature(p));
}

/** Region 3 state from density; phase boundaries are not checked.
 * @customfunction REGION3
 * @param rho Finite density in kg/m^3, rho > 0.
 * @param t Temperature in K, 623.15 <= t <= 863.15.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). */
export function region3(rho: number, t: number): number[][] {
  return call(() => spill(engine().f64.region3(rho, t)));
}

/** Supercritical region 3 state from pressure and temperature.
 * @customfunction REGION3_PT
 * @param p Pressure in MPa, 0 < p <= 100 and p >= B23(t).
 * @param t Temperature in K, 647.096 <= t <= 863.15.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). */
export function region3_pt(p: number, t: number): number[][] {
  return call(() => spill(engine().f64.region3Pt(p, t)));
}

/** Saturated liquid from the region 3 density root.
 * @customfunction SATURATED_LIQUID_REGION3
 * @param t Temperature in K, 623.15 <= t <= 647.0.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). */
export function saturated_liquid_region3(t: number): number[][] {
  return call(() => spill(engine().f64.saturatedLiquidRegion3(t)));
}

/** Saturated vapor from the region 3 density root.
 * @customfunction SATURATED_VAPOR_REGION3
 * @param t Temperature in K, 623.15 <= t <= 647.0.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). */
export function saturated_vapor_region3(t: number): number[][] {
  return call(() => spill(engine().f64.saturatedVaporRegion3(t)));
}

/** Hot steam state in region 5.
 * @customfunction REGION5
 * @param p Pressure in MPa, 0 < p <= 50.
 * @param t Temperature in K, 1073.15 <= t <= 2273.15.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). */
export function region5(p: number, t: number): number[][] {
  return call(() => spill(engine().f64.region5(p, t)));
}

/** Thermal coefficients in region 5.
 * @customfunction REGION5_THERMAL_COEFFICIENTS
 * @param p Pressure in MPa, 0 < p <= 50.
 * @param t Temperature in K, 1073.15 <= t <= 2273.15.
 * @returns One row: alpha (1/K), kappa (1/MPa), mu (K/MPa). */
export function region5_thermal_coefficients(p: number, t: number): number[][] {
  return call(() => [[...engine().f64.region5ThermalCoefficients(p, t)]]);
}

/** Region 5 state from pressure and enthalpy.
 * @customfunction REGION5_PH
 * @param p Pressure in MPa, 0 < p <= 50.
 * @param h Finite enthalpy in kJ/kg, between region5(p, 1073.15) and region5(p, 2273.15).
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). */
export function region5_ph(p: number, h: number): number[][] {
  return call(() => spill(engine().f64.region5Ph(p, h)));
}

/** Region 5 state from pressure and entropy.
 * @customfunction REGION5_PS
 * @param p Pressure in MPa, 0 < p <= 50.
 * @param s Finite entropy in kJ/(kg K), between region5(p, 1073.15) and region5(p, 2273.15).
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). */
export function region5_ps(p: number, s: number): number[][] {
  return call(() => spill(engine().f64.region5Ps(p, s)));
}

/** Classify a pressure and temperature by IF97 region.
 * @customfunction REGION_OF
 * @param p Pressure in MPa, 0 < p <= 100; p <= 50 when t > 1073.15.
 * @param t Temperature in K, 273.15 <= t <= 2273.15.
 * @returns Region number: 1 (liquid), 2 (vapor), 3 (dense fluid), 5 (hot steam). */
export function region_of(p: number, t: number): number {
  return call(() => engine().f64.regionOf(p, t));
}

/** State from pressure and temperature, excluding region 3.
 * @customfunction STATE_PT
 * @param p Pressure in MPa, 0 < p <= 100; p <= 50 when t > 1073.15.
 * @param t Temperature in K, 273.15 <= t <= 2273.15.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). */
export function state_pt(p: number, t: number): number[][] {
  return call(() => spill(engine().f64.statePt(p, t)));
}

/** Liquid state on the saturation line.
 * @customfunction SATURATED_LIQUID
 * @param t Temperature in K, 273.15 <= t <= 623.15.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). */
export function saturated_liquid(t: number): number[][] {
  return call(() => spill(engine().f64.saturatedLiquid(t)));
}

/** Vapor state on the saturation line.
 * @customfunction SATURATED_VAPOR
 * @param t Temperature in K, 273.15 <= t <= 623.15.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). */
export function saturated_vapor(t: number): number[][] {
  return call(() => spill(engine().f64.saturatedVapor(t)));
}

/** State from pressure and enthalpy in regions 1 and 2.
 * @customfunction STATE_PH
 * @param p Pressure in MPa, 0 < p <= 100.
 * @param h Finite enthalpy in kJ/kg, within regions 1 or 2 at 273.15 <= t <= 1073.15 K.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). */
export function state_ph(p: number, h: number): number[][] {
  return call(() => spill(engine().f64.statePh(p, h)));
}

/** State from pressure and entropy in regions 1 and 2.
 * @customfunction STATE_PS
 * @param p Pressure in MPa, 0 < p <= 100.
 * @param s Finite entropy in kJ/(kg K), within regions 1 or 2 at 273.15 <= t <= 1073.15 K.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). */
export function state_ps(p: number, s: number): number[][] {
  return call(() => spill(engine().f64.statePs(p, s)));
}

/** State from pressure and vapor mass fraction (saturated or wet).
 * @customfunction STATE_PX
 * @param p Pressure in MPa, saturation at 273.15 K through 623.15 K.
 * @param x Dimensionless vapor mass fraction, 0 <= x <= 1.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). A wet state has cp, cv and w as #NUM!. */
export function state_px(p: number, x: number): number[][] {
  return call(() => spill(engine().f64.statePx(p, x)));
}

/** State from temperature and vapor mass fraction (saturated or wet).
 * @customfunction STATE_TX
 * @param t Temperature in K, 273.15 <= t <= 623.15.
 * @param x Dimensionless vapor mass fraction, 0 <= x <= 1.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). A wet state has cp, cv and w as #NUM!. */
export function state_tx(t: number, x: number): number[][] {
  return call(() => spill(engine().f64.stateTx(t, x)));
}

/** State from temperature and entropy; two states with this entropy give an error.
 * @customfunction STATE_TS
 * @param t Temperature in K, 273.15 <= t <= 1073.15.
 * @param s Finite entropy in kJ/(kg K).
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). A wet state has cp, cv and w as #NUM!. */
export function state_ts(t: number, s: number): number[][] {
  return call(() => spill(engine().f64.stateTs(t, s)));
}

/** State from temperature and specific volume.
 * @customfunction STATE_TV
 * @param t Temperature in K, 273.15 <= t <= 1073.15.
 * @param v Finite specific volume in m^3/kg, v > 0.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). A wet state has cp, cv and w as #NUM!. */
export function state_tv(t: number, v: number): number[][] {
  return call(() => spill(engine().f64.stateTv(t, v)));
}

/** State from temperature and density.
 * @customfunction STATE_TRHO
 * @param t Temperature in K, 273.15 <= t <= 1073.15.
 * @param rho Finite density in kg/m^3, rho > 0.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). A wet state has cp, cv and w as #NUM!. */
export function state_trho(t: number, rho: number): number[][] {
  return call(() => spill(engine().f64.stateTrho(t, rho)));
}

/** State from pressure and specific volume.
 * @customfunction STATE_PV
 * @param p Pressure in MPa, 0 < p <= 100.
 * @param v Finite specific volume in m^3/kg, v > 0.
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). A wet state has cp, cv and w as #NUM!. */
export function state_pv(p: number, v: number): number[][] {
  return call(() => spill(engine().f64.statePv(p, v)));
}

/** State from enthalpy and entropy.
 * @customfunction STATE_HS
 * @param h Finite enthalpy in kJ/kg.
 * @param s Finite entropy in kJ/(kg K).
 * @returns One row: p (MPa), t (K), rho (kg/m^3), v (m^3/kg), u, h (kJ/kg),
 * s, cp, cv (kJ/(kg K)), w (m/s). A wet state has cp, cv and w as #NUM!. */
export function state_hs(h: number, s: number): number[][] {
  return call(() => spill(engine().f64.stateHs(h, s)));
}

/** The two pressures that have one temperature and one entropy.
 * @customfunction PRESSURES_TS
 * @param t Temperature in K, 273.15 <= t <= 1073.15.
 * @param s Finite entropy in kJ/(kg K).
 * @returns One row: p1 and p2 in MPa; p2 is #NUM! when only one state has this entropy. */
export function pressures_ts(t: number, s: number): number[][] {
  return call(() => [[...engine().f64.pressuresTs(t, s)]]);
}

/** Ionization constant of water from temperature and density.
 * @customfunction IONIZATION_PKW
 * @param t Temperature in K.
 * @param rho Density in kg/m^3.
 * @returns pKw, dimensionless. */
export function ionization_pkw(t: number, rho: number): number {
  return call(() => engine().f64.ionizationPkw(t, rho));
}

/** Ionization constant of water from pressure and temperature.
 * @customfunction IONIZATION_PKW_PT
 * @param p Pressure in MPa.
 * @param t Temperature in K.
 * @returns pKw, dimensionless. */
export function ionization_pkw_pt(p: number, t: number): number {
  return call(() => engine().f64.ionizationPkwPt(p, t));
}

/** Ionization constant of water on the saturated liquid line.
 * @customfunction IONIZATION_PKW_SATURATED_LIQUID
 * @param t Temperature in K.
 * @returns pKw, dimensionless. */
export function ionization_pkw_saturated_liquid(t: number): number {
  return call(() => engine().f64.ionizationPkwSaturatedLiquid(t));
}

/** pH of neutral water from pressure and temperature.
 * @customfunction NEUTRAL_PH
 * @param p Pressure in MPa.
 * @param t Temperature in K.
 * @returns pH, dimensionless. */
export function neutral_ph(p: number, t: number): number {
  return call(() => engine().f64.neutralPh(p, t));
}

/** One property of water from two other properties, given by name.
 * @customfunction PROPERTY
 * @param output Name of the property to return, such as D, H, S or density.
 * @param input1 Name of the first input property, such as P or T.
 * @param value1 Value of the first input, in the unit of its property.
 * @param input2 Name of the second input property, such as P or T.
 * @param value2 Value of the second input, in the unit of its property.
 * @returns The value of the output property in its unit. */
export function property(
  output: string,
  input1: string,
  value1: number,
  input2: string,
  value2: number,
): number {
  return call(() => engine().f64.propertyText(output, input1, value1, input2, value2));
}

/** Thermal coefficients in regions 1 and 2.
 * @customfunction THERMAL_COEFFICIENTS_PT
 * @param p Pressure in MPa, 0 < p <= 100.
 * @param t Temperature in K, 273.15 <= t <= 1073.15; regions 1 and 2 only.
 * @returns One row: alpha (1/K), kappa (1/MPa), mu (K/MPa). */
export function thermal_coefficients_pt(p: number, t: number): number[][] {
  return call(() => [[...engine().f64.thermalCoefficientsPt(p, t)]]);
}

/** Vapor mass fraction from pressure and enthalpy.
 * @customfunction QUALITY_PH
 * @param p Pressure in MPa, saturation at 273.15 K through 623.15 K.
 * @param h Finite enthalpy in kJ/kg, between saturated liquid and vapor values.
 * @returns Dimensionless vapor mass fraction, 0 <= x <= 1. */
export function quality_ph(p: number, h: number): number {
  return call(() => engine().f64.qualityPh(p, h));
}

/** Vapor mass fraction from pressure and entropy.
 * @customfunction QUALITY_PS
 * @param p Pressure in MPa, saturation at 273.15 K through 623.15 K.
 * @param s Finite entropy in kJ/(kg K), between saturated liquid and vapor values.
 * @returns Dimensionless vapor mass fraction, 0 <= x <= 1. */
export function quality_ps(p: number, s: number): number {
  return call(() => engine().f64.qualityPs(p, s));
}

/** Mixture properties from pressure and vapor mass fraction.
 * @customfunction WET_PROPERTIES_PX
 * @param p Pressure in MPa, saturation at 273.15 K through 623.15 K.
 * @param x Dimensionless vapor mass fraction, 0 <= x <= 1.
 * @returns One row: v (m^3/kg), u (kJ/kg), h (kJ/kg), s (kJ/(kg K)). */
export function wet_properties_px(p: number, x: number): number[][] {
  return call(() => [[...engine().f64.wetPropertiesPx(p, x)]]);
}

/** Surface tension of water against its vapor.
 * @customfunction SURFACE_TENSION
 * @param t Temperature in K, 273.15 <= t <= 647.096.
 * @returns Surface tension in N/m. */
export function surface_tension(t: number): number {
  return call(() => engine().f64.surfaceTension(t));
}

/** Industrial viscosity of water and steam.
 * @customfunction VISCOSITY
 * @param rho Finite density in kg/m^3, rho >= 0.
 * @param t Temperature in K, 273.15 <= t <= 1173.15.
 * @returns Dynamic viscosity in Pa s. */
export function viscosity(rho: number, t: number): number {
  return call(() => engine().f64.viscosity(rho, t));
}

/** Static dielectric constant of water (IAPWS R8-97).
 * @customfunction DIELECTRIC_CONSTANT
 * @param t Temperature in K.
 * @param rho Density in kg/m^3.
 * @returns Dimensionless static dielectric constant. */
export function dielectric_constant(t: number, rho: number): number {
  return call(() => engine().f64.dielectricConstant(t, rho));
}

/** Refractive index of water and steam (IAPWS R9-97).
 * @customfunction REFRACTIVE_INDEX
 * @param t Temperature in K.
 * @param rho Density in kg/m^3.
 * @param wavelength Wavelength in micrometres, 0.2 <= wavelength <= 1.1.
 * @returns Dimensionless refractive index. */
export function refractive_index(t: number, rho: number, wavelength: number): number {
  return call(() => engine().f64.refractiveIndex(t, rho, wavelength));
}

/** Metastable steam in region 2 below the saturation line.
 * @customfunction REGION2_METASTABLE
 * @param p Pressure in MPa, 0.000611657 <= p <= 10.
 * @param t Temperature in K.
 * @returns One row: p, t, rho, v, u, h, s, cp, cv, w. */
export function region2_metastable(p: number, t: number): number[][] {
  return call(() => spill(engine().f64.region2Metastable(p, t)));
}

/** Thermal conductivity with the critical enhancement from density and temperature.
 * @customfunction THERMAL_CONDUCTIVITY_RHO_T
 * @param rho Density in kg/m^3.
 * @param t Temperature in K, 623.15 <= t <= 863.15.
 * @returns Thermal conductivity in W/(m K). */
export function thermal_conductivity_rho_t(rho: number, t: number): number {
  return call(() => engine().f64.thermalConductivityRhoT(rho, t));
}

/** Number of functions in the native bulk catalog.
 * @customfunction FUNCTION_COUNT
 * @returns Number of catalog entries; ids run from zero to count minus one. */
export function function_count(): number {
  return call(() => engine().bulkNames.length);
}

/** Find the native bulk function id for a case-sensitive name.
 * @customfunction FUNCTION_ID
 * @param name Native function name, for example region1.
 * @returns Zero-based catalog id, or -4 for an unknown name. */
export function function_id(name: string): number {
  return call(() => {
    const id = engine().bulkNames.indexOf(name);
    return id < 0 ? -4 : id;
  });
}

/** Input and output counts of a native bulk function.
 * @customfunction FUNCTION_SHAPE
 * @param id Integer catalog id, zero through FUNCTION_COUNT() minus one.
 * @returns One row: input count, output count. */
export function function_shape(id: number): number[][] {
  return call(() => {
    if (!Number.isInteger(id) || id < 0 || id >= engine().bulkNames.length) {
      throw new SteamError(STATUS.BAD_CALL, "bad_call", "id", "unknown bulk function id");
    }
    const shape = engine().exports.rm_steam_wasm_bulk_shape(id);
    return [[shape >> 8, shape & 255]];
  });
}

/** Thermal conductivity with critical enhancement from pressure and temperature.
 * @customfunction THERMAL_CONDUCTIVITY
 * @param p Pressure in MPa, 0 < p <= 100; p <= 50 above 1073.15 K.
 * @param t Temperature in K, 273.15 <= t <= 1173.15.
 * @returns Thermal conductivity in W/(m K). */
export function thermal_conductivity(p: number, t: number): number {
  return call(() => {
    engine().f64.regionOf(p, t);
    const result = engine().bulk("thermal_conductivity", [p], [t]);
    const status = result.status[0] ?? STATUS.NO_VALUE;
    if (status !== STATUS.OK) {
      throw new SteamError(status, "thermal_conductivity", "", "conductivity calculation failed");
    }
    const value = result.outputs[0]?.[0];
    if (value === undefined) {
      throw new SteamError(STATUS.NO_VALUE, "no_value", "", "conductivity result unavailable");
    }
    return value;
  });
}
