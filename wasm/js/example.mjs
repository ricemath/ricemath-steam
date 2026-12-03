// Example of docs/wasm.md. Usage: node wasm/js/example.mjs <path of the .wasm file>
import {readFileSync} from 'node:fs';
import {load, SteamError} from './steam.js';

const m = await load(readFileSync(process.argv[2]));
console.log('version', m.version);
console.log('region1(3, 300).h =', m.f64.region1(3, 300).h);
console.log('region2(1, 450).cp =', m.f64.region2(1, 450).cp);
console.log('saturationPressure(300) =', m.f64.saturationPressure(300));
console.log('b23Pressure(623.15) =', m.f64.b23Pressure(623.15));
console.log('surfaceTension(300) f32 =', m.f32.surfaceTension(300));
try {
  m.f64.region1(-1, 300);
} catch (error) {
  if (!(error instanceof SteamError)) throw error;
  console.log('error', error.status, error.code, error.input, error.reason);
}
