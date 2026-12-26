# Methods of src/state_pairs.rs

What each public function calculates and what the code does. Sources are in docs/bibliography/.

## state_px

Definition: state at p and vapor quality x (0 <= x <= 1) on the saturation line: the saturated end states from `wet_phases(p)` are mixed as lo + x (hi - lo). Solver tolerance: relative 1e-10, at most 100 steps; module doc of `src/state_pairs.rs`.

## state_tx

Definition: the same with temperature t (K), 273.15 <= t <= 623.15 K. Solver tolerance: relative 1e-10, at most 100 steps; module doc of `src/state_pairs.rs`.

## pressures_ts

The pressures (MPa) of the single-phase states with entropy s at temperature t, found by a scan for sign changes and a Brent step on the forward equations; the second is None when there is one state (two states occur for liquid below 277.2 K). Solver tolerance: relative 1e-10, at most 100 steps; module doc of `src/state_pairs.rs`.

## state_ts

State from t and s: wet state when t <= 623.15 and s lies between the saturated entropies at t; else the pressure is found from s(p, t) = s by the scan and Brent step; two roots give an error. Solver tolerance: relative 1e-10, at most 100 steps; module doc of `src/state_pairs.rs`.

## state_tv

State from t and v: wet state when v lies between the saturated volumes at t; else the pressure is found from v(p, t) = v by the scan and Brent step. Region 3 is not covered. Solver tolerance: relative 1e-10, at most 100 steps; module doc of `src/state_pairs.rs`.

## state_trho

Definition: `state_tv` with v = 1 / rho. Solver tolerance: relative 1e-10, at most 100 steps; module doc of `src/state_pairs.rs`.

## state_pv

State from p and v: wet state when v lies between the saturated volumes at p; else the temperature is found from v(p, t) = v for 273.15 <= t <= 2273.15; near 4 degrees Celsius two temperatures give `OutOfRange` (ambiguous). Solver tolerance: relative 1e-10, at most 100 steps; module doc of `src/state_pairs.rs`.

## state_hs

State from h and s: along a line of constant s the enthalpy rises with pressure, so the pressure is the root of h(p, s) = h; the two-phase part is the mixture at the matching quality. Solver tolerance: relative 1e-10, at most 100 steps; module doc of `src/state_pairs.rs`.
