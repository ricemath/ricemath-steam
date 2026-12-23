export const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; OUT_OF_RANGE: 2; NO_VALUE: 3;
  NULL_POINTER: 4; PANIC: 5; UNKNOWN_ERROR: 6; BAD_CALL: 100;
}>;
export class SteamError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}
export interface State {
  readonly p: number;
  readonly t: number;
  readonly rho: number;
  readonly v: number;
  readonly u: number;
  readonly h: number;
  readonly s: number;
  readonly cp: number;
  readonly cv: number;
  readonly w: number;
}
export type ThermalCoefficients = readonly [alpha: number, kappa: number, mu: number];
export type WetProperties = readonly [v: number, u: number, h: number, s: number];
export type Result = number | State | ThermalCoefficients | WetProperties;
export interface Functions {
  call(name: string, args: readonly number[]): Result;
  b23Pressure(t: number): number;
  b23Temperature(p: number): number;
  thermalConductivityBackground(rho: number, t: number): number;
  region1(p: number, t: number): State;
  region2(p: number, t: number): State;
  saturationPressure(t: number): number;
  saturationPressureSlope(t: number): number;
  saturationTemperatureSlope(p: number): number;
  vaporizationEnthalpy(t: number): number;
  saturationTemperature(p: number): number;
  region3(rho: number, t: number): State;
  region3Pt(p: number, t: number): State;
  saturatedLiquidRegion3(t: number): State;
  saturatedVaporRegion3(t: number): State;
  region5(p: number, t: number): State;
  region5ThermalCoefficients(p: number, t: number): ThermalCoefficients;
  region5Ph(p: number, h: number): State;
  region5Ps(p: number, s: number): State;
  regionOf(p: number, t: number): number;
  statePt(p: number, t: number): State;
  saturatedLiquid(t: number): State;
  saturatedVapor(t: number): State;
  statePh(p: number, h: number): State;
  statePs(p: number, s: number): State;
  thermalCoefficientsPt(p: number, t: number): ThermalCoefficients;
  qualityPh(p: number, h: number): number;
  qualityPs(p: number, s: number): number;
  wetPropertiesPx(p: number, x: number): WetProperties;
  surfaceTension(t: number): number;
  viscosity(rho: number, t: number): number;
  dielectricConstant(t: number, rho: number): number;
  refractiveIndex(t: number, rho: number, wavelength: number): number;
  region2Metastable(p: number, t: number): State;
  thermalConductivityRhoT(rho: number, t: number): number;
}
export interface SteamExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory;
  rm_steam_wasm_args(count: number): number;
  rm_steam_wasm_call(fn: number): number;
  rm_steam_wasm_call_f32(fn: number): number;
  rm_steam_wasm_result_ptr(): number;
  rm_steam_wasm_result_len(): number;
  rm_steam_wasm_error_ptr(): number;
  rm_steam_wasm_function_count(): number;
  rm_steam_wasm_function_name(fn: number): number;
  rm_steam_wasm_status_name(status: number): number;
  rm_steam_wasm_version(): number;
}
export interface Steam {
  readonly version: string;
  readonly exports: SteamExports;
  readonly functionNames: readonly string[];
  readonly f64: Functions;
  readonly f32: Functions;
}
/** With no argument, loads the packaged steam.wasm next to steam.js (Node: file read, browser: fetch). */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Steam>;
