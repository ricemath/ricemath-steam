/** Status kinds; argument positions are encoded in the full C status. */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, OUT_OF_RANGE: 2, NO_VALUE: 3,
  NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100,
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
];
const stateFields = ['p', 't', 'rho', 'v', 'u', 'h', 's', 'cp', 'cv', 'w'];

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
  const e = /** @type {import('./steam.d.ts').SteamExports} */ (instance.exports);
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
      if (length === stateFields.length) {
        // The field list and checked result length supply every State property.
        return /** @type {import('./steam.d.ts').State} */ (
          /** @type {unknown} */ (
            Object.freeze(Object.fromEntries(stateFields.map((field, i) => [field, values[i]])))));
      }
      return /** @type {import('./steam.d.ts').ThermalCoefficients | import('./steam.d.ts').WetProperties} */ (
        Object.freeze(values));
    };
    const functions = {call};
    for (const [member, name, inputs] of members) {
      Object.defineProperty(functions, member, {enumerable: true,
        /** @param {...number} args */
        value: (...args) => {
          if (args.length !== inputs.length) {
            throw new SteamError(STATUS.BAD_CALL, 'bad_call', '', `expected arguments: ${inputs.join(', ')}`);
          }
          return call(name, args);
        }});
    }
    return /** @type {import('./steam.d.ts').Functions} */ (Object.freeze(functions));
  };
  return Object.freeze({version, exports: e, functionNames, f64: precision(false), f32: precision(true)});
}
