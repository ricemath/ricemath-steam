I will reproduce the three TypeScript lint findings in wasm/js/steam.js.
I will make type-only fixes while preserving the JavaScript API and arithmetic.
I will run focused lint checks and the repository gate, and record their results.
Reproduced TS2345, TS2352 and TS7019 by checking steam.js directly; the project include selects only steam.d.ts. Added type-only annotations at the three sites; no matching JavaScript baseline entry exists.
