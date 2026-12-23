import {readFileSync} from 'node:fs';
import {load} from '../../wasm/js/steam.js';
const steam = await load(readFileSync(process.argv[2]));
console.log(steam.f64.dielectricConstant(298.15, 997));
console.log(steam.f64.refractiveIndex(298.15, 997, 0.589));
const s = steam.f64.region2Metastable(1, 450);
console.log(s.rho, s.h, s.w);
console.log(steam.f64.thermalConductivityRhoT(998, 298.15));
for (const f of ['dielectricConstant', 'refractiveIndex', 'thermalConductivityRhoT', 'region2Metastable']) {
  try {
    steam.f64[f](-1, 300, 0.5);
  } catch (e) {
    console.log(f, e.code, e.status, e.input, e.reason);
  }
}
