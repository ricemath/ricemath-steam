import { STATUS, SteamError } from "../../wasm/js/steam.js";
import type { Steam } from "../../wasm/js/steam.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;
let currentEngine: Steam | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Steam): void {
  currentEngine = value;
}

export function engine(): Steam {
  if (!currentEngine) throw new Error("Steam engine has not been set");
  return currentEngine;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof SteamError)) throw error;
    const kind = error.status % 256;
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, `${error.input}: ${error.reason}`);
  }
}

/** The #N/A value of an output that is unavailable, with its reason as text. */
export function unavailable(reason: string): unknown {
  return errorFactory("#N/A", reason);
}
