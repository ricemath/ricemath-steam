import type {FormFunctions} from './forms.d.ts';
export type {Exact, FormFunctions} from './forms.d.ts';
export const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; OUT_OF_RANGE: 2; NO_VALUE: 3;
  NULL_POINTER: 4; PANIC: 5; UNKNOWN_ERROR: 6; INVALID_STD_DEV: 7; BAD_CALL: 100;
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
/** All properties of water or steam at (p, t) in one record. An absent field is null. */
/** Named inputs of `steamState`: p in MPa, t in K. */
export interface SteamStateInputs {
  readonly p: number;
  readonly t: number;
}

export interface SteamState {
  /** The phase. */
  readonly phase: 'liquid' | 'vapor' | 'supercritical';
  /** The IF97 region: 1, 2, 3 or 5. */
  readonly region: number;
  readonly state: State;
  /** Saturation temperature at p, K; null above the critical pressure. */
  readonly saturationTemperature: number | null;
  /** Saturation pressure at t, MPa; null at or above the critical temperature. */
  readonly saturationPressure: number | null;
  /** t minus the saturation temperature, K; null when there is no saturation temperature. */
  readonly differenceToSaturation: number | null;
  /** Dynamic viscosity, Pa s. */
  readonly viscosity: number;
  /** Thermal conductivity, W/(m K); null when it has no value at the point. */
  readonly thermalConductivity: number | null;
}
export type ThermalCoefficients = readonly [alpha: number, kappa: number, mu: number];
export type WetProperties = readonly [v: number, u: number, h: number, s: number];
/** An input with a standard deviation. A plain number is exact (stdDev 0). */
export interface Measured { readonly value: number; readonly stdDev: number }
/** One output of an uncertain call: the plain value, its standard deviation and the gradient. */
export interface UncertainOutput {
  readonly value: number;
  readonly stdDev: number;
  /** Partial derivative of this output by each input, in argument order. */
  readonly gradient: readonly number[];
}
export interface NearLimitWarning { readonly kind: 'near_limit'; readonly input: string; readonly outputs: readonly string[] }
export interface UncertainNotes {
  readonly warnings: readonly NearLimitWarning[];
  /** Maps an output name to the reason it is null. */
  readonly unavailable: Readonly<Record<string, string>>;
}
export type UncertainValue = UncertainOutput & UncertainNotes;
export type UncertainState = { readonly [K in keyof State]: UncertainOutput | null } & UncertainNotes;
export type UncertainTuple = readonly (UncertainOutput | null)[] & UncertainNotes;
export type Input = number | Measured;
export type Result = number | State | ThermalCoefficients | WetProperties;
export interface Functions extends FormFunctions {
  call(name: string, args: readonly number[]): Result;
  b23Pressure(t: number): number;
  b23Pressure(t: Input): UncertainValue;
  b23Temperature(p: number): number;
  b23Temperature(p: Input): UncertainValue;
  thermalConductivityBackground(rho: number, t: number): number;
  thermalConductivityBackground(rho: Input, t: Input): UncertainValue;
  region1(p: number, t: number): State;
  region1(p: Input, t: Input): UncertainState;
  region2(p: number, t: number): State;
  region2(p: Input, t: Input): UncertainState;
  saturationPressure(t: number): number;
  saturationPressure(t: Input): UncertainValue;
  saturationPressureSlope(t: number): number;
  saturationPressureSlope(t: Input): UncertainValue;
  saturationTemperatureSlope(p: number): number;
  saturationTemperatureSlope(p: Input): UncertainValue;
  vaporizationEnthalpy(t: number): number;
  vaporizationEnthalpy(t: Input): UncertainValue;
  saturationTemperature(p: number): number;
  saturationTemperature(p: Input): UncertainValue;
  region3(rho: number, t: number): State;
  region3(rho: Input, t: Input): UncertainState;
  region3Pt(p: number, t: number): State;
  region3Pt(p: Input, t: Input): UncertainState;
  saturatedLiquidRegion3(t: number): State;
  saturatedLiquidRegion3(t: Input): UncertainState;
  saturatedVaporRegion3(t: number): State;
  saturatedVaporRegion3(t: Input): UncertainState;
  region5(p: number, t: number): State;
  region5(p: Input, t: Input): UncertainState;
  region5ThermalCoefficients(p: number, t: number): ThermalCoefficients;
  region5ThermalCoefficients(p: Input, t: Input): UncertainTuple;
  region5Ph(p: number, h: number): State;
  region5Ph(p: Input, h: Input): UncertainState;
  region5Ps(p: number, s: number): State;
  region5Ps(p: Input, s: Input): UncertainState;
  regionOf(p: number, t: number): number;
  statePt(p: number, t: number): State;
  statePt(p: Input, t: Input): UncertainState;
  saturatedLiquid(t: number): State;
  saturatedLiquid(t: Input): UncertainState;
  saturatedVapor(t: number): State;
  saturatedVapor(t: Input): UncertainState;
  statePh(p: number, h: number): State;
  statePh(p: Input, h: Input): UncertainState;
  statePs(p: number, s: number): State;
  statePs(p: Input, s: Input): UncertainState;
  thermalCoefficientsPt(p: number, t: number): ThermalCoefficients;
  thermalCoefficientsPt(p: Input, t: Input): UncertainTuple;
  qualityPh(p: number, h: number): number;
  qualityPh(p: Input, h: Input): UncertainValue;
  qualityPs(p: number, s: number): number;
  qualityPs(p: Input, s: Input): UncertainValue;
  wetPropertiesPx(p: number, x: number): WetProperties;
  wetPropertiesPx(p: Input, x: Input): UncertainTuple;
  surfaceTension(t: number): number;
  surfaceTension(t: Input): UncertainValue;
  viscosity(rho: number, t: number): number;
  viscosity(rho: Input, t: Input): UncertainValue;
  dielectricConstant(t: number, rho: number): number;
  dielectricConstant(t: Input, rho: Input): UncertainValue;
  refractiveIndex(t: number, rho: number, wavelength: number): number;
  refractiveIndex(t: Input, rho: Input, wavelength: Input): UncertainValue;
  region2Metastable(p: number, t: number): State;
  region2Metastable(p: Input, t: Input): UncertainState;
  thermalConductivityRhoT(rho: number, t: number): number;
  thermalConductivityRhoT(rho: Input, t: Input): UncertainValue;
  statePx(p: number, x: number): State;
  stateTx(t: number, x: number): State;
  stateTs(t: number, s: number): State;
  stateTv(t: number, v: number): State;
  stateTrho(t: number, rho: number): State;
  statePv(p: number, v: number): State;
  stateHs(h: number, s: number): State;
  /** The pressures (MPa) for one entropy: [p1, p2]; p2 is NaN when only one state has it. */
  pressuresTs(t: number, s: number): readonly [number, number];
  ionizationPkw(t: number, rho: number): number;
  ionizationPkwPt(p: number, t: number): number;
  ionizationPkwSaturatedLiquid(t: number): number;
  neutralPh(p: number, t: number): number;
  /** Codes: 0 temperature, 1 pressure, 2 enthalpy, 3 entropy, 4 volume, 5 density, 6 internal energy, 7 cp, 8 cv, 9 speed of sound, 10 quality, 11 viscosity, 12 thermal conductivity, 13 surface tension, 14 Prandtl number. */
  property(output: number, input1: number, value1: number, input2: number, value2: number): number;
  /** All properties at (p, t) in one record; plain numbers only (p MPa, t K). */
  steamState(p: number, t: number): SteamState;
  steamState(inputs: SteamStateInputs): SteamState;
  propertyText(output: string, input1: string, value1: number, input2: string, value2: number): number;
}
export interface SteamExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory;
  rm_steam_wasm_calculation_calls(): number;
  rm_steam_wasm_bulk_count(): number;
  rm_steam_wasm_bulk_name(id: number): number;
  rm_steam_wasm_bulk_shape(id: number): number;
  rm_steam_wasm_bulk_prepare(id: number, rows: number, len0: number, len1: number, len2: number): number;
  rm_steam_wasm_bulk_call(id: number): number;
  rm_steam_wasm_bulk_out_ptr(): number;
  rm_steam_wasm_bulk_status_ptr(): number;
  rm_steam_wasm_stats_prepare(column: number, firstRow: number, nLimits: number, bins: number, nIds: number, values: number): number;
  rm_steam_wasm_bulk_call_stats(id: number): number;
  rm_steam_wasm_stats_ids_ptr(): number;
  rm_steam_wasm_stats_words_ptr(): number;
  rm_steam_wasm_stats_words_len(): number;
  rm_steam_wasm_stats_slot(slot: number, n: number): number;
  rm_steam_wasm_stats_merge(): number;
  rm_steam_wasm_args(count: number): number;
  rm_steam_wasm_args(count: Input): UncertainValue;
  rm_steam_wasm_call(fn: number): number;
  rm_steam_wasm_call(fn: Input): UncertainValue;
  rm_steam_wasm_call_f32(fn: number): number;
  rm_steam_wasm_call_f32(fn: Input): UncertainValue;
  rm_steam_wasm_result_ptr(): number;
  rm_steam_wasm_result_ptr(): UncertainValue;
  rm_steam_wasm_result_len(): number;
  rm_steam_wasm_result_len(): UncertainValue;
  rm_steam_wasm_error_ptr(): number;
  rm_steam_wasm_error_ptr(): UncertainValue;
  rm_steam_wasm_function_count(): number;
  rm_steam_wasm_function_count(): UncertainValue;
  rm_steam_wasm_function_name(fn: number): number;
  rm_steam_wasm_function_name(fn: Input): UncertainValue;
  rm_steam_wasm_status_name(status: number): number;
  rm_steam_wasm_status_name(status: Input): UncertainValue;
  rm_steam_wasm_version(): number;
  rm_steam_wasm_version(): UncertainValue;
}
/** Count, failed rows, mean, deviation, smallest and largest value (with its row); null when not defined. */
export interface Summary {
  readonly count: number;
  readonly failed: number;
  readonly mean: number | null;
  readonly variance: number | null;
  readonly stdDev: number | null;
  readonly min: {readonly row: number; readonly value: number} | null;
  readonly max: {readonly row: number; readonly value: number} | null;
}
/** Options of the bulk call. An unknown key throws a bad_call error. */
export interface BulkOptions {
  summary?: boolean;
  /** At most 16 limits: rows below and at or above each. */
  limits?: readonly number[];
  /** [low, high, bins] */
  histogram?: readonly [number, number, number];
  /** One group number (0 to 63) for each row of the file, indexed by file row number (`firstRow` + row). */
  groups?: readonly number[];
  /** false: keep no result column. */
  values?: boolean;
  /** Result column to summarize (0 is the first). */
  column?: number;
  firstRow?: number;
}
/** The statistics the library made in the bulk call. */
export interface Statistics {
  readonly summary: Summary;
  readonly limits: readonly {readonly limit: number; readonly below: number; readonly atOrAbove: number}[];
  readonly histogram: {readonly low: number; readonly high: number; readonly counts: readonly number[]; readonly below: number; readonly above: number} | null;
  readonly groups: readonly Summary[];
  /** Joins this result and `other` (equal shape); the library does the arithmetic. */
  merge(other: Statistics): Statistics;
}
/** The result of a bulk call: one Float64Array for each result, and one status code for each row. */
export interface BulkResult {
  /** One column for each result; empty when the options say `values: false`. */
  readonly outputs: readonly Float64Array[];
  /** Present when the options asked for statistics. */
  readonly statistics?: Statistics;
  /** 0 good, 1 invalid_input, 2 out_of_range, 3 no_value. */
  readonly status: Int32Array;
}
export interface Steam {
  readonly version: string;
  readonly bulkNames: readonly string[];
  /** One call into the module for a whole column (Float64Array or array for each input). */
  bulk(name: string, ...columns: (Float64Array | readonly number[])[]): BulkResult;
  bulk(name: string, ...args: [...(Float64Array | readonly number[])[], BulkOptions]): BulkResult;
  /** Joins two statistics results: the merge function (same as `a.merge(b)`). */
  statsMerge(a: Statistics, b: Statistics): Statistics;
  readonly exports: SteamExports;
  readonly functionNames: readonly string[];
  readonly f64: Functions;
  readonly f32: Functions;
}
/** With no argument, loads the packaged steam.wasm next to steam.js (Node: file read, browser: fetch). */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Steam>;
