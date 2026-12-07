# demand-44e44609 notes

Plan: fix F5 (vaporization_enthalpy f32 = f64 rounded once) in src/region4.rs, fix/handle F6 slope near critical point, un-ignore f5/f6 tests in tests/sverif.rs, remove is_slope_finding_row and vaporization_enthalpy filter, keep gate green.
- F5: vaporization_enthalpy now evaluates both regions in f64, rounds once
- F6: error is ~20 eps from f64 coefficient rounding + ~15-30 eps arithmetic; plan: double-double slope with exact decimal coefficients
- F6 fixed via double-double slope; tests un-ignored, exceptions removed; running gate
- report.md updated; waiting for gate
