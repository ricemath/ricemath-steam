import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/steam.js";
import { setEngine } from "../src/engine.ts";
import {
  b23_pressure,
  saturation_pressure,
  surface_tension,
  viscosity,
  thermal_conductivity_background,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

const cells: readonly [string, () => number][] = [
  ["=STEAM.B23_PRESSURE(623.15)", (): number => b23_pressure(623.15)],
  ["=STEAM.SATURATION_PRESSURE(300)", (): number => saturation_pressure(300)],
  ["=STEAM.SURFACE_TENSION(300)", (): number => surface_tension(300)],
  ["=STEAM.VISCOSITY(998,300)", (): number => viscosity(998, 300)],
  [
    "=STEAM.THERMAL_CONDUCTIVITY_BACKGROUND(998,300)",
    (): number => thermal_conductivity_background(998, 300),
  ],
  ["=STEAM.B23_PRESSURE(-1)", (): number => b23_pressure(-1)],
  ["=STEAM.B23_PRESSURE(600)", (): number => b23_pressure(600)],
];
console.log("Formula | Cell value (hover message for errors)");
for (const [formula, calculate] of cells) {
  let value: string;
  try {
    value = calculate().toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    value = error.message;
  }
  console.log(`${formula} | ${value}`);
}
