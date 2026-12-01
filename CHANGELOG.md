# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64; computation in f64), `Error` with the input checks,
  `State`, and the term sums of the IAPWS equations.
- Region 1 of IAPWS-IF97 and the saturation line (`saturation_pressure`, `saturation_temperature`), with unit
  tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for regions 2, 3 and 5, the B23 boundary, the region selection, the surface tension,
  the viscosity and the thermal conductivity; fixtures for all of them from an mpmath oracle with the
  verification values of the releases; fixture and spec checks in the gate.
