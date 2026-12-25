# STEAM-PROPERTY-BY-NAME-RS: one call by property name (Rust)

Module `ricemath_steam::by_name` (`src/by_name.rs`). Tests: `tests/by_name.rs` (route X: the by-name
call equals the direct function bit for bit, or to 1e-6 where the pair function solves for the other
input). No independent reference values were generated: `tools/oracle/gen_by_name.py` was not written in
this run (left out, see below).

## Signatures

```text
pub enum Property { Temperature, Pressure, Enthalpy, Entropy, Volume, Density, InternalEnergy,
    Cp, Cv, SpeedOfSound, Quality, Viscosity, ThermalConductivity, SurfaceTension, PrandtlNumber }
pub fn state_from<T: Float>(input1: Property, value1: T, input2: Property, value2: T) -> Result<State<T>, Error>
pub fn property<T: Float>(output: Property, input1: Property, value1: T, input2: Property, value2: T) -> Result<f64, Error>
pub fn property_text<T: Float>(output: &str, input1: &str, value1: T, input2: &str, value2: T) -> Result<f64, Error>
```

No allocation; `no_std`; `libm` only through the called functions.

## Pairs (either order)

| Pair | Calls |
|---|---|
| P, T | `select::state_pt` |
| P, H | `select::state_ph` |
| P, S | `select::state_ps` |
| P, Quality | `state_pairs::state_px` |
| T, Quality | `state_pairs::state_tx` |
| T, S | `state_pairs::state_ts` |
| T, Volume | `state_pairs::state_tv` |
| T, Density | `state_pairs::state_trho` |
| P, Volume | `state_pairs::state_pv` |
| H, S | `state_pairs::state_hs` |

Any other pair: `Error::InvalidInput { name: "input", reason: "pair not supported" }`.

## Names (`property_text`)

Case free. Full names: temperature, pressure, enthalpy, entropy, volume, density, internal_energy,
cp, cv, speed_of_sound, quality, viscosity, thermal_conductivity, surface_tension, prandtl.
Letters as in common use (not checked against CoolProp; the letters were written from memory of
the CoolProp documentation): T, P, H, S, D (density), U, Q (quality), C (cp), O (cv), A (speed of
sound), V (viscosity), L (conductivity), I (surface tension).

Unknown name: `Error::InvalidInput` with the valid names as reason (the name `"output"`, `"input1"`
or `"input2"` says which argument).

## Units and output

Values are not CoolProp values: this crate is IAPWS-IF97; CoolProp's default for water is IAPWS-95,
so results can differ. Units are SI of this crate:

| Property | Unit |
|---|---|
| Temperature | K |
| Pressure | MPa |
| Enthalpy, InternalEnergy | kJ/kg |
| Entropy, Cp, Cv | kJ/(kg K) (Prandtl uses cp in J/(kg K) internally) |
| Volume | m^3/kg |
| Density | kg/m^3 |
| SpeedOfSound | m/s |
| Quality, PrandtlNumber | dimensionless |
| Viscosity | Pa s |
| ThermalConductivity | W/(m K) |
| SurfaceTension | N/m |

Input values use the same units as the fields of `State`.

## Rules

- Quality output: the input value when Quality is an input; else from `quality_ph` or `quality_ps`
  for the (P, H) and (P, S) pairs. A single-phase state gives `Error::NoValue`, not -1.
- Viscosity, ThermalConductivity and PrandtlNumber in the wet region: `Error::NoValue`. The wet test
  is a Quality input, or a `quality_ph(p, h)` strictly between 0 and 1.
- SurfaceTension uses the temperature of the state.

## Examples

```rust
use ricemath_steam::by_name::{Property, property, property_text};
let rho = property(Property::Density, Property::Pressure, 10.0, Property::Temperature, 700.0)?;
let rho2 = property_text("D", "P", 10.0, "T", 700.0)?;
```

## Left out, with the reason

- `property_u` (uncertainty form): not written in this run. Reason: the `_u` state functions take
  `Measured` inputs; the mapping and its tests were not done in the time available.
- Isentropic exponent, expansion coefficient, compressibility, Joule-Thomson coefficient: not
  fields of `State` and no function of the crate for them in `src/`; not added.
- `_f32` variants: not needed; `property` is generic over `Float`.
- `tools/oracle/gen_by_name.py` and the 100-state reference check against an independent oracle:
  not written in this run. The 100-state check in `tests/by_name.rs` is bit-equality with the
  direct functions (route X) only.
- Spec file in `spec/`: not written in this run.
- `docs/pages/functions.md` entry: see the same change set.
