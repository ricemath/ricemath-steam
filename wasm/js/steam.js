import {forms} from './forms.js';

/** Status kinds; argument positions are encoded in the full C status. */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, OUT_OF_RANGE: 2, NO_VALUE: 3,
  NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, INVALID_STD_DEV: 7, BAD_CALL: 100,
});

/** An error from the module, or a refused wrapper call. */
export class SteamError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ''}${reason ? `: ${reason}` : ''}`);
    this.name = 'SteamError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// Member, module function name, argument names. Numbers come only from the module.
/** @type {[string, string, string[]][]} */
const members = [
  ['b23Pressure', 'b23_pressure', ['t']],
  ['b23Temperature', 'b23_temperature', ['p']],
  ['thermalConductivityBackground', 'thermal_conductivity_background', ['rho', 't']],
  ['region1', 'region1', ['p', 't']],
  ['region2', 'region2', ['p', 't']],
  ['saturationPressure', 'saturation_pressure', ['t']],
  ['saturationPressureSlope', 'saturation_pressure_slope', ['t']],
  ['saturationTemperatureSlope', 'saturation_temperature_slope', ['p']],
  ['vaporizationEnthalpy', 'vaporization_enthalpy', ['t']],
  ['saturationTemperature', 'saturation_temperature', ['p']],
  ['region3', 'region3', ['rho', 't']],
  ['region3Pt', 'region3_pt', ['p', 't']],
  ['saturatedLiquidRegion3', 'saturated_liquid_region3', ['t']],
  ['saturatedVaporRegion3', 'saturated_vapor_region3', ['t']],
  ['region5', 'region5', ['p', 't']],
  ['region5ThermalCoefficients', 'region5_thermal_coefficients', ['p', 't']],
  ['region5Ph', 'region5_ph', ['p', 'h']],
  ['region5Ps', 'region5_ps', ['p', 's']],
  ['regionOf', 'region_of', ['p', 't']],
  ['statePt', 'state_pt', ['p', 't']],
  ['saturatedLiquid', 'saturated_liquid', ['t']],
  ['saturatedVapor', 'saturated_vapor', ['t']],
  ['statePh', 'state_ph', ['p', 'h']],
  ['statePs', 'state_ps', ['p', 's']],
  ['thermalCoefficientsPt', 'thermal_coefficients_pt', ['p', 't']],
  ['qualityPh', 'quality_ph', ['p', 'h']],
  ['qualityPs', 'quality_ps', ['p', 's']],
  ['wetPropertiesPx', 'wet_properties_px', ['p', 'x']],
  ['surfaceTension', 'surface_tension', ['t']],
  ['viscosity', 'viscosity', ['rho', 't']],
  ['dielectricConstant', 'dielectric_constant', ['t', 'rho']],
  ['refractiveIndex', 'refractive_index', ['t', 'rho', 'wavelength']],
  ['region2Metastable', 'region2_metastable', ['p', 't']],
  ['thermalConductivityRhoT', 'thermal_conductivity_rho_t', ['rho', 't']],
  ['statePx', 'state_px', ['p', 'x']],
  ['stateTx', 'state_tx', ['t', 'x']],
  ['stateTs', 'state_ts', ['t', 's']],
  ['stateTv', 'state_tv', ['t', 'v']],
  ['stateTrho', 'state_trho', ['t', 'rho']],
  ['statePv', 'state_pv', ['p', 'v']],
  ['stateHs', 'state_hs', ['h', 's']],
  ['pressuresTs', 'pressures_ts', ['t', 's']],
  ['ionizationPkw', 'ionization_pkw', ['t', 'rho']],
  ['ionizationPkwPt', 'ionization_pkw_pt', ['p', 't']],
  ['ionizationPkwSaturatedLiquid', 'ionization_pkw_saturated_liquid', ['t']],
  ['neutralPh', 'neutral_ph', ['p', 't']],
  ['property', 'property', ['output', 'input1', 'value1', 'input2', 'value2']],
  ['steamState', 'steam_state', ['p', 't']],
];
const phaseNames = [null, 'liquid', 'vapor', 'supercritical'];
/** @param {number} x */
const orNull = (x) => (Number.isNaN(x) ? null : x);
// Property names of propertyText and their codes (the order of the Rust enum). Letters as in CoolProp.
/** @type {Record<string, number>} */
const propertyCodes = {
  temperature: 0, t: 0, pressure: 1, p: 1, enthalpy: 2, h: 2, entropy: 3, s: 3, volume: 4,
  density: 5, d: 5, internal_energy: 6, internalenergy: 6, u: 6, cp: 7, c: 7, cv: 8, o: 8,
  speed_of_sound: 9, speedofsound: 9, a: 9, quality: 10, q: 10, viscosity: 11, v: 11,
  thermal_conductivity: 12, conductivity: 12, l: 12, surface_tension: 13, surfacetension: 13, i: 13,
  prandtl: 14, prandtl_number: 14,
};
const propertyNames = 'temperature, pressure, enthalpy, entropy, volume, density, internal_energy, cp, cv, ' +
  'speed_of_sound, quality, viscosity, thermal_conductivity, surface_tension, prandtl; letters T, P, H, S, D, U, Q, C, O, A, V, L, I';
/** @param {string} name @param {string} which */
function propertyCode(name, which) {
  const code = typeof name === 'string' ? propertyCodes[name.toLowerCase()] : undefined;
  if (code === undefined || !Object.hasOwn(propertyCodes, name.toLowerCase())) {
    throw new SteamError(STATUS.INVALID_INPUT, 'invalid_input', which, propertyNames);
  }
  return code;
}
const stateFields = ['p', 't', 'rho', 'v', 'u', 'h', 's', 'cp', 'cv', 'w'];
const coefficientFields = ['alpha', 'kappa', 'mu'];
const wetFields = ['v', 'u', 'h', 's'];
const stdDevReason = 'std_dev is negative, infinite or NaN';

/**
 * Turn one argument into a value and a standard deviation. Called only after the plain path found
 * that the argument is not a number.
 * @param {unknown} arg @param {string} input
 * @returns {[number, number]}
 */
function measuredOf(arg, input) {
  if (typeof arg === 'number') return [arg, 0];
  if (arg !== null && typeof arg === 'object') {
    const o = /** @type {Record<string, unknown>} */ (arg);
    if (typeof o.value === 'number' && 'stdDev' in o) {
      const u = o.stdDev;
      if (typeof u !== 'number' || !(Number.isFinite(u) && u >= 0)) {
        throw new SteamError(STATUS.INVALID_STD_DEV, 'invalid_std_dev', input, stdDevReason);
      }
      return [o.value, u];
    }
    if (arg.constructor && arg.constructor.name === 'Uncertain') {
      throw new SteamError(STATUS.BAD_CALL, 'bad_call', input,
        'an Uncertain object of the RiceMath uncertain library is refused because its correlations would be lost; pass { value, stdDev } and use the gradient');
    }
  }
  throw new SteamError(STATUS.BAD_CALL, 'bad_call', input, 'expected a number or { value, stdDev }');
}

const INT64_LOW = -(2n ** 63n);
const INT64_HIGH = 2n ** 63n - 1n;

/**
 * One exact input as a number. A whole number or a fraction with whole parts; a zero denominator,
 * a part outside the 64-bit range and a part that a number cannot hold exactly are errors.
 * @param {unknown} value @param {string} input
 */
function exactReal(value, input) {
  const refuse = (/** @type {string} */ reason) => new SteamError(STATUS.INVALID_INPUT, 'invalid_input', input, reason);
  /** @param {unknown} part */
  const whole = (part) => {
    if (typeof part !== 'bigint') throw new SteamError(STATUS.BAD_CALL, 'bad_call', input, 'expected a bigint or { num, den } with bigint parts');
    if (part < INT64_LOW || part > INT64_HIGH) throw refuse('an integer outside the range of a 64-bit integer');
    const real = Number(part);
    if (BigInt(real) !== part) throw refuse('an integer that a number cannot hold exactly');
    return real;
  };
  if (typeof value === 'bigint') return whole(value);
  if (value !== null && typeof value === 'object' && 'num' in value && 'den' in value) {
    const num = whole(value.num);
    const den = whole(value.den);
    if (den === 0) throw refuse('zero denominator');
    return num / den;
  }
  throw new SteamError(STATUS.BAD_CALL, 'bad_call', input, 'expected a bigint or { num, den } with bigint parts');
}

/**
 * Add the forms of the generated table (forms.js) to one function object: `nameF32` rounds each
 * real input to single precision and calls the single precision function, `nameRatio` takes exact
 * numbers, `nameI64` takes bigint values. No result is exact, so each result is the plain result.
 * @param {Record<string, (...a: any[]) => any>} target
 * @param {Record<string, (...a: any[]) => any>} narrow @param {Record<string, (...a: any[]) => any>} wide
 */
function defineForms(target, narrow, wide) {
  for (const [member, , count, real, kinds] of forms) {
    const names = members.find((m) => m[0] === member)?.[2] ?? ['output', 'input1', 'value1', 'input2', 'value2'];
    /** @param {(x: unknown, input: string) => number} convert @param {Record<string, (...a: any[]) => any>} base */
    const form = (convert, base) => (/** @type {unknown[]} */ ...args) => {
      if (args.length !== count) {
        throw new SteamError(STATUS.BAD_CALL, 'bad_call', '', `expected arguments: ${names.join(', ')}`);
      }
      return base[member](...args.map((x, i) => (real[i] === '1' ? convert(x, names[i]) : x)));
    };
    const all = kinds.split(',');
    if (all.includes('f32')) {
      Object.defineProperty(target, `${member}F32`, {enumerable: true, value: form((x, input) => {
        if (typeof x !== 'number') throw new SteamError(STATUS.BAD_CALL, 'bad_call', input, 'expected a number');
        return Math.fround(x);
      }, narrow)});
    }
    if (all.includes('ratio')) Object.defineProperty(target, `${member}Ratio`, {enumerable: true, value: form(exactReal, wide)});
    if (all.includes('integer')) {
      Object.defineProperty(target, `${member}I64`, {enumerable: true, value: form((x, input) => {
        if (typeof x !== 'bigint') throw new SteamError(STATUS.BAD_CALL, 'bad_call', input, 'expected a bigint');
        return exactReal(x, input);
      }, wide)});
    }
  }
}

/** File name of the module that the npm package holds next to this file. */
const packagedModule = 'steam.wasm';

/**
 * Read the packaged module: with node:fs for a file: URL (Node), else with fetch (browser).
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(packagedModule, import.meta.url);
  if (url.protocol === 'file:') {
    // Variable specifiers keep the module free of static imports, so browsers can load it.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    /** @type {{readFile(path: string): Promise<Uint8Array>}} */
    const fs = await import(fsName);
    /** @type {{fileURLToPath(url: URL): string}} */
    const nodeUrl = await import(urlName);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate bytes or a compiled module without imports. With no argument, load the packaged
 * steam.wasm next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<import('./steam.d.ts').Steam>}
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const module = source instanceof WebAssembly.Module ? source :
    await WebAssembly.compile(/** @type {BufferSource} */ (source instanceof ArrayBuffer ? source :
      new Uint8Array(source.buffer, source.byteOffset, source.byteLength)));
  const instance = await WebAssembly.instantiate(module);
  const e = /** @type {import("./steam.d.ts").SteamExports & Record<string, (...a: number[]) => number>} */ (instance.exports);
  /** Read text only after its export call has returned, using the current memory. @param {number} ptr */
  const text = (ptr) => {
    const bytes = new Uint8Array(e.memory.buffer);
    let end = ptr;
    while (end < bytes.length && bytes[end] !== 0) end++;
    return new TextDecoder().decode(bytes.subarray(ptr, end));
  };
  const count = e.rm_steam_wasm_function_count();
  const functionNames = Object.freeze(Array.from({length: count},
    (_, i) => text(e.rm_steam_wasm_function_name(i))));
  const version = text(e.rm_steam_wasm_version());
  /** @param {boolean} narrow @returns {import('./steam.d.ts').Functions} */
  const precision = (narrow) => {
    /** @param {string} name @param {readonly number[]} args @returns {import('./steam.d.ts').Result} */
    const call = (name, args) => {
      const number = functionNames.indexOf(name);
      if (number < 0) throw new SteamError(STATUS.BAD_CALL, 'bad_call', '', 'unknown function name');
      if (args.length > 16777216) throw new SteamError(STATUS.BAD_CALL, 'bad_call', '', 'argument list too long');
      const ptr = e.rm_steam_wasm_args(args.length);
      if (!ptr) throw new SteamError(STATUS.BAD_CALL, 'bad_call', '', 'argument allocation failed');
      new Float64Array(e.memory.buffer, ptr, args.length).set(args);
      const status = narrow ? e.rm_steam_wasm_call_f32(number) : e.rm_steam_wasm_call(number);
      if (status !== STATUS.OK) {
        const detail = e.rm_steam_wasm_error_ptr();
        const code = text(e.rm_steam_wasm_status_name(status));
        throw new SteamError(status, code, text(detail + 48), text(detail + 80));
      }
      const resultPtr = e.rm_steam_wasm_result_ptr();
      const length = e.rm_steam_wasm_result_len();
      const values = Array.from(new Float64Array(e.memory.buffer, resultPtr, length));
      if (length === 1) return values[0];
      if (name === 'steam_state') {
        // The module writes: phase, region, the ten state fields, then the five other fields.
        return /** @type {any} */ (Object.freeze({
          phase: phaseNames[values[0]], region: values[1],
          state: Object.freeze(Object.fromEntries(stateFields.map((field, i) => [field, values[2 + i]]))),
          saturationTemperature: orNull(values[12]), saturationPressure: orNull(values[13]),
          differenceToSaturation: orNull(values[14]), viscosity: values[15],
          thermalConductivity: orNull(values[16]),
        }));
      }
      if (length === stateFields.length) {
        // The field list and checked result length supply every State property.
        return /** @type {import('./steam.d.ts').State} */ (
          /** @type {unknown} */ (
            Object.freeze(Object.fromEntries(stateFields.map((field, i) => [field, values[i]])))));
      }
      return /** @type {import('./steam.d.ts').ThermalCoefficients | import('./steam.d.ts').WetProperties} */ (
        Object.freeze(values));
    };
    /**
     * The uncertain form of one function: inputs are numbers or { value, stdDev } records.
     * @param {string} name @param {string[]} inputs @param {readonly unknown[]} args
     */
    const callU = (name, inputs, args) => {
      const number = functionNames.indexOf(name);
      if (number < 0) throw new SteamError(STATUS.BAD_CALL, 'bad_call', '', 'unknown function name');
      const n = inputs.length;
      const list = new Array(2 * n);
      for (let i = 0; i < n; i++) {
        const [value, std] = measuredOf(args[i], inputs[i]);
        list[i] = value;
        list[n + i] = std;
      }
      const ptr = e.rm_steam_wasm_args(2 * n);
      if (!ptr) throw new SteamError(STATUS.BAD_CALL, 'bad_call', '', 'argument allocation failed');
      new Float64Array(e.memory.buffer, ptr, 2 * n).set(list);
      const status = narrow ? e.rm_steam_wasm_call_u_f32(number) : e.rm_steam_wasm_call_u(number);
      if (status !== STATUS.OK) {
        const detail = e.rm_steam_wasm_error_ptr();
        const code = text(e.rm_steam_wasm_status_name(status));
        throw new SteamError(status, code, text(detail + 48), text(detail + 80));
      }
      const length = e.rm_steam_wasm_result_len();
      const raw = new Float64Array(e.memory.buffer, e.rm_steam_wasm_result_ptr(), length).slice();
      const reasonBytes = new Uint8Array(e.memory.buffer, e.rm_steam_wasm_reasons_ptr(),
        e.rm_steam_wasm_reasons_len()).slice();
      const reasons = new TextDecoder().decode(reasonBytes).split('\0');
      const stride = 4 + n;
      const count = length / stride;
      const names = count === 10 ? stateFields : count === 3 ? coefficientFields :
        count === 4 ? wetFields : ['value'];
      /** @type {any[]} */
      const outputs = [];
      /** @type {{kind: string, input: string, outputs: string[]}[]} */
      const warnings = [];
      /** @type {Record<string, string>} */
      const unavailable = {};
      let reason = 0;
      for (let k = 0; k < count; k++) {
        const at = k * stride;
        if (raw[at + 3] === 1) {
          outputs.push(null);
          unavailable[names[k]] = reasons[reason++] ?? 'unavailable';
          continue;
        }
        if (raw[at + 2] > 0) {
          const input = inputs[raw[at + 2] - 1];
          const known = warnings.find((w) => w.input === input);
          if (known) known.outputs.push(names[k]);
          else warnings.push({kind: 'near_limit', input, outputs: [names[k]]});
        }
        outputs.push(Object.freeze({value: raw[at], stdDev: raw[at + 1],
          gradient: Object.freeze(Array.from(raw.subarray(at + 4, at + stride)))}));
      }
      for (const w of warnings) {
        console.warn(`near_limit: input ${w.input} is within 2 standard deviations of its limit (${name})`);
      }
      Object.freeze(warnings);
      Object.freeze(unavailable);
      if (names.length === 1) {
        return Object.freeze({...outputs[0], warnings, unavailable});
      }
      if (count === 10) {
        return Object.freeze({...Object.fromEntries(names.map((f, k) => [f, outputs[k]])),
          warnings, unavailable});
      }
      return Object.freeze(Object.assign(outputs, {warnings, unavailable}));
    };
    const functions = {call};
    for (const [member, name, inputs] of members) {
      Object.defineProperty(functions, member, {enumerable: true,
        /** @param {...number} args */
        value: (...args) => {
          if (member === 'steamState') {
            // One object with the named inputs, or the two arguments; plain numbers only.
            const o = args.length === 1 && args[0] !== null && typeof args[0] === 'object' ?
              /** @type {Record<string, unknown>} */ (/** @type {unknown} */ (args[0])) : null;
            const list = o ? inputs.map((n) => o[n]) : args;
            if (list.length !== inputs.length) {
              throw new SteamError(STATUS.BAD_CALL, 'bad_call', '', `expected arguments: ${inputs.join(', ')}`);
            }
            for (let i = 0; i < list.length; i++) {
              if (typeof list[i] !== 'number') {
                throw new SteamError(STATUS.BAD_CALL, 'bad_call', inputs[i],
                  'expected a number; for measured inputs call statePt, saturationTemperature and the other functions with { value, stdDev }');
              }
            }
            return call(name, /** @type {number[]} */ (list));
          }
          if (args.length !== inputs.length) {
            throw new SteamError(STATUS.BAD_CALL, 'bad_call', '', `expected arguments: ${inputs.join(', ')}`);
          }
          // The plain path first: a record is looked for only when an argument is not a number.
          for (let i = 0; i < args.length; i++) {
            if (typeof args[i] !== 'number') {
              if (member === 'regionOf') break;
              return callU(name, inputs, args);
            }
          }
          return call(name, args);
        }});
    }
    Object.defineProperty(functions, 'propertyText', {enumerable: true,
      /** @param {string} output @param {string} input1 @param {number} value1 @param {string} input2 @param {number} value2 */
      value: (output, input1, value1, input2, value2) => call('property',
        [propertyCode(output, 'output'), propertyCode(input1, 'input1'), value1, propertyCode(input2, 'input2'), value2])});
    return /** @type {import('./steam.d.ts').Functions} */ (functions);
  };
  const bulkNames = Object.freeze(Array.from({length: e.rm_steam_wasm_bulk_count()},
    (_, i) => text(e.rm_steam_wasm_bulk_name(i))));
  const BULK_OPTIONS = ['summary', 'limits', 'histogram', 'groups', 'values', 'column', 'firstRow'];
  /** @param {string} reason */
  const bad = (reason) => new SteamError(STATUS.BAD_CALL, 'bad_call', '', reason);
  const SUMMARY_WORDS = 23;
  /** Reads one summary (23 words, at word `at`) into an object with named fields. */
  /** @param {BigUint64Array} u @param {DataView | any} f @param {number} at */
  const readSummary = (u, f, at) => Object.freeze({
    count: Number(u[at]), failed: Number(u[at + 1]),
    mean: Number.isNaN(f[at + 2]) ? null : f[at + 2],
    variance: Number.isNaN(f[at + 3]) ? null : f[at + 3],
    stdDev: Number.isNaN(f[at + 4]) ? null : f[at + 4],
    min: u[at + 5] ? Object.freeze({row: Number(u[at + 7]), value: f[at + 8]}) : null,
    max: u[at + 6] ? Object.freeze({row: Number(u[at + 9]), value: f[at + 10]}) : null,
  });
  /** Builds the Statistics object from a copy of the words of the module. */
  /** @param {Float64Array | BigUint64Array | any} words */
  const makeStatistics = (words) => {
    const u = new BigUint64Array(words.buffer, words.byteOffset, words.length);
    const f = new Float64Array(words.buffer, words.byteOffset, words.length);
    const nl = Number(u[2]);
    const bins = Number(u[3]);
    const ng = Number(u[8]);
    let at = 9 + SUMMARY_WORDS;
    const limits = Array.from({length: nl}, (_, k) => Object.freeze({
      limit: f[at + k], below: Number(u[at + nl + k]), atOrAbove: Number(u[at + 2 * nl + k])}));
    at += 3 * nl;
    const histogram = bins > 0 ? Object.freeze({low: f[4], high: f[5],
      counts: Array.from({length: bins}, (_, k) => Number(u[at + k])),
      below: Number(u[6]), above: Number(u[7])}) : null;
    at += bins;
    const groups = Array.from({length: ng}, (_, k) => readSummary(u, f, at + k * SUMMARY_WORDS));
    const stats = {summary: readSummary(u, f, 9), limits, histogram, groups, words};
    Object.defineProperty(stats, 'merge', {value: ((/** @type {any} */ other) => mergeStatistics(stats, other))});
    return /** @type {any} */ (Object.freeze(stats));
  };
  /**
   * Joins two statistics of equal shape (limits, histogram edges and bins, groups). The library
   * does the arithmetic; a different shape throws.
   */
  /** @param {any} a @param {any} b */
  const mergeStatistics = (a, b) => {
    if (!a?.words || !b?.words) throw bad('merge needs two statistics results');
    for (const [slot, x] of [[0, a], [1, b]]) {
      const ptr = e.rm_steam_wasm_stats_slot(slot, x.words.length);
      if (!ptr) throw bad('statistics allocation failed');
      new Uint8Array(e.memory.buffer, ptr, 8 * x.words.length).set(
        new Uint8Array(x.words.buffer, x.words.byteOffset, 8 * x.words.length));
    }
    const rc = e.rm_steam_wasm_stats_merge();
    if (rc !== 0) throw bad('the statistics differ in shape (limits, histogram or groups)');
    return makeStatistics(copyWords());
  };
  const copyWords = () => {
    const n = e.rm_steam_wasm_stats_words_len();
    return new BigUint64Array(e.memory.buffer, e.rm_steam_wasm_stats_words_ptr(), n).slice();
  };
  /** Checks the options object of the bulk call and sends it to the module. */
  /** @param {any} options */
  const prepareStats = (options) => {
    for (const key of Object.keys(options)) {
      if (!BULK_OPTIONS.includes(key)) throw bad(`unknown option: ${key}`);
    }
    const {limits = [], histogram = null, groups = [], column = 0, firstRow = 0} = options;
    if (limits.length > 16) throw bad('at most 16 limits');
    if (histogram !== null && (!Array.isArray(histogram) || histogram.length !== 3
      || !(histogram[0] < histogram[1]) || !(histogram[2] >= 1))) {
      throw bad('histogram needs [low, high, bins] with low < high and at least 1 bin');
    }
    if (!Number.isInteger(column) || column < 0 || !Number.isInteger(firstRow) || firstRow < 0) {
      throw bad('column and firstRow are whole numbers from 0');
    }
    if (groups.length > 0 && groups.some((/** @type {number} */ g) => !Number.isInteger(g) || g < 0 || g > 63)) {
      throw bad('a group number is a whole number from 0 to 63');
    }
    const ptr = e.rm_steam_wasm_stats_prepare(column, firstRow, limits.length,
      histogram ? histogram[2] : 0, groups.length, options.values === false ? 0 : 1);
    if (!ptr) throw bad('statistics allocation failed');
    const aux = new Float64Array(e.memory.buffer, ptr, 2 + limits.length);
    aux[0] = histogram ? histogram[0] : 0;
    aux[1] = histogram ? histogram[1] : 0;
    limits.forEach((/** @type {number} */ x, /** @type {number} */ k) => { aux[2 + k] = x; });
    new Uint32Array(e.memory.buffer, e.rm_steam_wasm_stats_ids_ptr(), groups.length).set(groups);
  };
  /**
   * One call into the module for a whole column. Each input is a Float64Array (or an array) of
   * the rows, or of one value that is used for every row. The last argument may be an options
   * object (not an array) that asks for statistics: {summary, limits, histogram: [low, high, bins],
   * groups, values: false, column, firstRow}. The module makes them inside the one call; the
   * result then has a `statistics` field. An unknown key throws a bad_call error.
   * @param {string} name @param {...any} args
   * @returns {import('./steam.d.ts').BulkResult}
   */
  const bulk = (name, ...args) => {
    const last = args[args.length - 1];
    const options = last !== null && typeof last === 'object' && !Array.isArray(last)
      && !ArrayBuffer.isView(last) ? args.pop() : null;
    const columns = args;
    const id = bulkNames.indexOf(name);
    if (id < 0) throw new SteamError(STATUS.BAD_CALL, 'bad_call', '', 'unknown function name');
    const shape = e.rm_steam_wasm_bulk_shape(id);
    const inputs = shape >> 8;
    const results = shape & 255;
    if (columns.length !== inputs) {
      throw new SteamError(STATUS.BAD_CALL, 'bad_call', '', `expected ${inputs} columns`);
    }
    const lens = columns.map(((/** @type {{length: number}} */ c) => c.length));
    // The rows are the longest column; a column with another length is refused by the module.
    const rows = lens.reduce((a, n) => (n === 1 ? a : n), lens.every((n) => n === 1) ? 1 : 0);
    const ptr = e.rm_steam_wasm_bulk_prepare(id, rows, lens[0] ?? 0, lens[1] ?? 0, lens[2] ?? 0);
    if (!ptr) throw new SteamError(STATUS.BAD_CALL, 'bad_call', '', 'bulk allocation failed');
    let at = ptr;
    for (const c of columns) {
      new Float64Array(e.memory.buffer, at, c.length).set(c);
      at += 8 * c.length;
    }
    if (options) prepareStats(options);
    const wanted = options && (options.summary || options.limits || options.histogram
      || options.groups || options.values === false);
    const rc = wanted ? e.rm_steam_wasm_bulk_call_stats(id) : e.rm_steam_wasm_bulk_call(id);
    if (rc !== 0) {
      const reason = rc === -3 ? 'an input length is not the rows and not 1' : 'the bulk call failed';
      throw new SteamError(STATUS.BAD_CALL, 'bad_call', '', reason);
    }
    const out = e.rm_steam_wasm_bulk_out_ptr();
    const keep = !options || options.values !== false;
    const outputs = keep ? Array.from({length: results},
      (_, k) => new Float64Array(e.memory.buffer, out + 8 * k * rows, rows).slice()) : [];
    const status = new Int32Array(e.memory.buffer, e.rm_steam_wasm_bulk_status_ptr(), rows).slice();
    return Object.freeze(wanted ? {outputs, status, statistics: makeStatistics(copyWords())}
      : {outputs, status});
  };
  /** Joins two statistics results (the merge function); see `Statistics.merge`. */
  /** @param {any} a @param {any} b */
  const statsMerge = (a, b) => mergeStatistics(a, b);
  const narrowFunctions = precision(true);
  const wideFunctions = precision(false);
  for (const target of [wideFunctions, narrowFunctions]) {
    defineForms(/** @type {any} */ (target), /** @type {any} */ (narrowFunctions), /** @type {any} */ (wideFunctions));
    Object.freeze(target);
  }
  return Object.freeze({version, exports: e, functionNames, bulkNames, bulk, statsMerge,
    f64: wideFunctions, f32: narrowFunctions});
}
